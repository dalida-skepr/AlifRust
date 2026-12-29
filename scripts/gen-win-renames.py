#!/usr/bin/env python3
"""Emit the MSVC counterpart of switch_prep.sh: per-file symbol renames.

On Linux a ported family is made live by copying the C++ object and renaming every
symbol the crate took over to <name>_cpp, so the crate's definition is the one the
call sites reach and the C++ body stays reachable under a second name. MSVC has no
objcopy --redefine-sym, so the same rename happens in the preprocessor instead:
the C++ file is compiled with -D<name>=<name>_cpp, which renames the declaration,
the definition and every call inside that file - exactly what renaming the symbol
in the object does.

The list is DERIVED, never written by hand: every `extern "C" fn alifRust<X>_<name>`
a crate exports is renamed in the C++ file that implements that family. A name the
file does not define costs nothing; a name it does define would otherwise collide
with the crate's definition at the link. Deriving it is the point - a hand list is
what left the slice body winning the link once and the port dead.

Usage: scripts/gen-win-renames.py [--out winBuild/gen/renames.props]
"""
import argparse
import os
import re
import sys

# switch file -> the C++ file whose symbols that switch takes over.
#
# The switch is what owns the original names: tools/gen_switch.py generates it from
# the C++ entry points, one forwarder per name, so the names in the switch ARE the
# names the C++ object must yield. Reading the switch is therefore derivation, not a
# second list to keep in step. A crate with no switch has nothing to rename: its C++
# bodies are gone from the source and the crate's own names are the only ones.
SWITCHES = {
    'rust-port/abiport/lexer_switch.cpp': 'source/AlifCore/Objects/AlifLexer.cpp',
    'rust-port/compiler/compiler_switch.cpp': 'source/AlifCore/Objects/AlifCompile.cpp',
    'rust-port/eval/eval_switch.cpp': 'source/AlifCore/Objects/AlifEval.cpp',
    'rust-port/types/types_switch.cpp': 'source/AlifCore/Objects/TypeObject.cpp',
    'rust-port/objects/switch.cpp': 'source/AlifCore/Objects/SliceObject.cpp',
    'rust-port/ustr/switch.cpp': 'source/AlifCore/Objects/UStrObject.cpp',
}

# A definition in the switch: a name the C++ object also defines. Declarations end
# in ';', forwarders end in '{', and the crate's own alifRust* names are skipped.
# 'extern "C"' is part of the prefix on some entry points, so the quote has to
# be allowed in it or those definitions are invisible.
DEFINITION = re.compile(r'^[A-Za-z_][\w \t\*&:<>"]*?\b(_?alif[A-Za-z0-9_]+)\s*\([^;{]*\)\s*\{')


def definitions_in(root, path):
    """Names this C++ file defines, by its own text."""
    text = open(os.path.join(root, path), encoding='utf-8', errors='replace').read()
    found = set()
    for m in re.finditer(r'(?m)^[A-Za-z_][\w \t\*&:<>"]*?\b(_?alif[A-Za-z0-9_]+)\s*\([^;{]*\)\s*\{?',
                         text):
        # A declaration ends in ';' on the same line; a definition does not.
        line_end = text.find('\n', m.end())
        tail = text[m.end():line_end if line_end != -1 else len(text)]
        if ';' not in tail:
            found.add(m.group(1))
    return found


def taken_over(root, switch):
    names = set()
    with open(os.path.join(root, switch), encoding='utf-8', errors='replace') as fh:
        for line in fh:
            if line.lstrip().startswith('//') or 'alifRust' in line:
                continue
            m = DEFINITION.match(line)
            if m:
                names.add(m.group(1))
    return names


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', default='winBuild/gen/renames.props')
    args = ap.parse_args()
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

    per_file = {}
    total = 0
    for switch, src in sorted(SWITCHES.items()):
        names = taken_over(root, switch)
        # Only names the C++ file actually DEFINES may be renamed. Renaming a name
        # whose body was deleted (the crate owns it now) rewrites its internal call
        # sites into references to <name>_cpp, and nothing defines those: that is
        # exactly the 40 unresolved externals the Windows link reported. On Linux
        # objcopy renames only symbols the object defines, so this is the same rule
        # stated where a cross build can apply it.
        defined = definitions_in(root, src)
        dropped = sorted(names - defined)
        if dropped:
            print('gen-win-renames: %s does not define %d of its family names '
                  '(bodies already deleted): %s'
                  % (src, len(dropped), ', '.join(dropped[:4])), file=sys.stderr)
        names &= defined
        if not names:
            # eval_switch.cpp is the case: the C++ loop was deleted, so its switch
            # owns no original name and only installs the Rust hook. Zero renames is
            # the correct state there, and a C++ body that survived would be a
            # duplicate definition at the link (LNK2005), not a silent winner.
            print('gen-win-renames: %s owns no C++ entry point - nothing to rename '
                  'for that family' % switch, file=sys.stderr)
            continue
        total += len(names)
        per_file.setdefault(src, set()).update(names)

    if not per_file:
        print('gen-win-renames: nothing to rename, which cannot be right', file=sys.stderr)
        return 1

    out_path = os.path.join(root, args.out)
    os.makedirs(os.path.dirname(out_path), exist_ok=True)
    with open(out_path, 'w', encoding='utf-8') as out:
        out.write('<?xml version="1.0" encoding="utf-8"?>\n')
        out.write('<!-- GENERATED by scripts/gen-win-renames.py - do not edit.\n')
        out.write('     The MSVC counterpart of switch_prep.sh: each ported family\'s C++ file\n')
        out.write('     is compiled with -D<symbol>=<symbol>_cpp for every symbol the crate\n')
        out.write('     exports, so the crate\'s definition is the one call sites reach. -->\n')
        out.write('<Project xmlns="http://schemas.microsoft.com/developer/msbuild/2003">\n')
        out.write('  <ItemGroup>\n')
        for src in sorted(per_file):
            defs = ';'.join('%s=%s_cpp' % (n, n) for n in sorted(per_file[src]))
            rel = '..\\' + src.replace('/', '\\')
            # Update, not Include: a second Include makes a second item, and the
            # project's own per-file defines are then replaced by this one - which
            # is how UStrObject.cpp lost ALIF_RUST_USTR=1 and hit its own #error.
            out.write('    <ClCompile Update="%s">\n' % rel)
            # %(PreprocessorDefinitions) FIRST, then the renames: item metadata is
            # replaced, not merged, so putting the renames first silently dropped
            # the family defines the project already set (UStrObject.cpp then hit
            # its own #error "USE_RUST_USTR=0 cannot produce a build").
            out.write('      <PreprocessorDefinitions>%%(PreprocessorDefinitions);%s'
                      '</PreprocessorDefinitions>\n' % defs)
            out.write('    </ClCompile>\n')
        out.write('  </ItemGroup>\n')
        out.write('</Project>\n')

    print('gen-win-renames: %d symbols across %d files -> %s'
          % (total, len(per_file), args.out))
    return 0


if __name__ == '__main__':
    sys.exit(main())
