macro_rules! outln { ($($arg:tt)*) => {{ crate::renderer::output(&format!($($arg)*)); }}; }

use std::{
    collections::VecDeque,
    env,
    fs::{self, OpenOptions},
    io::{self, BufRead, Read, Write},
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
    thread,
    time::Duration,
};

static HISTORY: OnceLock<Mutex<VecDeque<String>>> = OnceLock::new();
static DIR_STACK: OnceLock<Mutex<Vec<PathBuf>>> = OnceLock::new();
static ALIASES: OnceLock<Mutex<std::collections::BTreeMap<String, String>>> = OnceLock::new();

fn history() -> &'static Mutex<VecDeque<String>> { HISTORY.get_or_init(|| Mutex::new(load_history())) }
fn dirs() -> &'static Mutex<Vec<PathBuf>> { DIR_STACK.get_or_init(|| Mutex::new(Vec::new())) }
fn aliases() -> &'static Mutex<std::collections::BTreeMap<String, String>> { ALIASES.get_or_init(|| Mutex::new(std::collections::BTreeMap::new())) }

fn history_path() -> Option<PathBuf> { env::var_os("HOME").map(PathBuf::from).map(|p| p.join(".vysh_history")) }
fn load_history() -> VecDeque<String> {
    let mut result = VecDeque::new();
    if let Some(path) = history_path() {
        if let Ok(file) = fs::File::open(path) {
            for line in io::BufReader::new(file).lines().map_while(Result::ok).take(500) { result.push_back(line); }
        }
    }
    result
}

pub fn record_history(line: &str) {
    let line = line.trim();
    if line.is_empty() { return; }
    if let Ok(mut entries) = history().lock() {
        if entries.back().is_some_and(|last| last == line) { return; }
        entries.push_back(line.to_owned());
        while entries.len() > 500 { entries.pop_front(); }
    }
    if let Some(path) = history_path() {
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(file, "{line}");
        }
    }
}

pub fn expand_alias(words: &mut Vec<String>) {
    if words.is_empty() { return; }
    let Ok(table) = aliases().lock() else { return; };
    if let Some(value) = table.get(&words[0]) {
        if let Ok(mut replacement) = crate::parser::tokenize(value) {
            replacement.extend(words.iter().skip(1).cloned());
            *words = replacement;
        }
    }
}

pub fn is_builtin(name: &str) -> bool {
    matches!(name,
        "ls"|"dir"|"cat"|"tac"|"head"|"tail"|"wc"|"mkdir"|"touch"|"cp"|"mv"|"rm"|"rmdir"|
        "tree"|"find"|"ln"|"du"|"ps"|"free"|"uptime"|"file"|"stat"|"basename"|"dirname"|"realpath"|"readlink"|"which"|"whereis"|
        "whoami"|"hostname"|"uname"|"id"|"pwd"|"printenv"|"printf"|"history"|
        "alias"|"unalias"|"pushd"|"popd"|"dirs"|"grep"|"sort"|"uniq"|"cut"|"export"|
        "seq"|"sleep"|"true"|"false"|"test"|"["|"mktemp"|"help"|"command"
    )
}

