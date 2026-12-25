#!/usr/bin/env python3
"""Emit Rust for one AlifParser.cpp rule (plain template). Best effort; review output."""
import re, sys

import os
SRC=os.environ.get('ALIF_SRC','/workspace/alif/source/AlifCore/Objects/AlifParser.cpp')
TOK=re.compile(r'''(?P<ws>\s+)|(?P<str>"(?:[^"\\]|\\.)*")|(?P<chr>'(?:[^'\\]|\\.)*')|(?P<num>\d+)|(?P<id>[A-Za-z_]\w*)|(?P<op>->|::|&&|\|\||==|!=|<=|>=|\+\+|--|[-+*/%<>=!&|^~?:;,.(){}\[\]])''', re.X)

def strip_comments(s):
    out=[]; i=0; n=len(s)
    while i < n:
        c=s[i]
        if c=='"':
            j=i+1
            while j<n:
                if s[j]=='\\': j+=2; continue
                if s[j]=='"': j+=1; break
                j+=1
            out.append(s[i:j]); i=j; continue
        if c=="'":
            j=i+1
            while j<n:
                if s[j]=='\\': j+=2; continue
                if s[j]=="'": j+=1; break
                j+=1
            out.append(s[i:j]); i=j; continue
        if s.startswith('/*', i):
            j=s.find('*/', i+2)
            i = n if j<0 else j+2
            out.append(' '); continue
        if s.startswith('//', i):
            j=s.find('\n', i)
            i = n if j<0 else j
            continue
        out.append(c); i+=1
    return ''.join(out)

def lex(s):
    s=strip_comments(s)
    out=[]; i=0
    while i<len(s):
        m=TOK.match(s,i)
        if not m: raise SystemExit('lex: '+s[i:i+40])
        i=m.end()
        if m.lastgroup!='ws': out.append(m.group())
    return out

def fmt(toks):
    t=' '.join(toks)
    t=re.sub(r'\s*\(\s*','(',t)
    t=re.sub(r'\s*([,;\)\]])\s*', r'\1', t)
    t=re.sub(r'\(\s*', '(', t)
    t=re.sub(r'\[\s*', '[', t)
    t=re.sub(r'\s*\.\s*', '.', t)
    t=re.sub(r'\s*->\s*', '->', t)
    t=re.sub(r'\s*::\s*', '::', t)
    t=re.sub(r'\s*!\s*', '!', t)
    return t

def _enum_map():
    src=open('/workspace/alif/source/AlifCore/Include/Core/AlifCore_AST.h').read()
    src+=open('/workspace/alif/source/AlifCore/Include/Main/AlifParserEngine.h').read()
    src=re.sub(r'//[^\n]*','',src)
    out={}
    for m in re.finditer(r'enum\s+(\w+)\s*\{([^}]*)\}', src):
        name, body = m.group(1), m.group(2)
        val=0
        for part in body.split(','):
            part=part.strip()
            if not part: continue
            if '=' in part:
                k,v=part.split('=',1); k=k.strip(); v=v.strip()
                try: val=int(v,0)
                except: continue
            else:
                k=part
            out[f'{name}::{k}']=val
            val+=1
    return out

ENUMS=_enum_map()

def _rule_names():
    src=open(SRC).read()
    return set(re.findall(r'^(?:static\s+)?[\w\s\*]+?\b(\w+)\s*\([^;{]*?\b(?:AlifParser\s*\*\s*_p|AlifCompiler\s*\*\s*_c|CompilerUnit\s*\*\s*_u)\b[^;{]*?\)\s*\{', src, re.M))

RULES=_rule_names() | set(filter(None, __import__('os').environ.get('ALIF_EXTRA_FUNCS','').split(',')))
RULE_PREFIX = 'alifRustCompiler_' if 'AlifCompile' in SRC else 'alifRustParser_'

STE_FIELDS={'symbols':'steSymbols','varNames':'steVarNames','name':'steName','id':'steId',
 'children':'steChildren','directives':'steDirectives','mangledNames':'steMangledNames',
 'type_':'steType','type':'steType','needsClassDict':'steNeedsClassDict',
 'needsClassClosure':'steNeedsClassClosure','generator':'steGenerator','coroutine':'steCoroutine',
 'nested':'steNested'}


def _merge_strs(t):
    # C concatenates adjacent string literals; Rust does not.
    return re.sub(r'"\s+"', '', t)


def conv(e):
    e=_merge_strs(fmt(e))
    e=e.replace('nullptr','null()')
    e=re.sub(r'_p->', 'pp.', e)
    e=re.sub(r'_c->', 'cc.', e)
    e=re.sub(r'_u->', 'uu.', e)
    e=re.sub(r'\b_u\b', 'u', e)
    e=re.sub(r'\b_c\b', 'c', e)
    e=e.replace('->','.')
    e=re.sub(r'pp\.tokens\s*\[([^\]]*)\]', r'(*pp.tokens.add(\1 as usize))', e)
    e=re.sub(r'(\w+)\.push_back\(', r'\1.push(', e)
    e=re.sub(r'(\w+)\.size\b', r'\1.len() as AlifIntT', e)
    e=re.sub(r'\b(?!pp\b)(?!ste\b)(?!_mod\b)(\w+)\.(lineNo|colOffset|endLineNo|endColOffset|type_|type)\b',
             r'(*(\1 as *mut AlifPToken)).\2', e)
    e=re.sub(r'(?<![\w.])EXTRA(?![\w(])',
             'startLineNo , startColOffset , endLineNo , endColOffset , pp.astMem', e)
    e=re.sub(r'\b_p\b', 'p', e)
    e=re.sub(r'\b([A-Za-z_]\w*)\b', lambda m: RULE_PREFIX+m.group(1) if (m.group(1) in RULES and not m.group(1).startswith('alifRust')) else m.group(1), e)
    e=re.sub(r'\balif(\d+(?:_loop\d+|_gather)?)\(', r'alifRustParser_alif\1(', e)
    e=re.sub(r'alifParserEngine_(\w+)\(', r'alifRustP_\1(', e)
    e=re.sub(r'alifParserEngineError_stackOverflow\(', 'alifRustP_stackOverflow(', e)
    e=e.replace('alifErr_occurred()','alifRustP_errOccurred()')
    e=re.sub(r'alifNew_genericSeq\(', 'alifRustP_newGenericSeq(', e)
    e=re.sub(r'ASDL_SEQ_SETUNTYPED\(', 'alifRustP_seqSetUntyped(', e)
    e=re.sub(r'\(ASDLSeq \*\)', '', e)
    e=re.sub(r'pp\.level \+\+ == MAXSTACK','pp.level >= MAXSTACK',e)
    e=re.sub(r'pp\.level --','pp.level -= 1',e)
    e=re.sub(r'pp\.level \+\+','pp.level += 1',e)
    e=re.sub(r'pp\.errorIndicator\b(?!\s*=[^=])','pp.errorIndicator != 0',e)
    e=e.replace('! pp.errorIndicator != 0','pp.errorIndicator == 0')
    e=e.replace('!pp.errorIndicator != 0','pp.errorIndicator == 0')
    return e

