from pathlib import Path
import subprocess,json,hashlib,re,shutil,os
W=Path(__file__).resolve().parent
B=W/'emberdeck';out={}
# Rerun all saved phase-one fixtures with unchanged production binary.
shutil.copytree(W.parent/'probes',W/'r1-fixtures',dirs_exist_ok=True)
out['phase1']={}
for name in ['valid','lowercase_type','no_keyword','parents_rule','parents_text','not_recorded','root_reference','nested_id','ordered_id','empty_section','empty_optional','repeated_statement','bad_term','bad_open_issue','bad_extension','empty','reuse']:
    p=subprocess.run([str(B),'check',str(W/'r1-fixtures'/name)],capture_output=True,text=True)
    out['phase1'][name]={'exit':p.returncode,'stdout':p.stdout}
# Actual rg behavior, explicit paths to isolate binary/encoding from traversal.
u='11111111-1111-4111-8111-111111111111';mark=f'@ed({u})';d=W/'scan-fixtures';d.mkdir(exist_ok=True)
fixtures={'late_nul':b'a'*8001+b'\0\n'+mark.encode()+b'\n','early_nul':b'\0\n'+mark.encode()+b'\n','utf16':(mark+'\n').encode('utf-16'),'latin1':b'\xff'+mark.encode()+b'\n','utf8':mark.encode()+b'\n'}
out['scan']={}
for k,b in fixtures.items():
    p=d/k;p.write_bytes(b)
    r=subprocess.run(['rg','--no-config','--no-mmap','-n','@ed',str(p)],capture_output=True)
    out['scan'][k]={'prefix_binary':b'\0' in b[:8000],'whole_binary':b'\0' in b,'raw_marker':b'@ed(' in b,'rg_exit':r.returncode,'rg_out':r.stdout.decode(errors='replace')}
# Dependency definitions: nested footnotes and reference definitions resolved to fixed point.
def context(body,defs):
    seen=set();todo=re.findall(r'\[\^([^\]]+)\]|\]\[([^\]]+)\]',body)
    while todo:
        pair=todo.pop();key=next(x for x in pair if x)
        if key in seen:continue
        seen.add(key);todo.extend(re.findall(r'\[\^([^\]]+)\]|\]\[([^\]]+)\]',defs[key]))
    return body+'|'+repr([(k,defs[k]) for k in sorted(seen)])
body='- Statement: The product MUST follow this.[^outer]';defs={'outer':'Policy [^inner]','inner':'Source [law][target]','target':'https://example.com/old'}
a=context(body,defs);defs['target']='https://example.com/new';z=context(body,defs)
out['footnote_model']={'raw_item_changed':False,'expanded_context_changed':a!=z}
# Persistent review subject, always comparing inventories; absent uses the empty inventory.
def reasons(old,new):
    return [(i,'removed' if i not in new else 'new' if i not in old else 'changed') for i in sorted(old.keys()|new.keys()) if old.get(i)!=new.get(i)]
old={'id:a':'digest','id:b':'digest'};out['removal_model']={}
for event,new in [('one_removed',{'id:b':'changed'}),('last_removed',{}),('deleted_file',{}),('excluded_file',{}),('deleted_document',{})]:
    pending=reasons(old,new);cleared=reasons(new,new)
    out['removal_model'][event]={'pending':pending,'after_confirm':cleared,'current_only_loses_all':not new}
# Show the B0 cycle as transition predicates, rather than pretending phase 3 exists.
out['B0_model']={'link_errors_inside':{'confirm_document':False,'implement_from_document':False},'link_errors_outside':{'confirm_document':True,'implement_from_document_after_confirm':True},'suspect_inside':{'confirm_code_to_clear_suspect':False},'suspect_outside':{'confirm_code_to_clear_suspect':True}}
(W/'edge-results.json').write_text(json.dumps(out,indent=2));print(json.dumps(out,indent=2))