pub fn run(words: &[String]) -> bool {
    if words.is_empty() { return true; }
    let args = &words[1..];
    match words[0].as_str() {
        "ls"|"dir" => cmd_ls(args),
        "cat" => cmd_cat(args, false),
        "tac" => cmd_cat(args, true),
        "head" => cmd_head_tail(args, true),
        "tail" => cmd_head_tail(args, false),
        "wc" => cmd_wc(args),
        "mkdir" => cmd_mkdir(args),
        "touch" => cmd_touch(args),
        "cp" => cmd_copy_move(args, false),
        "mv" => cmd_copy_move(args, true),
        "rm" => cmd_rm(args),
        "rmdir" => cmd_rmdir(args),
        "tree" => cmd_tree(args),
        "find" => cmd_find(args),
        "ln" => cmd_ln(args),
        "du" => cmd_du(args),
        "ps" => cmd_ps(),
        "free" => cmd_free(),
        "uptime" => cmd_uptime(),
        "file" => cmd_file(args),
        "stat" => cmd_stat(args),
        "basename" => cmd_basename_dirname(args, true),
        "dirname" => cmd_basename_dirname(args, false),
        "realpath" => cmd_realpath(args),
        "readlink" => cmd_readlink(args),
        "which"|"whereis" => cmd_which(args),
        "whoami" => outln!("{}", env::var("USER").or_else(|_| env::var("USERNAME")).unwrap_or_else(|_| "unknown".into())),
        "hostname" => cmd_hostname(),
        "uname" => cmd_uname(args),
        "id" => cmd_id(),
        "printenv" => cmd_printenv(args),
        "export" => cmd_export(args),
        "printf" => cmd_printf(args),
        "history" => cmd_history(args),
        "alias" => cmd_alias(args),
        "unalias" => cmd_unalias(args),
        "pushd" => cmd_pushd(args),
        "popd" => cmd_popd(),
        "dirs" => cmd_dirs(),
        "grep" => cmd_grep(args),
        "sort" => cmd_sort(args),
        "uniq" => cmd_uniq(args),
        "cut" => cmd_cut(args),
        "seq" => cmd_seq(args),
        "sleep" => cmd_sleep(args),
        "true" => env::set_var("VYSH_STATUS", "0"),
        "false" => env::set_var("VYSH_STATUS", "1"),
        "test"|"[" => cmd_test(&words[1..], words[0] == "["),
        "mktemp" => cmd_mktemp(args),
        "command" => cmd_command(args),
        _ => return false,
    }
    true
}

fn err(message: impl std::fmt::Display) { crate::renderer::error(&message.to_string()); }
fn usage(message: &str) { err(format!("usage: {message}")); }
fn input_lines(path: Option<&String>) -> io::Result<Vec<String>> {
    let mut text = String::new();
    match path {
        None => { io::stdin().read_to_string(&mut text)?; }
        Some(s) if s == "-" => { io::stdin().read_to_string(&mut text)?; }
        Some(path) => { text = fs::read_to_string(path)?; }
    }
    Ok(text.lines().map(str::to_owned).collect())
}