def split_top(toks, sep='and'):
    parts=[]; cur=[]; d=0
    for t in toks:
        if t in ('(','[','{'): d+=1
        elif t in (')',']','}'): d-=1
        if d==0 and t==sep:
            parts.append(cur); cur=[]
        else:
            cur.append(t)
    parts.append(cur)
    return parts

def strip_parens(t):
    while True:
        r=_strip_one(t)
        if r is t or r == t:
            return r
        t = r

def _strip_one(t):
    if t and t[0]=='(' and t[-1]==')':
        d=0
        for i,ch in enumerate(t):
            if ch=='(': d+=1
            elif ch==')':
                d-=1
                if d==0 and i!=len(t)-1: return t
        return t[1:-1]
    return t

def top_index(toks, ch):
    d=0
    for i,t in enumerate(toks):
        if t in ('(','[','{'): d+=1
        elif t in (')',']','}'): d-=1
        elif d==0 and t==ch: return i
    return -1

def is_assign(c):
    return len(c)>2 and c[0].isidentifier() and c[1]=='='

PREDICATES=('alifRustP_lookahead','alifRustP_isMemorized','alifRustP_errOccurred',
            'alifRustP_expectTokenForced','alifRustP_fillToken')

INT_VARS=set()
REALVARS={}
COMPUNIT_VARS=set()

def wrap_predicates(txt, names=None):
    out=''; i=0
    names=names or ('alifRustP_lookahead','alifRustP_isMemorized','alifRustP_errOccurred')
    while i < len(txt):
        hit=None
        for n in names:
            if txt.startswith(n, i):
                j=txt.find('(', i)
                if j>0:
                    hit=(j, n)
                    break
        if not hit:
            out+=txt[i]; i+=1; continue
        j=hit[0]
        depth=0; k=j
        while k < len(txt):
            if txt[k]=='(': depth+=1
            elif txt[k]==')':
                depth-=1
                if depth==0: break
            k+=1
        call=txt[i:k+1]
        rest=txt[k+1:]
        if rest.lstrip().startswith('!= 0'):
            out+=call; i=k+1
        else:
            out+='('+call+' != 0)'; i=k+1
    return out

def wrap_pointers(txt):
    out=''; i=0
    names=('alifRustP_expectToken','alifRustP_nameToken','alifRustP_numberToken','alifRustP_lastNonWhitespace')
    while i < len(txt):
        hit=None
        for n in names:
            if txt.startswith(n+'(' , i):
                hit=n; break
        if not hit:
            out+=txt[i]; i+=1; continue
        j=i+len(hit)
        depth=0; k=j
        while k < len(txt):
            if txt[k]=='(': depth+=1
            elif txt[k]==')':
                depth-=1
                if depth==0: break
            k+=1
        call=txt[i:k+1]; rest=txt[k+1:]
        if rest.lstrip().startswith('.is_null()') or rest.lstrip().startswith('!= 0'):
            out+=call
        else:
            out+='(!'+call+'.is_null())'
        i=k+1
    return out

STE_INT_FIELDS={'type_','type','needsClassDict','needsClassClosure','generator','coroutine','nested'}
STE_PTR_FIELDS={'symbols','varNames','name','id','children','directives','mangledNames'}


def _scalarize(t):
    t=t.strip()
    if not t: return t
    if t.startswith('(') and t.endswith(')'):
        depth=0; _ok=True
        for _k,_ch in enumerate(t):
            if _ch=='(': depth+=1
            elif _ch==')':
                depth-=1
                if depth==0 and _k!=len(t)-1: _ok=False; break
        if _ok:
            inner=t[1:-1]
            parts=re.split(r'(\|\||&&)', inner)
            if len(parts)>1:
                return '(' + ''.join(_scalarize(_p) if _i%2==0 else _p for _i,_p in enumerate(parts)) + ')'
    if t.startswith('!') and 'is_null' not in t and '==' not in t and '!=' not in t:
        return '('+t[1:].strip()+' == 0)'
    if re.match(r'^alifRustC_(?:ste|alifUStr|alifSet|alifST|alifErr|alifList|alifDict|alifSymtable|tuple|ast)\w*\(.*\)$', t, re.S):
        return '('+t+' != 0)'
    return t


