#!/usr/bin/env python3
"""Emit the Windows interpreter source list from the Linux Makefile's own rule.

`linuxBuild/Makefile` defines SOURCES as a wildcard over a few directories, so a new
interpreter file lands in the Linux build without anyone editing a list. The two
Windows projects each carried their own copy of that list instead, and they drifted:
FreezeModule was missing whole families' translation units, and every family added
to rust-port had to be remembered in two project files.

This script states the same rule once, for Windows: the props it writes is imported
by both projects, and neither lists interpreter sources again. What each project
still adds by name is only what is genuinely its own - AlifCore the Windows-only
DynLoadWin.cpp, FreezeModule its three tool files - and those are named in the
project with a comment saying why.

Usage: scripts/gen-win-sources.py [--out winBuild/gen/interpreter.props]
"""
import argparse
import importlib.util
import os
import sys


def load_renames():
    """The rename rules, from gen-win-renames.py, so there is one definition of
    which symbols a ported family took over. Two props files meant an import order
    that silently disabled the renames; one file cannot have that bug."""
    here = os.path.dirname(os.path.abspath(__file__))
    spec = importlib.util.spec_from_file_location(
        'gen_win_renames', os.path.join(here, 'gen-win-renames.py'))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod

# The Makefile's SOURCES, directory by directory. Keep this in step with the
# Makefile, and the drift check in CI (scripts/check-win-sources.sh) will say so if
# it is not: it compares this output with `make -pn` from linuxBuild.
INCLUDE_DIRS = [
    'source/Alif',
    'source/AlifCore/Objects',
    'source/AlifCore/Objects/dtoa',
    'source/Modules',
    'source/Modules/_io',
    'source/FreezeModule',
]

# Excluded by the Makefile itself (they are linked separately, or Windows-only), and
# excluded here for the same reasons. DynLoadWin.cpp is the Windows counterpart of a
# file Linux does not compile, so it is not in the Makefile's rule either.
EXCLUDE = {
    'source/AlifCore/Objects/GetPath.cpp',
    'source/AlifCore/Objects/Frozen.cpp',
    'source/AlifCore/Objects/DynLoadWin.cpp',
    # The exe's own main: Alif.vcxproj compiles it, and a lib must not carry it.
    'source/Alif/alif.cpp',
    # Not part of the Windows build today (no dlopen counterpart wired here).
    'source/AlifCore/Objects/DynLoadShlib.cpp',
    # وحدة نظام_التشغيل وغيرها: كائنات ++C للوحدات الست التي تملك رست أسماءها.
    # على لينكس يستبعدها MODULES_FILTER من الربط؛ وعلى ويندوز كان يُترجمها
    # props ويُربطها، فيخدم ++C ولا يخدم رست. استبعادها هنا هو نظير التصفية هناك،
    # والجسور في rust-port/modules تُترجم بدلًا منها في AlifCore.vcxproj.
    'source/Modules/MathModule.cpp',
    'source/Modules/_CodecsModule.cpp',
    'source/Modules/_RandomModule.cpp',
    # TimeModule.cpp يبقى مترجمًا: time_def.cpp (جسور رست) مستبعد لسبعة
    # تراكيب POSIX، فلو استُبعد الاثنان لا يبقى من يعرّف alifInit_time -
    # وهو ما قاله الرابط بعد إصلاح كل شيء آخر (run 52758079413). الوقت يبقى
    # ++C على ويندوز حتى تُكتب جسوره.
    # PosixModule.cpp وSignalModule.cpp يبقيان في بناء ويندوز بالتفويض:
    # PosixModule يعرّف هناك alifInit_nt (وحدة واجهة_نظام_ويندوز) لا
    # alifInit_posix، فلا تصادم مع وحدة رست؛ ويعرّف _alifOS_getFullPathName
    # التي تناديها FileUtils.cpp. وSignalModule يعرّف _alifOS_sigintEvent
    # التي تناديها ParkingLot.cpp وAlifReadline.cpp، ويعرّف alifInit_signal -
    # ولذلك أُخرجت signal_def من جسور ويندوز: الإشارة تبقى ++C هناك.
}

# Each project's own files. Named here rather than in the project so the split is
# visible in one place; the projects import the props and list nothing.
PROJECT_EXTRAS = {
    'alifcore': ['source/AlifCore/Objects/DynLoadWin.cpp',
                 'source/AlifCore/Objects/GetPath.cpp',
                 'source/AlifCore/Objects/Frozen.cpp',
                 'source/Windows/dl_nt.cpp'],
    # The FreezeModule link follows the Linux link line for that target: it adds
    # GetPath.o and Frozen.o explicitly and leaves GetPathFreeze.o out (the Makefile
    # filters it out of $^ and links GetPath.o in its place). The gp* C bridges the
    # runtime crate calls live in GetPath.cpp, so compiling the freeze variant here
    # instead left them undefined.
    # No Frozen.cpp here: the tool defines its own bootstrap and alias tables and
    # overwrites both pointers at run time, so linking the interpreter's copy only
    # to have it overwritten is what produced the duplicate definition.
    # The tool cannot link AlifCore.lib: AlifCore depends on FreezeModule.exe to
    # generate the frozen module headers, so the dependency runs the other way.
    # It compiles what it needs and leaves out the files the Linux link filters.
    'freezemodule': ['source/AlifCore/Objects/DynLoadWin.cpp',
                     'source/AlifCore/Objects/GetPath.cpp',
                     'source/FreezeModule/FreezeModule.cpp',
                     'source/Windows/ConfigMinimal.cpp'],
}


PROJECT_FILES = {'alifcore': 'AlifCore.vcxproj', 'freezemodule': 'FreezeModule.vcxproj'}