fn cmd_ls(args: &[String]) {
    let mut all = false; let mut long = false; let mut paths = Vec::new();
    for arg in args { match arg.as_str() { "-a"|"--all" => all=true, "-l"|"--long" => long=true, "-la"|"-al" => {all=true;long=true;}, _ if arg.starts_with('-') => err(format!("ls: unsupported option {arg}")), _ => paths.push(arg.clone()) } }
    if paths.is_empty() { paths.push(".".into()); }
    for (index, path) in paths.iter().enumerate() {
        if paths.len()>1 { if index>0 { println!(); } println!("{path}:"); }
        match fs::metadata(path) {
            Ok(meta) if meta.is_file() => print_entry(Path::new(path), &meta, long),
            Ok(meta) if meta.is_dir() => match fs::read_dir(path) {
                Ok(entries) => {
                    let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
                    entries.sort_by_key(|e| e.file_name());
                    for entry in entries {
                        let name=entry.file_name().to_string_lossy().into_owned();
                        if !all && name.starts_with('.') { continue; }
                        match entry.metadata() { Ok(meta)=>print_entry(&entry.path(),&meta,long), Err(e)=>err(format!("ls: {name}: {e}")) }
                    }
                }
                Err(e)=>err(format!("ls: {path}: {e}")),
            },
            Ok(_) => println!("{path}"),
            Err(e)=>err(format!("ls: {path}: {e}")),
        }
    }
}
fn print_entry(path:&Path, meta:&fs::Metadata, long:bool) {
    let name=path.file_name().unwrap_or(path.as_os_str()).to_string_lossy();
    if long { println!("{:>10}  {:>12}  {}", if meta.is_dir(){"directory"}else{"file"},meta.len(),name); }
    else if meta.is_dir(){println!("{name}/");} else {println!("{name}");}
}
fn cmd_cat(args:&[String], reverse:bool) {
    let paths:Vec<_>=args.iter().filter(|s|!s.starts_with('-')).collect();
    if paths.is_empty() { let mut text=String::new(); if let Err(e)=io::stdin().read_to_string(&mut text){err(e);return;} if reverse { for line in text.lines().rev(){println!("{line}");} } else {print!("{text}");} return; }
    for path in paths { match fs::read_to_string(path) { Ok(text)=>if reverse {for line in text.lines().rev(){println!("{line}");}}else{print!("{text}");}, Err(e)=>err(format!("{}: {path}: {e}",if reverse{"tac"}else{"cat"})) } }
}
fn cmd_head_tail(args:&[String], head:bool) {
    let mut count=10usize; let mut file=None; let mut i=0;
    while i<args.len(){if args[i]=="-n" {i+=1;if let Some(n)=args.get(i){count=n.parse().unwrap_or(10);}else{usage("head|tail [-n COUNT] [FILE]");return;}}else if let Some(n)=args[i].strip_prefix("-"){if let Ok(v)=n.parse(){count=v;}else{file=Some(args[i].clone());}}else{file=Some(args[i].clone());}i+=1;}
    match input_lines(file.as_ref()) {Ok(lines)=>{let selected:Vec<_>=if head{lines.into_iter().take(count).collect()}else{let start=lines.len().saturating_sub(count);lines.into_iter().skip(start).collect()};for line in selected{println!("{line}");}},Err(e)=>err(e)}
}
fn cmd_wc(args: &[String]) {
    let files: Vec<&str> = args.iter().filter(|a| !a.starts_with('-')).map(String::as_str).collect();
    if files.is_empty() {
        let mut content = String::new();
        if io::stdin().read_to_string(&mut content).is_ok() { print_wc("-", &content); }
        return;
    }
    let mut totals = (0usize, 0usize, 0usize);
    for path in &files {
        match fs::read_to_string(path) {
            Ok(content) => {
                let counts = print_wc(path, &content);
                totals.0 += counts.0; totals.1 += counts.1; totals.2 += counts.2;
            }
            Err(error) => err(format!("wc: {path}: {error}")),
        }
    }
    if files.len() > 1 { println!("{:>8} {:>8} {:>8} total", totals.0, totals.1, totals.2); }
}
fn print_wc(path: &str, content: &str) -> (usize, usize, usize) {
    let counts = (content.lines().count(), content.split_whitespace().count(), content.len());
    println!("{:>8} {:>8} {:>8} {path}", counts.0, counts.1, counts.2);
    counts
}
fn cmd_mkdir(args:&[String]) {
    let mut parents=false;let mut paths=Vec::new();for a in args{if a=="-p"||a=="--parents"{parents=true;}else{paths.push(a);}}
    if paths.is_empty(){usage("mkdir [-p] DIRECTORY...");return;}
    for p in paths {let result=if parents{fs::create_dir_all(p)}else{fs::create_dir(p)};if let Err(e)=result{err(format!("mkdir: {p}: {e}"));}}
}
fn cmd_touch(args:&[String]) {if args.is_empty(){usage("touch FILE...");return;}for p in args{if let Err(e)=OpenOptions::new().create(true).append(true).open(p){err(format!("touch: {p}: {e}"));}}}
fn cmd_copy_move(args:&[String], moving:bool) {
    if args.len()!=2{usage(if moving{"mv SOURCE DEST"}else{"cp SOURCE DEST"});return;}
    let (src,dst)=(&args[0],&args[1]);
    let result=if moving{fs::rename(src,dst)}else{fs::copy(src,dst).map(|_|())};
    if let Err(e)=result{err(format!("{}: {src} -> {dst}: {e}",if moving{"mv"}else{"cp"}));}
}
fn cmd_rm(args:&[String]) {
    let paths:Vec<_>=args.iter().filter(|a|!a.starts_with('-')).collect();
    if paths.is_empty(){usage("rm FILE... (directories are not removed; use rmdir)");return;}
    for p in paths{if let Err(e)=fs::remove_file(p){err(format!("rm: {p}: {e}"));}}
}
fn cmd_rmdir(args:&[String]) {if args.is_empty(){usage("rmdir DIRECTORY...");return;}for p in args{if let Err(e)=fs::remove_dir(p){err(format!("rmdir: {p}: {e}"));}}}
fn cmd_tree(args:&[String]) {
    let root=args.first().map(String::as_str).unwrap_or(".");
    fn walk(path:&Path,prefix:&str,depth:usize){if depth>8{return;}let Ok(entries)=fs::read_dir(path)else{return;};let mut items:Vec<_>=entries.filter_map(Result::ok).collect();items.sort_by_key(|e|e.file_name());for(i,e)in items.iter().enumerate(){let last=i+1==items.len();println!("{prefix}{}{}",if last{"└── "}else{"├── "},e.file_name().to_string_lossy());if e.file_type().is_ok_and(|t|t.is_dir()){walk(&e.path(),&format!("{prefix}{}",&if last{"    "}else{"│   "}),depth+1);}}}
    println!("{root}");walk(Path::new(root),"",0);
}
fn cmd_stat(args:&[String]) {if args.is_empty(){usage("stat FILE...");return;}for p in args{match fs::symlink_metadata(p){Ok(m)=>println!("  File: {p}\n  Type: {}\n  Size: {} bytes\n  Directory: {}\n  Readonly: {}\n",if m.is_dir(){"directory"}else if m.is_file(){"regular file"}else{"other"},m.len(),m.is_dir(),m.permissions().readonly()),Err(e)=>err(format!("stat: {p}: {e}"))}}}
fn cmd_basename_dirname(args:&[String],base:bool){if args.is_empty(){usage(if base{"basename PATH [SUFFIX]"}else{"dirname PATH"});return;}let path=Path::new(&args[0]);if base{let mut name=path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned();if let Some(suffix)=args.get(1){if !suffix.is_empty()&&name.ends_with(suffix){name.truncate(name.len()-suffix.len());}}println!("{name}");}else{println!("{}",path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new(".")).display());}}
fn cmd_realpath(args:&[String]){if args.is_empty(){usage("realpath PATH...");return;}for p in args{match fs::canonicalize(p){Ok(path)=>println!("{}",path.display()),Err(e)=>err(format!("realpath: {p}: {e}"))}}}
fn cmd_readlink(args:&[String]){if args.len()!=1{usage("readlink PATH");return;}match fs::read_link(&args[0]){Ok(p)=>println!("{}",p.display()),Err(e)=>err(format!("readlink: {}: {e}",args[0]))}}
fn cmd_which(args:&[String]){if args.is_empty(){usage("which COMMAND...");return;}for name in args{if let Some(path)=find_executable(name){println!("{}",path.display());}else{err(format!("{name}: not found"));}}}
fn find_executable(name:&str)->Option<PathBuf>{let p=Path::new(name);if p.components().count()>1{return p.is_file().then(||p.to_path_buf());}for dir in env::split_paths(&env::var_os("PATH")?){let candidate=dir.join(name);if candidate.is_file(){return Some(candidate);}}None}
fn cmd_hostname(){if let Ok(v)=env::var("HOSTNAME"){println!("{v}");}else if let Ok(s)=fs::read_to_string("/etc/hostname"){print!("{s}");}else{println!("unknown");}}
fn cmd_uname(args:&[String]){let all=args.iter().any(|a|a=="-a"||a=="--all");let sys=env::consts::OS;let arch=env::consts::ARCH;let host=env::var("HOSTNAME").unwrap_or_else(|_|"unknown".into());if all{println!("{sys} {host} {} {arch}",env::consts::FAMILY);}else if args.iter().any(|a|a=="-m"){println!("{arch}");}else if args.iter().any(|a|a=="-n"){println!("{host}");}else if args.iter().any(|a|a=="-o"){println!("{sys}");}else{println!("{sys}");}}
fn cmd_id(){let user=env::var("USER").unwrap_or_else(|_|"unknown".into());#[cfg(unix)]{println!("uid={}({user}) gid={}({user})",unsafe{libc_uid()},unsafe{libc_gid()});}#[cfg(not(unix))]{println!("user={user}");}}
#[cfg(unix)] unsafe fn libc_uid()->u32{extern "C"{fn getuid()->u32;}getuid()}
#[cfg(unix)] unsafe fn libc_gid()->u32{extern "C"{fn getgid()->u32;}getgid()}
fn cmd_export(args:&[String]){if args.is_empty(){cmd_printenv(args);return;}for item in args{if let Some((key,value))=item.split_once('='){if valid_env_name(key){env::set_var(key,value);}else{err(format!("export: invalid name {key}"));}}else if env::var_os(item).is_none(){err(format!("export: {item}: not set"));}}}
fn valid_env_name(name:&str)->bool{let mut c=name.chars();matches!(c.next(),Some(x)if x=='_'||x.is_ascii_alphabetic())&&c.all(|x|x=='_'||x.is_ascii_alphanumeric())}
fn cmd_printenv(args:&[String]){if args.is_empty(){let mut vars:Vec<_>=env::vars().collect();vars.sort();for(k,v)in vars{println!("{k}={v}");}}else{for key in args{if let Ok(v)=env::var(key){println!("{v}");}}}}
fn cmd_printf(args:&[String]){if args.is_empty(){return;}let mut format=args[0].as_str();let mut rest=args[1..].iter();while let Some(pos)=format.find('%'){print!("{}", &format[..pos]);let after=&format[pos+1..];if after.is_empty(){break;}let spec=after.chars().next().unwrap();match spec{'s'=>print!("{}",rest.next().map(String::as_str).unwrap_or("")),'d'|'i'=>print!("{}",rest.next().and_then(|v|v.parse::<i64>().ok()).unwrap_or(0)),'%' =>print!("%"),'n'=>println!(),_=>{print!("%{spec}");}}format=&after[spec.len_utf8()..];}print!("{format}");let _=io::stdout().flush();}
fn cmd_history(args:&[String]){let Ok(entries)=history().lock()else{return;};let count=args.first().and_then(|v|v.parse::<usize>().ok()).unwrap_or(entries.len());let start=entries.len().saturating_sub(count);for(i,line)in entries.iter().skip(start).enumerate(){println!("{:>5}  {line}",start+i+1);}}
fn cmd_alias(args:&[String]){let Ok(mut table)=aliases().lock()else{return;};if args.is_empty(){for(k,v)in table.iter(){println!("alias {k}='{v}'");}return;}for arg in args{if let Some((name,value))=arg.split_once('='){if !name.is_empty(){table.insert(name.to_owned(),value.to_owned());}}else if let Some(v)=table.get(arg){println!("alias {arg}='{v}'");}else{err(format!("alias: {arg}: not found"));}}}
fn cmd_unalias(args:&[String]){if args.is_empty(){usage("unalias NAME...");return;}if let Ok(mut table)=aliases().lock(){for name in args{if table.remove(name).is_none(){err(format!("unalias: {name}: not found"));}}}}
fn cmd_pushd(args:&[String]){let dest=args.first().map(String::as_str).unwrap_or_else(||"-");let current=match env::current_dir(){Ok(p)=>p,Err(e)=>{err(e);return;}};let target=if dest=="-"{dirs().lock().ok().and_then(|mut s|s.pop())}else{Some(PathBuf::from(dest))};let Some(target)=target else{err("pushd: directory stack empty");return;};if let Err(e)=env::set_current_dir(&target){err(format!("pushd: {}: {e}",target.display()));return;}if let Ok(mut s)=dirs().lock(){s.push(current);}println!("{}",env::current_dir().unwrap_or_default().display());}
fn cmd_popd(){let Some(target)=dirs().lock().ok().and_then(|mut s|s.pop())else{err("popd: directory stack empty");return;};if let Err(e)=env::set_current_dir(&target){err(format!("popd: {}: {e}",target.display()));}}
fn cmd_dirs(){println!("{}",env::current_dir().unwrap_or_default().display());if let Ok(s)=dirs().lock(){for p in s.iter().rev(){println!("{}",p.display());}}}
fn cmd_grep(args:&[String]){if args.is_empty(){usage("grep [-i] [-n] PATTERN [FILE...]");return;}let mut insensitive=false;let mut numbers=false;let mut rest=Vec::new();for a in args{match a.as_str(){"-i"=>insensitive=true,"-n"=>numbers=true,_=>rest.push(a)}}if rest.is_empty(){usage("grep [-i] [-n] PATTERN [FILE...]");return;}let pattern=rest[0];let files=&rest[1..];let data=if files.is_empty(){let mut s=String::new();if io::stdin().read_to_string(&mut s).is_err(){return;}vec![("-".to_owned(),s)]}else{let mut v=Vec::new();for p in files{match fs::read_to_string(p){Ok(s)=>v.push(((*p).clone(),s)),Err(e)=>err(format!("grep: {p}: {e}"))}}v};for(file,text)in data{for(i,line)in text.lines().enumerate(){let hay=if insensitive{line.to_lowercase()}else{line.to_owned()};let needle=if insensitive{pattern.to_lowercase()}else{pattern.to_string()};if hay.contains(&needle){if files.len()>1{print!("{file}:");}if numbers{print!("{}:",i+1);}println!("{line}");}}}}
fn cmd_sort(args:&[String]){let path=args.first();match input_lines(path){Ok(mut lines)=>{lines.sort();for l in lines{println!("{l}");}},Err(e)=>err(e)}}
fn cmd_uniq(args:&[String]){let path=args.first();match input_lines(path){Ok(lines)=>{let mut last:Option<String>=None;for line in lines{if last.as_ref()!=Some(&line){println!("{line}");}last=Some(line);}},Err(e)=>err(e)}}
fn cmd_cut(args:&[String]){if args.len()<2||args[0]!="-d"{usage("cut -d DELIMITER -f FIELD [FILE]");return;}let delimiter=args[1].chars().next().unwrap_or(':');let Some(pos)=args.iter().position(|a|a=="-f")else{usage("cut -d DELIMITER -f FIELD [FILE]");return;};let field=args.get(pos+1).and_then(|s|s.parse::<usize>().ok()).unwrap_or(1).saturating_sub(1);let path=args.get(pos+2);match input_lines(path){Ok(lines)=>for l in lines{println!("{}",l.split(delimiter).nth(field).unwrap_or(""));},Err(e)=>err(e)}}
fn cmd_seq(args:&[String]){if args.is_empty()||args.len()>3{usage("seq [FIRST [INCREMENT]] LAST");return;}let parsed:Vec<f64>=args.iter().filter_map(|s|s.parse().ok()).collect();if parsed.len()!=args.len(){err("seq: invalid number");return;}let(start,step,end)=match parsed.as_slice(){[end]=>(1.0,1.0,*end),[start,end]=>(*start,1.0,*end),[start,step,end]=>(*start,*step,*end),_=>return};if step==0.0{err("seq: increment cannot be zero");return;}let mut value=start;let mut count=0;while if step>0.0{value<=end}else{value>=end}{println!("{}",value);value+=step;count+=1;if count>=100_000{err("seq: output limit reached");break;}}}
fn cmd_sleep(args:&[String]){if args.len()!=1{usage("sleep SECONDS");return;}match args[0].parse::<f64>(){Ok(n)if n>=0.0&&n.is_finite()&&n<=86400.0=>thread::sleep(Duration::from_secs_f64(n)),_=>err("sleep: expected seconds between 0 and 86400")}}
fn cmd_test(args:&[String],bracket:bool){let args=if bracket&&args.last().is_some_and(|s|s=="]"){&args[..args.len()-1]}else{args};let result=match args{[v]=>!v.is_empty(),[op,v]if op=="-e"||op=="-f"||op=="-d"=>{let p=Path::new(v);if op=="-e"{p.exists()}else if op=="-f"{p.is_file()}else{p.is_dir()}},[a,op,b]if op=="="=>a==b,[a,op,b]if op=="!="=>{a!=b},[a,op,b]if op=="-eq"=>a.parse::<i64>().ok()==b.parse::<i64>().ok(),_=>false};env::set_var("VYSH_STATUS", if result { "0" } else { "1" });}
fn cmd_mktemp(args:&[String]){let template=args.first().map(String::as_str).unwrap_or("vysh.XXXXXX");let path=Path::new(template);let parent=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));let name=path.file_name().unwrap_or_default().to_string_lossy();for n in 0..1000{let candidate=parent.join(name.replace("XXXXXX",&format!("{:06}",std::process::id().wrapping_add(n))));match OpenOptions::new().write(true).create_new(true).open(&candidate){Ok(_)=>{println!("{}",candidate.display());return;},Err(e)if e.kind()==io::ErrorKind::AlreadyExists=>continue,Err(e)=>{err(e);return;}}}err("mktemp: could not allocate unique file")}
fn cmd_command(args:&[String]){if args.len()==2&&args[0]=="-v"{if is_builtin(&args[1]){println!("{} is a VYSH built-in",args[1]);}else if find_executable(&args[1]).is_some(){println!("{} is external",args[1]);}else{err(format!("{}: not found",args[1]));}}else if let Some(name)=args.first(){err(format!("command: use '{name}' directly; command -v is supported"));}else{usage("command -v NAME");}}