def bool_cond(c):
    import os as _os, sys as _sys
    if _os.environ.get('ALIF_DEBUG_BOOL'):
        print('BOOL:', ' '.join(c)[:160], file=_sys.stderr)
    txt=conv(c)
    _parts=re.split(r'(\|\||&&)', txt)
    if len(_parts)>1:
        return ''.join(_scalarize(_p) if _i%2==0 else _p for _i,_p in enumerate(_parts))
    if re.match(r'^[A-Za-z_]\w*$', txt) and txt in INT_VARS:
        return f'({txt} != 0)'
    if re.match(r'^pp\.(level|mark|fill|size|errorIndicator|nKeywordList|startRule|parsingStarted|startingLineNo|startingColOffset|flags|featureVersion|callInvalidRules)$', txt):
        return f'({txt} != 0)'
    if re.match(r'^\(\*\w+\)\.(tempSymbols|fastHidden|pushedLocals)$', txt):
        return f'(!{txt}.is_null())'
    if re.match(r'^cc\.(filename|st|constCache|u_|stack)$', txt):
        return f'(!{txt}.is_null())'
    if re.match(r'^cc\.(optimize|interactive)$', txt):
        return f'({txt} != 0)'
    m_ste=re.match(r'^([A-Za-z_]\w*)\.ste\.(\w+)$', txt)
    if m_ste and m_ste.group(2) in STE_FIELDS:
        _call='alifRustC_'+STE_FIELDS[m_ste.group(2)]+'((*'+m_ste.group(1)+').ste)'
        return f'(!{_call}.is_null())' if m_ste.group(2) in STE_PTR_FIELDS else f'({_call} != 0)'
    if re.match(r'^(?:alifRustC_)?(?:ste|alifUStr|alifSet|alifST|alifErr|alifList|alifDict|alifSymtable|tuple|ast)\w*\s*\(.*\)$', txt, re.S):
        return f'({txt} != 0)'
    m_neg=re.match(r'^!(?![=])([\w.()\[\]*]+)$', txt)
    if m_neg and 'is_null' not in txt and '!' not in m_neg.group(1):
        return f'({m_neg.group(1)}.is_null())'
    m_call=re.match(r'^!\s*([A-Za-z_]\w*\([^()]*(?:\([^()]*\)[^()]*)*\))$', txt)
    if m_call:
        return f'({m_call.group(1)} == 0)'
    txt=re.sub(r'!\s*((?:alifRustC_|alifRustAST_|alifUStr_|_alifUStr_|alifST_|alifSet_|alifDict_|alifList_|alifErr_|alifSymtable_)\w*\s*\([^()]*(?:\([^()]*\)[^()]*)*\))', r'(\1 == 0)', txt)
    txt=wrap_predicates(txt)
    txt=wrap_pointers(txt)
    return txt

def emit_if(cond, th, el, ind):
    import os as _os
    if _os.environ.get('ALIF_DEBUG_COND'):
        import sys as _sys
        print('COND:', ' '.join(cond), file=_sys.stderr)
    pad='    '*ind
    clauses=[strip_parens(c) for c in split_top(cond)]
    if len(clauses)>1 and any(is_assign(c) for c in clauses):
        lines=[]; depth=0
        for c in clauses:
            p2='    '*(ind+depth)
            if top_index(c, ',')>=0:
                i2=top_index(c, ',')
                a=c[:i2]; b=c[i2+1:]
                lines.append(p2+f'{a[0]} = '+conv(a[2:])+';')
                lines.append(p2+'if '+bool_cond(b)+' {')
                depth+=1
            elif is_assign(c):
                chk = f'{c[0]} != 0' if c[0] in INT_VARS else f'!{c[0]}.is_null()'
                lines.append(p2+f'{c[0]} = '+conv(c[2:])+';')
                lines.append(p2+f'if {chk} {{')
                depth+=1
            else:
                lines.append(p2+'if '+bool_cond(c)+' {')
                depth+=1
        body='    '*(ind+depth)+th.strip()
        closing=''.join('\n'+'    '*(ind+k)+'}' for k in range(depth,0,-1))
        return '\n'.join(lines)+'\n'+body+closing+el
    c=clauses[0] if len(clauses)==1 else strip_parens(cond)
    if c and c[0]=='!' and 'data' in c and len(c)==4:
        return pad+'// (AlifPArray allocation check dropped: Rust Vec aborts on OOM)'
    if len(c)>=3 and c[0]=='!' and any('push' in t for t in c):
        return pad+conv(c[1:])+';'
    if len(c)==2 and c[0]=='!':
        if c[1] in INT_VARS:
            return pad+f'if {c[1]} == 0 {th}{el}'
        return pad+f'if {c[1]}.is_null() {th}{el}'
    if top_index(c, ',')>=0 and is_assign(strip_parens(c[:top_index(c, ',')])):
        i2=top_index(c, ',')
        a=strip_parens(c[:i2]); b=c[i2+1:]
        return (pad+f'{a[0]} = '+conv(a[2:])+';\n'+pad+'if '+bool_cond(b)+' '+th.strip()+el)
    if is_assign(c):
        chk = f'{c[0]} != 0' if c[0] in INT_VARS else f'!{c[0]}.is_null()'
        return (pad+f'{c[0]} = '+conv(c[2:])+';\n'+pad+f'if {chk} {th}{el}')
    if False:
        i2=top_index(c, ',')
        a=strip_parens(c[:i2]); b=c[i2+1:]
        return (pad+f'{a[0]} = '+conv(a[2:])+';\n'+pad+f'if !{a[0]}.is_null() {{\n'
                +pad+'    if '+bool_cond(b)+' '+th.strip()+'\n'+pad+'}'+el)
    return pad+'if '+bool_cond(c)+' '+th+el

class P:
    def __init__(s,t): s.t=t; s.i=0
    def pk(s,k=0): return s.t[s.i+k] if s.i+k<len(s.t) else None
    def eat(s,v=None):
        tok=s.pk()
        if v is not None and tok!=v: raise SystemExit('want %r got %r'%(v,tok))
        s.i+=1; return tok
    def expr(s, stops=(';',)):
        out=[]; d=0
        while s.pk() is not None:
            v=s.pk()
            if d==0 and v in stops: break
            if v in ('(','[','{'): d+=1
            elif v in (')',']','}'):
                if d==0: break
                d-=1
            out.append(s.eat())
        return out

