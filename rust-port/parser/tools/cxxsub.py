#!/usr/bin/env python3
"""Tiny C++ subset parser for AlifParser.cpp rule bodies -> Rust emitter.
Handles: declarations, if/else, blocks, assignments, calls, goto, return,
and/or/not, member access, nullptr, string/number literals."""
import re, sys

TOK = re.compile(r'''
    (?P<ws>\s+)
  | (?P<str>"(?:[^"\\]|\\.)*")
  | (?P<chr>'(?:[^'\\]|\\.)*')
  | (?P<num>\d+)
  | (?P<id>[A-Za-z_]\w*)
  | (?P<op>->|::|&&|\|\||==|!=|<=|>=|\+\+|--|[-+*/%<>=!&|^~?:;,.(){}\[\]])
''', re.X)

def lex(s):
    toks=[]; i=0
    while i < len(s):
        m=TOK.match(s, i)
        if not m: raise SystemExit('lex error at %r' % s[i:i+30])
        i=m.end()
        if m.lastgroup!='ws': toks.append((m.lastgroup, m.group()))
    return toks

class P:
    def __init__(self, toks): self.t=toks; self.i=0
    def peek(self, k=0): return self.t[self.i+k] if self.i+k < len(self.t) else (None,None)
    def eat(self, v=None):
        tok=self.peek()
        if v is not None and tok[1]!=v: raise SystemExit('expected %r got %r' % (v, tok[1]))
        self.i+=1; return tok

def parse_expr(p, stop=(';',',',')')):
    out=[]; depth=0
    while p.peek()[1] is not None:
        v=p.peek()[1]
        if depth==0 and v in stop: break
        if v in '([{': depth+=1
        if v in ')]}':
            if depth==0: break
            depth-=1
        out.append(p.eat()[1])
    return ' '.join(out)

def parse_stmt(p, ind):
    pad='    '*ind
    kind,val=p.peek()
    if val=='{':
        p.eat('{'); body=[]
        while p.peek()[1] != '}':
            body.append(parse_stmt(p, ind+1))
        p.eat('}'); return pad+'{\n'+'\n'.join(body)+'\n'+pad+'}'
    if val=='if':
        p.eat('if'); p.eat('('); cond=parse_expr(p, stop=(')',)); p.eat(')')
        then=parse_stmt(p, ind).strip()
        if not then.startswith('{'): then='{ '+then+' }'
        els=''
        if p.peek()[1]=='else':
            p.eat('else'); e2=parse_stmt(p, ind).strip()
            if not e2.startswith('{'): e2='{ '+e2+' }'
            els=' else '+e2
        return pad+f'if {rust_cond(cond)} {then}{els}'
    if val=='return':
        p.eat('return'); e=parse_expr(p)
        if p.peek()[1]==';': p.eat(';')
        return pad+f'return {rust_expr(e)};'
    if val=='goto':
        p.eat('goto'); lbl=p.eat()[1]; p.eat(';')
        return pad+f"break '{lbl};"
    if val=='done' and p.peek(1)[1]==':':
        p.eat('done'); p.eat(':'); return pad+"'done: {"
    # declaration or expression statement
    e=parse_expr(p)
    if p.peek()[1]==';': p.eat(';')
    return pad+rust_stmt(e)

PROLOGUE = {
 '_p -> level ++ == MAXSTACK': 'pp.level >= MAXSTACK',
 '_p -> errorIndicator': 'pp.errorIndicator != 0',
 '_p -> mark == _p -> fill': 'pp.mark == pp.fill',
}

def rust_cond(c):
    c=c.replace(' and ',' && ').replace(' or ',' || ').replace('!',' !')
    for k,v in PROLOGUE.items(): c=c.replace(k,v)
    c=re.sub(r'_p->', 'pp.', c)
    return c.replace('nullptr','null()')

def rust_expr(e):
    e=re.sub(r'_p->', 'pp.', e)
    e=e.replace('nullptr','null()')
    e=re.sub(r'(\w+)_rule\(_p\)', r'alifRustParser_\1(p)', e)
    e=re.sub(r'alifParserEngine_(\w+)\(_p', r'alifRustP_\1(p', e)
    return e

def rust_stmt(e):
    e=e.replace('_p -> level --','pp.level -= 1').replace('_p -> level ++','pp.level += 1')
    m=re.match(r'^([A-Za-z_][\w:<>* ]*?) (\w+) \{\}$', e)
    if m:
        return f'let mut {m.group(2)}: *mut c_void = null();'
    e=rust_expr(e)
    if e.startswith('_p . mark = mark'): return 'pp.mark = mark;'
    return e+';'

if __name__=='__main__':
    src=open('/workspace/alif/source/AlifCore/Objects/AlifParser.cpp',encoding='utf-8').read()
    name=sys.argv[1]
    m=re.search(r'\n(?:static\s+)?[A-Za-z_][\w\*]*\s+'+name+r'\(AlifParser\* _p\)\s*\{', src)
    i=m.end(); depth=1
    while i<len(src) and depth:
        if src[i]=='{': depth+=1
        elif src[i]=='}': depth-=1
        i+=1
    body=src[m.end():i-1]
    body=re.sub(r'//[^\n]*','',body)
    p=P(lex(body))
    out=[]
    while p.peek()[1] is not None:
        out.append(parse_stmt(p,1))
    print('\n'.join(out))