fn cmd_find(args: &[String]) {
    let root = args.first().map(String::as_str).unwrap_or(".");
    let mut name: Option<&str> = None;
    let mut kind: Option<char> = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-name" => { i += 1; name = args.get(i).map(String::as_str); }
            "-type" => { i += 1; kind = args.get(i).and_then(|v| v.chars().next()); }
            option => { err(format!("find: unsupported option {option}")); return; }
        }
        i += 1;
    }
    fn matches_name(value: &str, pattern: &str) -> bool {
        if pattern == "*" { return true; }
        if let Some(suffix) = pattern.strip_prefix('*') { return value.ends_with(suffix); }
        if let Some(prefix) = pattern.strip_suffix('*') { return value.starts_with(prefix); }
        value == pattern
    }
    fn visit(path: &Path, name: Option<&str>, kind: Option<char>, depth: usize) {
        if depth > 32 { return; }
        if let Ok(meta) = fs::symlink_metadata(path) {
            let type_ok = kind.is_none_or(|k| (k == 'f' && meta.is_file()) || (k == 'd' && meta.is_dir()));
            let name_ok = name.is_none_or(|pattern| matches_name(&path.file_name().unwrap_or_default().to_string_lossy(), pattern));
            if type_ok && name_ok { println!("{}", path.display()); }
            if meta.is_dir() {
                if let Ok(entries) = fs::read_dir(path) {
                    for entry in entries.flatten() { visit(&entry.path(), name, kind, depth + 1); }
                }
            }
        }
    }
    visit(Path::new(root), name, kind, 0);
}
fn cmd_ln(args: &[String]) {
    let (symbolic, rest) = if args.first().is_some_and(|v| v == "-s") { (true, &args[1..]) } else { (false, args) };
    if rest.len() != 2 { usage("ln [-s] TARGET LINK_NAME"); return; }
    #[cfg(unix)]
    let result = if symbolic { std::os::unix::fs::symlink(&rest[0], &rest[1]) } else { fs::hard_link(&rest[0], &rest[1]) };
    #[cfg(windows)]
    let result = if symbolic { std::os::windows::fs::symlink_file(&rest[0], &rest[1]) } else { fs::hard_link(&rest[0], &rest[1]) };
    if let Err(error) = result { err(format!("ln: {error}")); }
}
fn directory_size(path: &Path, depth: usize) -> u64 {
    if depth > 32 { return 0; }
    let Ok(meta) = fs::symlink_metadata(path) else { return 0; };
    if meta.is_file() { return meta.len(); }
    if !meta.is_dir() { return 0; }
    fs::read_dir(path).map(|entries| entries.flatten().map(|entry| directory_size(&entry.path(), depth + 1)).sum()).unwrap_or(0)
}
fn cmd_du(args: &[String]) {
    let paths: Vec<String> = args.iter().filter(|a| !a.starts_with('-')).cloned().collect();
    let paths = if paths.is_empty() { vec![".".to_owned()] } else { paths };
    for path in &paths { println!("{:>12}  {}", directory_size(Path::new(path), 0), path); }
}
fn cmd_ps() {
    #[cfg(target_os = "linux")]
    {
        println!("{:>7}  {:<24}  {}", "PID", "COMMAND", "STATE");
        if let Ok(entries) = fs::read_dir("/proc") {
            let mut processes = Vec::new();
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !name.chars().all(|c| c.is_ascii_digit()) { continue; }
                let comm = fs::read_to_string(entry.path().join("comm")).unwrap_or_else(|_| "?".into());
                let stat = fs::read_to_string(entry.path().join("stat")).unwrap_or_default();
                let state = stat.split_whitespace().nth(2).unwrap_or("?").to_owned();
                processes.push((name.parse::<u32>().unwrap_or(0), comm.trim().to_owned(), state));
            }
            processes.sort_by_key(|p| p.0);
            for (pid, comm, state) in processes { println!("{pid:>7}  {comm:<24}  {state}"); }
        }
    }
    #[cfg(not(target_os = "linux"))]
    println!("ps: native process listing is currently supported on Linux; try the system ps command.");
}
fn cmd_free() {
    #[cfg(target_os = "linux")]
    {
        if let Ok(info) = fs::read_to_string("/proc/meminfo") {
            let mut total = 0u64; let mut available = 0u64;
            for line in info.lines() {
                let mut parts = line.split_whitespace();
                match parts.next() {
                    Some("MemTotal:") => total = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0),
                    Some("MemAvailable:") => available = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0),
                    _ => {}
                }
            }
            println!("{:<12} {:>12} {:>12} {:>12}", "Memory", "Total", "Used", "Available");
            println!("{:<12} {:>9} MiB {:>9} MiB {:>9} MiB", "RAM", total / 1024, total.saturating_sub(available) / 1024, available / 1024);
            return;
        }
    }
    println!("free: memory statistics are not available on this platform.");
}
fn cmd_uptime() {
    #[cfg(target_os = "linux")]
    if let Ok(data) = fs::read_to_string("/proc/uptime") {
        if let Some(seconds) = data.split_whitespace().next().and_then(|v| v.parse::<f64>().ok()) {
            let total = seconds as u64;
            println!("up {} days, {:02}:{:02}", total / 86400, (total / 3600) % 24, (total / 60) % 60);
            return;
        }
    }
    println!("uptime: system uptime is not available on this platform.");
}
fn cmd_file(args: &[String]) {
    if args.is_empty() { usage("file PATH..."); return; }
    for path in args {
        match fs::read(path) {
            Ok(bytes) => {
                let kind = if bytes.is_empty() { "empty" }
                    else if bytes.starts_with(b"\\x7fELF") { "ELF executable" }
                    else if bytes.starts_with(b"\\x89PNG\\r\\n\\x1a\\n") { "PNG image" }
                    else if bytes.starts_with(b"\\xff\\xd8\\xff") { "JPEG image" }
                    else if bytes.starts_with(b"%PDF-") { "PDF document" }
                    else if std::str::from_utf8(&bytes).is_ok() { "UTF-8 text" }
                    else { "data" };
                println!("{path}: {kind}");
            }
            Err(error) => err(format!("file: {path}: {error}")),
        }
    }
}

#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn identifies_common_builtins(){for name in ["ls","cat","mkdir","grep","history","pushd","printf","seq"]{assert!(is_builtin(name),"{name}");}}
 #[test] fn basename_suffix(){assert_eq!(Path::new("/tmp/file.txt").file_name().unwrap(),"file.txt");}
 #[test] fn history_deduplicates_adjacent_lines(){record_history("vysh-history-test");record_history("vysh-history-test");let h=history().lock().unwrap();assert!(h.iter().filter(|v|*v=="vysh-history-test").count()<=1);}
}