# A platform file that stands in for a shared one: the shared file is removed from
# that project rather than guarded in the source. Same shape as DynLoadShlib, which
# the shared set never contains, and the counterpart of PROJECT_EXTRAS.
PROJECT_EXCLUDES = {
    # ConfigMinimal.cpp is this project's Config.cpp, the same substitution as
    # DynLoadShlib/DynLoadWin. Nothing else is excluded: the Linux link filters
    # apply to binaries Linux builds, and this one it never links, so borrowing
    # that filter here removes definitions the tool still calls (130 unresolved).
    'freezemodule': ['source/AlifCore/Objects/Config.cpp'],
}


def collect(root):
    files = []
    for d in INCLUDE_DIRS:
        full = os.path.join(root, d)
        if not os.path.isdir(full):
            print('gen-win-sources: %s does not exist' % d, file=sys.stderr)
            return None
        for name in sorted(os.listdir(full)):
            if not name.endswith('.cpp'):
                continue
            rel = '%s/%s' % (d, name)
            if rel in EXCLUDE:
                continue
            files.append(rel)
    # FreezeModule's tool files are its own, not the shared interpreter set.
    files = [f for f in files if not f.startswith('source/FreezeModule/')]

    if not files:
        print('gen-win-sources: the interpreter set is empty, which cannot be right',
              file=sys.stderr)
        return None
    return files


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', default='winBuild/gen/win.props')
    args = ap.parse_args()
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

    files = collect(root)
    if files is None:
        return 1

    # Per-file renames, in the same item as the file: no second file, no ordering.
    renames = load_renames()
    rename_map = {}
    for switch, src in renames.SWITCHES.items():
        names = renames.taken_over(root, switch) & renames.definitions_in(root, src)
        if names:
            rename_map[src] = sorted(names)

    out_path = os.path.join(root, args.out)
    os.makedirs(os.path.dirname(out_path), exist_ok=True)
    with open(out_path, 'w', encoding='utf-8') as out:
        out.write('<?xml version="1.0" encoding="utf-8"?>\n')
        out.write('<!-- GENERATED by scripts/gen-win-sources.py - do not edit.\n')
        out.write('     The interpreter sources, from the same wildcard rule the Linux\n')
        out.write('     Makefile uses, so a new file needs no edit in either project,\n')
        out.write('     each ported file carrying its own <name>=<name>_cpp renames. -->\n')
        out.write('<Project xmlns="http://schemas.microsoft.com/developer/msbuild/2003">\n')
        out.write('  <ItemGroup>\n')
        for rel in files:
            inc = '..\\' + rel.replace('/', '\\')
            names = rename_map.get(rel)
            if names:
                out.write('    <ClCompile Include="%s">\n' % inc)
                defs = ';'.join('%s=%s_cpp' % (n, n) for n in names)
                # A single %, not %%: this is concatenation, not %-formatting, so
                # '%%' would reach MSBuild as a literal '%' and cl would reject
                # '%ALIF_RUST_USTR=1' (D8038).
                out.write('      <PreprocessorDefinitions>%(PreprocessorDefinitions);'
                          + defs + '</PreprocessorDefinitions>\n')
                out.write('    </ClCompile>\n')
            else:
                out.write('    <ClCompile Include="%s" />\n' % inc)
        out.write('  </ItemGroup>\n')
        out.write('</Project>\n')

    # Per-project extras are emitted as their own props and imported by the project,
    # not printed for someone to copy. A list that is only printed is a list the
    # build never reads: that is how FreezeModule came to compile the freeze variant
    # while this file said it compiled GetPath.cpp.
    gen_dir = os.path.dirname(out_path)
    for project, extras in sorted(PROJECT_EXTRAS.items()):
        props = os.path.join(gen_dir, '%s-extras.props' % project)
        with open(props, 'w', encoding='utf-8') as out:
            out.write('<?xml version="1.0" encoding="utf-8"?>\n')
            out.write('<!-- GENERATED by scripts/gen-win-sources.py - do not edit.\n')
            out.write('     %s' % project + "'s own files, from PROJECT_EXTRAS. -->\n")
            out.write('<Project xmlns="http://schemas.microsoft.com/developer/msbuild/2003">\n')
            out.write('  <ItemGroup>\n')
            for rel in PROJECT_EXCLUDES.get(project, []):
                # Remove, not a guard in the source: ConfigMinimal.cpp is this
                # project's Config.cpp, and the source stays shared and unguarded.
                out.write('    <ClCompile Remove="..\\%s" />\n' % rel.replace('/', '\\'))
            for rel in extras:
                out.write('    <ClCompile Include="..\\%s" />\n' % rel.replace('/', '\\'))
            out.write('  </ItemGroup>\n')
            out.write('</Project>\n')
        # A hand-written copy beside the generated one drifts; say so loudly.
        proj = os.path.join(root, 'winBuild', PROJECT_FILES[project])
        if os.path.isfile(proj):
            text = open(proj, encoding='utf-8').read()
            for rel in extras:
                if rel.replace('/', '\\') in text:
                    print('gen-win-sources: %s still lists %s by hand - remove it, '
                          'the generated props owns that list' % (PROJECT_FILES[project], rel),
                          file=sys.stderr)
                    return 1

    print('gen-win-sources: %d interpreter files, %d with renames -> %s'
          % (len(files), len(rename_map), args.out))
    for project, extras in sorted(PROJECT_EXTRAS.items()):
        print('  %s adds by name: %s' % (project, ', '.join(extras) or 'nothing'))
    return 0


if __name__ == '__main__':
    sys.exit(main())