DECL=re.compile(r'^([A-Za-z_]\w*)(\s*\*?)\s*(\w+)\s*(\{\s*\}|=\s*(.+))?$')
TYPES={'ExprTy','StmtTy','ASDLExprSeq','ASDLStmtSeq','AlifPToken','AlifIntT','AlifSizeT','AlifObject','ArgumentsTy','ArgTy','KeywordTy','AliasTy','ComprehensionTy','WithItemTy','KeyValuePair','NameDefaultPair','SlashWithDefault','StarEtc','AugOperator','KeywordOrStar','ResultTokenWithMetadata','TypeParamTy','ASDLSeq','ASDLKeywordSeq','ASDLIdentifierSeq','ASDLIntSeq','ASDLComprehensionSeq','ASDLAliasSeq','ASDLWithItemSeq','ASDLExcepthandlerSeq','ASDLTypeParamSeq','ASDLArgSeq','ExprSeq','int','char','void','ModuleTy','ExcepthandlerTy'}

def _txt_of(toks):
    t=' '.join(toks).strip()
    return t.lstrip('*').strip() if t.startswith('*') else t

_EXTRAMAP=None
def extramap():
    global _EXTRAMAP
    if _EXTRAMAP is None:
        try:
            import json, os
            for _cand in ('extramap.json', '../extramap.json', '/tmp/extramap.json'):
                if os.path.exists(_cand):
                    _EXTRAMAP=json.load(open(_cand))
                    break
            else:
                _EXTRAMAP={}
        except Exception:
            _EXTRAMAP={}
    return _EXTRAMAP

def _return_if_error(txt):
    m=re.match(r'^RETURN_IF_ERROR\(([\s\S]*)\);?$', txt.strip())
    if not m: return None
    return f'if {conv(m.group(1).split())} == -1 {{ return ERROR; }}'

DECL_BRACE=re.compile(r'^([A-Za-z_]\w*)\s*\*\s*([A-Za-z_]\w*)\s*\{\s*\}\s*(?:,\s*\*?\s*([A-Za-z_]\w*)\s*\{\s*\}\s*)*;?$')


def stmt_from_tokens(s, toks, ind):
    _txt=' '.join(toks)
    _m=DECL_BRACE.match(_txt)
    if _m:
        _ty=_m.group(1)
        _out=[]
        for _nm in re.findall(r'\*?\s*([A-Za-z_]\w*)\s*\{\s*\}', _txt):
            _out.append('    '*ind+f'let mut {_nm}: *mut {_ty} = null();')
        return '\n'.join(_out)
    st,si=s.t,s.i
    s.t=list(toks)+[';']; s.i=0
    r=stmt(s,ind)
    s.t,s.i=st,si
    return r

