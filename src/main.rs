use ara1339::grafico::chart_svg;
use ara1339::json::parse_studio_input;
use ara1339::nucleo::{demo_verses, label, studio, studio_json, Studio, DEMO_SEED};
use ara1339::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Studio, lang: &str) {
    let (title, theme, form, constraint, materials, steps, scheme, rhythm, mean, syll, plan_w, verses_w, days_w) = match lang {
        "pt" => ("ARA 1339 — Ateliê de Poesia (demo, 2026-12-17)", "tema", "forma",
                 "restrição", "materiais", "passos", "esquema de rimas", "ritmo",
                 "média de", "sílabas/verso", "plano", "versos em", "dias"),
        "es" => ("ARA 1339 — Taller de Poesía (demo, 2026-12-17)", "tema", "forma",
                 "restricción", "materiales", "pasos", "esquema de rimas", "ritmo",
                 "media de", "sílabas/verso", "plan", "versos en", "días"),
        _ => ("ARA 1339 — Poetry Studio (demo, 2026-12-17)", "theme", "form",
              "constraint", "materials", "steps", "rhyme scheme", "rhythm",
              "mean", "syllables/verse", "plan", "verses in", "days"),
    };
    let b = &s.brief;
    println!("{}", title);
    println!("seed {} · {}: {} · {}: {}", b.seed, theme, label("theme", b.theme, lang),
             form, label("form", b.form, lang));
    println!("{}: {}", constraint, label("constraint", b.constraint, lang));
    println!("{}: {}", materials,
             b.materials.iter().map(|m| label("material", *m, lang)).collect::<Vec<_>>().join("; "));
    println!("{}:", steps);
    for (i, st) in b.steps.iter().enumerate() {
        println!("  {}. {}", i + 1, label("step", *st, lang));
    }
    println!("{} {} · {} {}/100 · {} {:.2} {} ({})",
             scheme, s.verse.scheme, rhythm, s.verse.rhythm_score,
             mean, s.verse.mean_syllables, syll, s.verse.meter);
    for l in &s.verse.lines {
        println!("  {} {:>2} {} · {}", l.rhyme_letter, l.syllables,
                 if lang == "en" { "syllables" } else { "sílabas" }, l.text);
    }
    let plan: Vec<String> = s.plan.iter().map(|st| format!("{} {}d", st.code, st.days)).collect();
    println!("{}: {} · {} {} {} {}", plan_w, plan.join(" -> "), b.verses_target, verses_w, b.days, days_w);
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:13390").expect("bind 127.0.0.1:13390");
    println!("ARA 1339 Poetry Studio at http://127.0.0.1:13390");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1339\",\"porta\":13390}");
        } else if first.starts_with("GET /api/demo") {
            let s = studio(DEMO_SEED, &demo_verses()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &studio_json(&s));
        } else if first.starts_with("POST /api/studio") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_studio_input(body).and_then(|(seed, verses)| studio(seed, &verses)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &studio_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", ara1339::json::escape(&e))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1339 1.0.0"),
        "demo" => show(&studio(DEMO_SEED, &demo_verses()).unwrap(), lang),
        "studio" | "atelie" | "taller" => {
            let path = args.get(1).expect("usage: ara1339 studio exemplo/projeto.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let (seed, verses) = parse_studio_input(&raw).expect("parse studio input");
            show(&studio(seed, &verses).expect("studio"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | studio <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
