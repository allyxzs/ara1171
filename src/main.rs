
use ara1171::nucleo::{assess, cat_label, grade_label, msg, Place};
use ara1171::web;
use std::process::exit;
fn lang(args: &[String]) -> String {
    args.windows(2).find(|w| w[0] == "--lang").map(|w| w[1].clone()).unwrap_or_else(|| "en".into())
}
fn report(p: &Place, lang: &str) {
    let r = assess(p);
    println!("{} — {}/100 · {}", p.name, r.score, grade_label(r.grade, lang));
    for (c, v) in &r.categories { println!("  {}: {}%", cat_label(c, lang), v); }
    for c in &r.strengths { println!("  ✓ {}", msg(c, lang)); }
    for c in &r.barriers { println!("  ⚠ {}", msg(c, lang)); }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let l = lang(&args);
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => println!("ara1171 1.0.0"),
        Some("demo") => { println!("ARA 1171 — Physical Accessibility Guide (demo, 2026-12-17)"); report(&Place::default(), &l); }
        Some("assess") => {
            let path = args.get(1).unwrap_or_else(|| { eprintln!("usage: ara1171 assess <file.json> [--lang en|pt|es]"); exit(2) });
            let s = std::fs::read_to_string(path).unwrap_or_else(|e| { eprintln!("{}", e); exit(1) });
            report(&web::place_from(&s), &l);
        }
        Some("grafico") => {
            let svg = ara1171::grafico::svg();
            match args.get(1) { Some(p) => std::fs::write(p, svg).expect("write svg"), None => print!("{}", svg) }
        }
        Some("serve") => web::serve(),
        _ => { eprintln!("usage: ara1171 demo|assess <file.json>|grafico [out.svg]|serve|--version [--lang en|pt|es]"); exit(2); }
    }
}