def stmt(s, ind):
    pad='    '*ind
    if s.pk()=='RETURN_IF_ERROR':
        _e=s.i
        s.eat(); s.eat('(')
        _x=s.expr((')',)); s.eat(')'); s.eat(';')
        return pad+f'if {conv(_x)} == -1 {{ return ERROR; }}'
    v=s.pk()
    if v=='{':
        s.eat(); body=[]; _guard=0
        while s.pk()!='}':
            if s.pk() is None: break
            _p0=s.i
            body.append(stmt(s,ind+1))
            _guard+=1
            if s.i==_p0 or _guard>20000: break
        s.eat(); return pad+'{\n'+'\n'.join(body)+'\n'+pad+'}'
    if v=='if':
        import os as _o2, sys as _s2
        if _o2.environ.get('ALIF_DEBUG_IF'):
            print('IFTOK:', ' '.join(s.t[s.i:s.i+8]), file=_s2.stderr)
        s.eat(); s.eat('('); cond=s.expr((')',)); s.eat(')')
        th=stmt(s,ind).strip()
        if not th.startswith('{'): th='{ '+th+' }'
        el=''
        if s.pk()=='else':
            s.eat(); e2=stmt(s,ind).strip()
            if not e2.startswith('{'): e2='{ '+e2+' }'
            el=' else '+e2
        return pad+emit_if(cond, th, el, ind)
    if v=='switch' and __import__('os').environ.get('ALIF_EXTRA_FUNCS'):
        s.eat(); s.eat('('); cond=s.expr((')',)); s.eat(')'); s.eat('{')
        arms=[]
        while s.pk() not in ('}', None):
            if s.pk()=='case':
                s.eat(); lab=s.expr((':',)); s.eat(':')
            elif s.pk()=='default':
                s.eat(); s.eat(':'); lab=['_']
            else:
                break
            body=[]
            while s.pk() not in ('case','default','}', None):
                if s.pk()=='break':
                    s.eat()
                    if s.pk()==';': s.eat()
                    break
                _p0=s.i
                body.append(stmt(s,ind+1))
                if s.i==_p0: break
            _body='\n'.join(body)
            _body=re.sub(r'\n\s*break;\s*(?=\n|$)', '', _body)
            _body=re.sub(r'\{\s*\n\s*break;\s*\n\s*\}', '{}', _body)
            arms.append((conv(lab), _body))
        if s.pk()=='}': s.eat()
        out=[pad+'match '+conv(cond)+' {']
        for lab,body in arms:
            out.append(pad+'    '+lab+' => {')
            out.append(body)
            out.append(pad+'    }')
        out.append(pad+'}')
        return '\n'.join(out)
    if v=='while':
        s.eat(); s.eat('('); cond=s.expr((')',)); s.eat(')')
        body=stmt(s,ind)
        cl=[strip_parens(c) for c in split_top(cond)]
        body_txt=body.strip()
        if body_txt.startswith('{') and body_txt.endswith('}'):
            body_txt=body_txt[1:-1].strip()
        if len(cl)>1 and all(is_assign(c) for c in cl):
            seq=''
            for c in cl:
                chk = f'{c[0]} == 0' if c[0] in INT_VARS else f'{c[0]}.is_null()'
                seq+=pad+'    '+f'{c[0]} = '+conv(c[2:])+f'; if {chk} {{ break; }}\n'
            return (pad+'loop {\n'+seq+pad+'    '+body_txt+'\n'+pad+'}')
        if is_assign(cl[0]):
            name=cl[0][0]
            chk = f'{name} == 0' if name in INT_VARS else f'{name}.is_null()'
            return (pad+'loop {\n'+pad+'    '+f'{name} = '+conv(cl[0][2:])+f'; if {chk} {{ break; }}\n'
                    +pad+'    '+body_txt+'\n'+pad+'}')
        cond_out=bool_cond(cl[0])
        if not body.strip().startswith('{'): body=pad+'{\n'+pad+'    '+body.strip()+'\n'+pad+'}'
        return pad+'while '+cond_out+' '+body.strip()
    if v=='for':
        s.eat(); s.eat('(')
        init=s.expr((';',)); s.eat(';')
        cond=s.expr((';',)); s.eat(';')
        step=s.expr((')',)); s.eat(')')
        body=stmt(s,ind)
        if not body.strip().startswith('{'): body=pad+'{\n'+pad+'    '+body.strip()+'\n'+pad+'}'
        # init as a statement (strip the trailing semicolon conv adds)
        init_s=stmt_from_tokens(s,init,ind)
        return pad+'{\n'+init_s+'\n'+pad+'    while '+conv(cond)+' {\n'+pad+'        '+body.strip().strip('{}').strip()+'\n'+pad+'        '+conv(step)+';\n'+pad+'    }\n'+pad+'}'
    if v in ('break','continue'):
        s.eat()
        if s.pk()==';': s.eat()
        return pad+v+';'
    if v=='return':
        s.eat(); e=s.expr((';',))
        if s.pk()==';': s.eat()
        return pad+'return '+conv(e)+';'
    if v=='goto':
        s.eat(); l=s.eat()
        if s.pk()==';': s.eat()
        return pad+"break 'done;"
    if v=='done' and s.pk(1)==':':
        s.eat(); s.eat(':'); return pad+'// done:'
    if (s.t[s.i] in ('AlifIntT','AlifSizeT','int') and re.match(r'^[A-Za-z_]\w*$', s.t[s.i+1] or '')
            and s.t[s.i+2:s.i+4]==['{','}']):
        _ty='i64' if s.t[s.i]=='AlifSizeT' else 'i32'
        _nm=s.t[s.i+1]
        INT_VARS.add(_nm)
        s.i+=4
        if s.pk()==';': s.eat()
        return pad+f'let mut {_nm}: {_ty} = 0;'
    e=s.expr((';',))
    if s.pk()==';': s.eat()
    txt=' '.join(e).rstrip(';').strip()
    _ci=top_index(e, ',')
    if _ci>0 and is_assign(strip_parens(e[:_ci])):
        return pad+conv(strip_parens(e[:_ci]))+';'
    _parts=[]; _cur=[]; _d=0
    for _t in e:
        if _t in ('(','[','{'): _d+=1
        elif _t in (')',']','}'): _d-=1
        if _d==0 and _t==',': _parts.append(_cur); _cur=[]
        else: _cur.append(_t)
    if _cur: _parts.append(_cur)
    if len(_parts)>1:
        _m0=DECL.match(' '.join(_parts[0]).rstrip(';').strip())
        if _m0 and _m0.group(1) in ('AlifIntT','AlifSizeT','int'):
            _ty='i64' if _m0.group(1)=='AlifSizeT' else 'i32'
            _out=[]
            for _pt in _parts:
                _t=' '.join(_pt).rstrip(';').strip()
                if '=' in _t:
                    _lhs,_rhs=_t.split('=',1)
                    _mn=re.search(r'([A-Za-z_]\w*)\s*$', _lhs.strip())
                    if _mn:
                        INT_VARS.add(_mn.group(1))
                        _out.append(pad+f'let mut {_mn.group(1)}: {_ty} = {conv(_rhs.split())};')
                        continue
                _mn=re.search(r'([A-Za-z_]\w*)\s*$', _t)
                if _mn:
                    INT_VARS.add(_mn.group(1))
                    _out.append(pad+f'let mut {_mn.group(1)}: {_ty} = 0;')
            if _out:
                return '\n'.join(_out)
        if _m0 and _m0.group(1) in ('CompilerUnit','AlifPToken','AlifCompilerInlinedComprehensionState','AlifCompilerFlags','AlifCompileFBlockInfo'):
            _ty=_m0.group(1)
            _out=[stmt_from_tokens(s,_parts[0],ind)]
            for _pt in _parts[1:]:
                _out.append(stmt_from_tokens(s,(_ty+' * '+_txt_of(_pt)).split(),ind))
            return '\n'.join(_out)
    mp=re.match(r'^AlifPArray\s+(\w+)\s*\{\s*\}\s*;?$', txt)
    if mp:
        return pad+f'let mut {mp.group(1)}: Vec<*mut c_void> = Vec::new();'
    m=DECL.match(txt)
    if m and m.group(1) not in TYPES and not m.group(2):
        m=None
    if m and not m.group(5):
        ty,star,name=m.group(1),m.group(2),m.group(3)
        if star and ty in ('CompilerUnit','AlifCompilerInlinedComprehensionState'):
            REALVARS[name]=ty
            if ty=='CompilerUnit': COMPUNIT_VARS.add(name)
            return pad+f'let mut {name}: *mut {ty} = null();'
        if star: return pad+f'let mut {name}: *mut c_void = null();'
        if ty in ('AlifIntT','AlifSizeT','int'):
            INT_VARS.add(name)
            return pad+f'let mut {name}: i32 = 0;'
        return pad+f'let mut {name}: *mut c_void = null();'
    if m and m.group(5):
        ty,star,name,init=m.group(1),m.group(2),m.group(3),m.group(5)
        rhs=conv(init.split())
        if star and ty in ('CompilerUnit','AlifPToken','AlifCompilerInlinedComprehensionState','AlifCompilerFlags','AlifCompileFBlockInfo'):
            REALVARS[name]=ty
            if ty=='CompilerUnit': COMPUNIT_VARS.add(name)
            return pad+f'let mut {name} = {rhs} as *mut {ty};'
        if ty in ('AlifIntT','AlifSizeT','int'):
            INT_VARS.add(name)
            if any(k in rhs for k in ('&&','||','!')):
                return pad+f'let mut {name}: i32 = if {bool_cond(init.split())} {{ 1 }} else {{ 0 }};'
        if any(k in rhs for k in ('alifRustP_updateMemo(','alifRustP_isMemorized(','alifRustP_lookahead')):
            INT_VARS.add(name)
        return pad+f'let mut {name} = '+rhs+';'
    return pad+conv(e)+';'

