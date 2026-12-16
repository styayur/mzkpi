use std::env;
fn main(){
 assert!(env::var_os("OPENAI_API_KEY").is_none());
 let args:Vec<_>=env::args().skip(1).collect();
 if args[0]=="--version"{println!("mzk {}",env::var("VERSION_TEST").unwrap_or("0.1.0-alpha.2".into()));return}
 if args[0]=="player"{println!("broken");return}
 if args[0]=="p"{std::process::exit(1)}
 if args.len()>1 && ["--play","--shuffle"].contains(&args[1].as_str()){
 std::fs::write("effect",args.join("|")).unwrap();println!("playing 春 — 月")
 }else{println!("1\t春 — 月\t")}
}

