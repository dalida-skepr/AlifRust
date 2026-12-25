#!/usr/bin/env python3
"""Emit Rust for one AlifParser.cpp rule of the plain template.
Usage: emit_rule.py <rule_name>  (prints Rust; best effort, meant to be reviewed)"""
import re, sys

SRC='/workspace/alif/source/AlifCore/Objects/AlifParser.cpp'
src=open(SRC,encoding='utf-8').read()

def body_of(name):
    m=re.search(r'\n(?:static\s+)?[A-Za-z_][\w\*]*\s+'+name+r'\(AlifParser\* _p\)\s*\{', src)
    if not m: raise SystemExit('rule not found: '+name)
    i=m.end(); depth=1
    while i<len(src) and depth:
        if src[i]=='{': depth+=1
        elif src[i]=='}': depth-=1
        i+=1
    return src[m.end():i-1]

def emit(name):
    b=body_of(name)
    out=[]
    for raw in b.splitlines():
        line=raw.strip()
        if not line: continue
        if line.startswith('//'): continue
        # prologue
        if 'level++ == MAXSTACK' in line:
            out.append('if pp.level >= MAXSTACK { pp.errorIndicator = 1; return null(); }'); continue
        if line.startswith('if (_p->errorIndicator)'):
            out.append('if pp.errorIndicator != 0 { pp.level -= 1; return null(); }'); continue
        if line.startswith('AlifIntT mark = _p->mark;'):
            out.append('let mark = pp.mark;'); continue
        if line.startswith('if (_p->mark == _p->fill'):
            out.append('if pp.mark == pp.fill && alifRustP_fillToken(p) < 0 {'); continue
        if line.startswith('AlifIntT startLineNo'):
            out.append('let startLineNo = (*pp.tokens.add(mark as usize)).as_ref().map(|t| t.lineNo).unwrap_or(0);'); continue
        if line.startswith('AlifIntT startColOffset'):
            out.append('let startColOffset = (*pp.tokens.add(mark as usize)).as_ref().map(|t| t.colOffset).unwrap_or(0);'); continue
        if line.startswith('{ //'):
            out.append("'done: {"); continue
        if line.startswith('ExprTy ') and line.endswith('{};'):
            var=line.split()[1]
            out.append(f'let mut {var}: *mut c_void = null();'); continue
        if line.startswith('AlifPToken* ') and line.endswith('{};'):
            var=line.split()[1]
            out.append(f'let mut {var}: *mut AlifPToken = null_mut();'); continue
        # simple assignment alternative
        m=re.match(r'if \(\((\w+) = (\w+)\(_p\)\)\)', line)
        if m:
            var, rule = m.groups()
            out.append(f'{var} = alifRustParser_{rule}(p);'); 
            out.append(f'if !{var}.is_null() {{ res = {var}; break \'done; }}'); continue
        if line.startswith('_p->mark = mark;'):
            out.append('pp.mark = mark;'); continue
        if line.startswith('goto done;'):
            out.append("break 'done;"); continue
        if line.startswith('res = nullptr;'):
            out.append('res = null();'); continue
        if line.startswith('_p->level--;'):
            out.append('pp.level -= 1;'); continue
        if line.startswith('return res;'):
            out.append('return res;'); continue
        out.append('// TODO: '+line)
    return '\n    '.join(out)

if __name__=='__main__':
    print(emit(sys.argv[1]))