def body_of(name):
    src=open(SRC,encoding='utf-8').read()
    m=re.search(r'\n(?:static\s+)?[A-Za-z_][\w\s\*]*?\b'+name+r'\s*\((?:(?!;)[\s\S])*?\b(?:AlifParser\s*\*\s*_p|AlifCompiler\s*\*\s*_c|CompilerUnit\s*\*\s*_u)\b(?:(?!;)[\s\S])*?\)\s*\{', src)
    if not m:
        m=re.search(r'\n(?:static\s+)?[A-Za-z_][\w\s\*]*?\b'+name+r'\s*\(([^;{]*?)\)\s*\{', src)
    if not m: raise SystemExit('not found '+name)
    i=m.end(); d=1; n=len(src)
    while i<n and d:
        c=src[i]
        if c=='"':
            i+=1
            while i<n:
                if src[i]=='\\': i+=2; continue
                if src[i]=='"': i+=1; break
                i+=1
            continue
        if c=="'":
            i+=1
            while i<n:
                if src[i]=='\\': i+=2; continue
                if src[i]=="'": i+=1; break
                i+=1
            continue
        if src.startswith('/*', i):
            j=src.find('*/', i+2); i = n if j<0 else j+2; continue
        if src.startswith('//', i):
            j=src.find('\n', i); i = n if j<0 else j; continue
        if c=='{': d+=1
        elif c=='}': d-=1
        i+=1
    return src[m.end():i-1]

def _fix_bit_tests(text):
    # `x & FLAG` used as a condition operand must become a comparison.
    out = []
    import os as _o3, sys as _s3
    for line in text.split('\n'):
        if _o3.environ.get('ALIF_DEBUG_BITS') and 'DEF_LOCAL' in line:
            print('BITS-IN:', repr(line[:120]), file=_s3.stderr)
        if (('if ' in line or 'while ' in line)
                and ('&&' in line or '||' in line or re.search(r'\b(and|or)\b', line))):
            line = re.sub(r'(?<![&\w])(\w+) & ([A-Z][A-Z0-9_]+)\b(?!\s*[=!<>])',
                          r'((\1 & \2) != 0)', line)
        out.append(line)
    return '\n'.join(out)


def post(text):
    text=re.sub(r'\bif \((\*\w+)\)\.(tempSymbols|fastHidden|pushedLocals) \{',
                r'if !(\1).\2.is_null() {', text)
    text=re.sub(r'(?<![\w.*)])_flags\.(flags|featureVersion)\b', r'(*_flags).\1', text)
    text=_fix_bit_tests(text)
    # int operand in a condition: `&& x {` / `|| x {` where x is an int variable
    if INT_VARS:
        _alt='|'.join(sorted(INT_VARS, key=len, reverse=True))
        text=re.sub(r'(&&|\|\|)\s*('+_alt+r')\b(?!\s*[=!<>+\-*/&|.])', r'\1 \2 != 0', text)
    # `T * a { }, * b { };` never reaches the declaration branch; fix it on the text.
    def two_decl_brace(m):
        ind, ty, a, b = m.group(1), m.group(2), m.group(3), m.group(4)
        return (f'{ind}let mut {a}: *mut {ty} = null();\n'
                f'{ind}let mut {b}: *mut {ty} = null();')
    text=re.sub(r'^([ \t]*)([A-Z]\w*) \* (\w+) \{ \},\* (\w+) \{ \};$', two_decl_brace, text, flags=re.M)
    # A bare int-returning bridge call used as an if condition.
    text=re.sub(r'(?<![\w.])ste\.(symbols|varNames|name|id|children|directives|mangledNames|type_|type|needsClassDict|needsClassClosure|generator|coroutine|nested)\b',
                lambda m: 'alifRustC_'+STE_FIELDS[m.group(1)]+'(ste)', text)
    text=re.sub(r'((?:\*\()?[A-Za-z_][\w.]*\)?)\.ste\.(\w+)',
                lambda m: 'alifRustC_'+STE_FIELDS[m.group(2)]+'('+m.group(1)+'.ste)' if m.group(2) in STE_FIELDS else m.group(0),
                text)
    for _v in COMPUNIT_VARS:
        text=re.sub(r'(?<![\w.*)])'+_v+r'\.(metadata|ste|scopeType|private_|staticAttributes|deferredAnnotations|instrSequence|nfBlocks|inInlinedComp|fBlock)\b',
                    r'(*'+_v+r').\1', text)
    text=re.sub(r'\bif (alifRustC_(?:ste|tuple)\w*\([^()]*\)) \{', r'if \1 != 0 {', text)
    text=re.sub(r'(&&\s*|\|\|\s*)!(alifRustC_(?:_?alif)?(?:ste|tuple|UStr|Set|ST|Err|List|Dict|Symtable)\w*\([^()]*\))',
                r'\1(\2 == 0)', text)
    for _ in range(3):
        _new=re.sub(r'(\bif |&&\s*|\|\|\s*)(alifRustC_(?:_?alif)?(?:ste|tuple|UStr|Set|ST|Err|List|Dict|Symtable)\w*\([^()]*\))',
                    r'\1(\2 != 0)', text)
        if _new==text: break
        text=_new

    if REALVARS:
        def _cast(m):
            nm=m.group(2)
            if (nm in REALVARS and ' as *mut ' not in m.group(3)
                    and not re.match(r'^\s*[A-Z]\w*\s*\{', m.group(3))):
                return f'{m.group(1)}{nm} = {m.group(3)} as *mut {REALVARS[nm]};'
            return m.group(0)
        text=re.sub(r'^(\s*)([A-Za-z_]\w*) =\s*([^;\n]+);$', _cast, text, flags=re.M)
    text=text.replace('flags | =', 'flags |=')
    text=re.sub(r'\b(\w+_)\s*::\s*(\w+)\b', r'\1__\2', text)
    text=re.sub(r'\balifParserEngine_(\w+)\b', r'alifRustP_\1', text)
    text=re.sub(r'\balifAST_(\w+)\b', r'alifRustAST_\1', text)
    text=text.replace('(void *(*)(AlifParser *))', '').replace('(void * (*)(AlifParser *))', '')
    text=re.sub(r'(alifRustP_lookahead\w*\(\s*[^,]*,\s*)(alifRustP_\w+|alifRustParser_\w+)(?=\s*,)',
                r'\1\2 as *const () as *mut c_void', text)
    text=re.sub(r'\(\s*([A-Z]\w*(?:\s*\*)?)\s*\)\s*(?=[A-Za-z_(])', '', text)
    text=re.sub(r'\((\w+)\)\s*\.', r'\1.', text)
    text=re.sub(r'(?<=[(,])\s*&\s*(\w+)\b(?=\s*[,)])', r'(&mut \1 as *mut _ as *mut c_void)', text)
    text=re.sub(r'\b(\w+)\.V\.name\.name\b', r'alifRustAST_nameOf(\1)', text)
    text=re.sub(r'\b(\w+) \? ', r'\1 ? ', text)
    text=re.sub(r'\bres = (alifRustP_raise\w+\([^;]*\));', r'\1;', text)
    text=re.sub(r'\.type\b(?![_\w])', '.type_', text)
    text=re.sub(r'\b(\w+)\.V\.call\.args\b', r'alifRustAST_callArgs(\1)', text)
    text=re.sub(r'\b(\w+)\.key\b', r'alifRustAST_compKey(\1)', text)
    text=re.sub(r'\b(\w+)\.val\b', r'alifRustAST_compVal(\1)', text)
    text=re.sub(r'\b(\w+)\.V\.call\.keywords\b', r'alifRustAST_callKeywords(\1)', text)
    text=re.sub(r'RAISE_SYNTAX_ERROR_INVALID_TARGET\(([^,]+),\s*([^)]+)\)', r'alifRustP_raiseInvalidTarget(p, \1, \2)', text)
    text=re.sub(r'RAISE_SYNTAX_ERROR\(\s*("(?:[^"\\]|\\.)*")\s*\)', r'alifRustP_raiseSyntax(p, concat!(\1, "\\0").as_ptr() as *const u8)', text)
    text=re.sub(r'RAISE_INDENTATION_ERROR\(\s*("(?:[^"\\]|\\.)*")\s*\)', r'alifRustP_raiseIndent(p, concat!(\1, "\\0").as_ptr() as *const u8)', text)
    text=re.sub(r'(alifRustP_lookaheadWithString\([^,]+,[^,]+,[^,]+,\s*)("(?:[^"\\]|\\.)*")\)',
                r'\1concat!(\2, "\\0").as_ptr() as *const u8)', text)
    text=re.sub(r'(alifRustP_expectSoftKeyword\([^,]+,\s*)("(?:[^"\\]|\\.)*")\)',
                r'\1concat!(\2, "\\0").as_ptr() as *const u8)', text)
    text=re.sub(r'(alifRustP_expectTokenForced\([^,]+,[^,]+,\s*)("(?:[^"\\]|\\.)*")\)',
                r'\1concat!(\2, "\\0").as_ptr() as *const u8)', text)
    text=re.sub(r'RAISE_SYNTAX_ERROR\(\s*("(?:[^"\\]|\\.)*")\s*,\s*([^)]+)\)',
                r'alifRustP_raiseSyntax1(p, concat!(\1, "\\0").as_ptr() as *const u8, \2)', text)
    text=re.sub(r'RAISE_INDENTATION_ERROR\(\s*("(?:[^"\\]|\\.)*")\s*,\s*([^)]+)\)',
                r'alifRustP_raiseIndent1(p, concat!(\1, "\\0").as_ptr() as *const u8, \2)', text)
    text=re.sub(r'(?<![\w:])\b(Load|Store|Del)\b(?![\w:])', r'ExprContext___\1', text)
    text=text.replace('ALIF_TRUE','alifRustP_alifTrue()').replace('ALIF_FALSE','alifRustP_alifFalse()').replace('ALIF_NONE','alifRustP_alifNone()')
    text=re.sub(r'\(?(\w+)\)?\s*\?\s*([^:?\n]+?) :\s*(alifRustAST_\w+\([^)]*\)|alifRustP_\w+\([^)]*\)|null\(\)|core::ptr::null_mut\(\))',
                r'(if !\1.is_null() { \2 } else { \3 })', text)
    text=re.sub(r'(alifRustP_newGenericSeq\(\s*)([^,]+?),', r'\1\2 as i64,', text)
    text=re.sub(r'cc\.u_\.', '(*cc.u_).', text)
    text=re.sub(r'(?<=[(,])u(?=[,)])', 'u as *mut c_void', text)
    _em=extramap()
    if _em:
        def _sub_names(txt):
            # Never rewrite inside string literals: an error message must stay
            # byte-identical to the C++ one.
            out=[]
            for k,seg in enumerate(re.split(r'("(?:[^"\\]|\\.)*")', txt)):
                out.append(seg if k % 2 else
                           re.sub(r'\b([A-Za-z_]\w*)\b',
                                  lambda m: _em[m.group(1)]['rust'] if m.group(1) in _em else m.group(1), seg))
            return ''.join(out)
        text=_sub_names(text)
    text=re.sub(r'\bCAPSULE_NAME\b', 'capsule_name()', text)
    text=re.sub(r'\bALIF_ELLIPSIS\b', 'alifRustC_ellipsis()', text)
    text=re.sub(r'SYMBOL_TO_SCOPE\(((?:[^()]|\([^()]*\))*)\)', r'alifRustC_symbolToScope(\1)', text)
    if __import__('os').environ.get('ALIF_EXTRA_FUNCS'):
        text=re.sub(r'\balifRustP_alifTrue\b', 'alifRustC_alifTrue', text)
        text=re.sub(r'\balifRustP_alifFalse\b', 'alifRustC_alifFalse', text)
        text=re.sub(r'\balifRustP_alifNone\b', 'alifRustC_alifNone', text)
    text=re.sub(r'\bALIFTUPLE_GET_ITEM\b', 'alifRustC_tupleGetItem', text)
    text=re.sub(r'\bALIFTUPLE_GET_SIZE\b', 'alifRustC_tupleGetSize', text)
    text=re.sub(r'\bALIFTUPLE_SET_ITEM\b', 'alifRustC_tupleSetItem', text)
    text=re.sub(r'\bALIFTUPLE_CHECKEXACT\b', 'alifRustC_tupleCheckExact', text)
    text=re.sub(r'\b_alifExcKeyError_\b', 'alifRustC_excKeyError()', text)
    text=re.sub(r'\b_alifExcSystemError_\b', 'alifRustC_excSystemError()', text)
    text=re.sub(r'\bALIFCOMPILERFLAGS_INIT\b', 'AlifCompilerFlags{flags:0,featureVersion:0}', text)
    text=re.sub(r'&?\s*ALIF_ID\s*\(\s*__class__\s*\)', 'alifRustC_idClass()', text)
    text=re.sub(r'&?\s*ALIF_ID\s*\(\s*__classDict__\s*\)', 'alifRustC_idClassDict()', text)
    text=re.sub(r'\b(alifRustC_\w+)\(\s*0\s*\)', r'\1(null())', text)
    text=re.sub(r'\bsizeof\(\s*CompilerUnit\s*\)', 'core::mem::size_of::<CompilerUnit>() as i64', text)
    text=re.sub(r'\bsizeof\(\s*AlifCompiler\s*\)', 'core::mem::size_of::<AlifCompiler>() as i64', text)
    text=re.sub(r'(alifRustC__?alifUStr_equalTo\w+)\(([^,()]+),\s*"([^"\\]*)"\)',
                lambda m: m.group(1)+'('+m.group(2)+', b"'+m.group(3)+'\\0".as_ptr())', text)
    text=re.sub(r'(?<![\w.*])_state\.(\w+)', r'(*_state).\1', text)
    text=re.sub(r'[A-Za-z_][\w.]*\.V\.(alifRustAST_\w+)\(', r'\1(', text)
    text=re.sub(r'((?:\*\()?[A-Za-z_][\w.]*\)?)\.V\.attribute\.ctx', r'alifRustC_astAttrCtx(\1)', text)
    text=re.sub(r'((?:\*\()?[A-Za-z_][\w.]*\)?)\.V\.attribute\.attr', r'alifRustC_astAttrAttr(\1)', text)
    text=re.sub(r'\b_mod\.type_?\b', 'alifRustC_astModuleType(_mod)', text)
    text=re.sub(r'((?:\*\()?[A-Za-z_][\w.]*\)?)\.V\.module\.body', r'alifRustC_astModuleBody(\1)', text)
    text=re.sub(r'((?:\*\()?[A-Za-z_][\w.]*\)?)\.V\.interactive\.body', r'alifRustC_astInteractiveBody(\1)', text)
    text=re.sub(r'((?:\*\()?[A-Za-z_][\w.]*\)?)\.V\.expression\.body', r'alifRustC_astExpressionBody(\1)', text)
    text=re.sub(r'\bALIFLIST_GET_SIZE\b', 'alifRustC_listGetSize', text)
    text=re.sub(r'\bALIFLIST_GET_ITEM\b', 'alifRustC_listGetItem', text)
    text=re.sub(r'\bALIFDICT_GET_SIZE\b', 'alifRustC_dictGetSize', text)
    text=re.sub(r'\bScopeType___(Compiler_Scope_\w+)', r'\1', text)
    if __import__('os').environ.get('ALIF_EXTRA_FUNCS'):
        text=re.sub(r'\b(BlockType|ExprContext|ExprK|ModK|StmtK)___(\w+)', r'\2', text)
        text=re.sub(r'\bAlifCompilerOpType\s*::\s*(\w+)', r'\1', text)
    text=re.sub(r'(?<![\w.])u\.(metadata|ste|scopeType|private_|staticAttributes|deferredAnnotations|instrSequence|nfBlocks|inInlinedComp|fBlock)\b',
                r'(*(u as *mut CompilerUnit)).\1', text)
    text=re.sub(r'ALIF_CLEAR\(((?:[^()]|\([^()]*\))*)\)', r'alifRustC_clearObj(&mut (\1) as *mut *mut c_void as *mut c_void)', text)
    text=re.sub(r'ALIF_XDECREF\(((?:[^()]|\([^()]*\))*)\)', r'alifRustC_xdecref(\1)', text)
    text=re.sub(r'ALIF_DECREF\(((?:[^()]|\([^()]*\))*)\)', r'alifRustC_decref(\1)', text)
    text=re.sub(r'ALIF_NEWREF\(((?:[^()]|\([^()]*\))*)\)', r'alifRustC_newref(\1)', text)
    text=re.sub(r'\band\b', '&&', text)
    text=re.sub(r'\bor\b', '||', text)
    text=re.sub(r'\b(\w+) \+\+', r'\1 += 1', text)
    text=re.sub(r'\b(\w+) --', r'\1 -= 1', text)
    text=re.sub(r'\b(children\w*)\s*\[\s*([^\]]*?)\s*\]', r'\1[(\2) as usize]', text)
    text=re.sub(r'\(\*\s*pp\.tokens\.add\(([^)]*)\)\)\s*\.\s*(\w+)',
                r'(**pp.tokens.add(\1)).\2', text)
    lines=text.split('\n')
    if not any('// done:' in l for l in lines):
        return text
    # open a labelled block after the prologue (after the startColOffset line)
    for i,l in enumerate(lines):
        if 'startColOffset' in l or (l.strip().startswith('let') and 'pp.mark;' in l):
            lines.insert(i+1, "    'done: {")
            break
    # close it where the C++ label was
    for i,l in enumerate(lines):
        if '// done:' in l:
            lines[i]='    }'
            break
    return '\n'.join(lines)

if __name__=='__main__':
    name=sys.argv[1]
    INT_VARS.clear()
    p=P(lex(body_of(name)))
    out=[]
    while p.pk() is not None: out.append(stmt(p,1))
    print(post('\n'.join(out)))
