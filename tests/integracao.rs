use ara1339::grafico::chart_svg;
use ara1339::json::{parse_studio_input, parse_verses};
use ara1339::nucleo::{
    analyze_verses, demo_verses, label, make_brief, rhyme_key, studio, studio_json,
    syllables_line, syllables_word, Rng, DEMO_SEED,
};
use ara1339::web::PAGE;

#[test]
fn brief_deterministic_by_seed() {
    assert_eq!(make_brief(1339), make_brief(1339));
    assert_ne!(make_brief(1339), make_brief(42));
    let b = make_brief(DEMO_SEED);
    assert_eq!(b.materials.len(), 3);
    assert_eq!(b.steps.len(), 4);
    let mut m = b.materials.clone();
    m.sort();
    m.dedup();
    assert_eq!(m.len(), 3, "materials distinct");
    assert!((4..=16).contains(&b.verses_target));
    assert!((3..=14).contains(&b.days));
}

#[test]
fn prng_deterministic() {
    let mut a = Rng::new(7);
    let mut b = Rng::new(7);
    for _ in 0..20 {
        assert_eq!(a.next_u64(), b.next_u64());
    }
    assert_ne!(Rng::new(7).next_u64(), Rng::new(8).next_u64());
}

#[test]
fn syllable_heuristics() {
    assert_eq!(syllables_word("wall"), 1);
    assert_eq!(syllables_word("yellow"), 2);
    assert_eq!(syllables_word("paste"), 1); // silent e
    assert_eq!(syllables_word("poetry"), 2); // oe + y groups (approximation)
    assert_eq!(syllables_line("we paste the poem on the wall"), 7);
}

#[test]
fn rhyme_schemes_aabb_and_abab() {
    let demo = analyze_verses(&demo_verses()).unwrap();
    assert_eq!(demo.scheme, "AABB");
    let abab: Vec<String> = vec![
        "we write it in the light".into(),
        "and read it in the day".into(),
        "the posters glow at night".into(),
        "then fade along the way".into(),
    ];
    // day/way share "ay"; light/night share "ight"
    assert_eq!(analyze_verses(&abab).unwrap().scheme, "ABAB");
    assert_eq!(rhyme_key("on the wall"), rhyme_key("letters call"));
    assert_ne!(rhyme_key("in the rain"), rhyme_key("on the wall"));
}

#[test]
fn rhythm_and_meter() {
    let v = analyze_verses(&demo_verses()).unwrap();
    assert_eq!(v.lines.len(), 4);
    assert!(v.rhythm_score > 50);
    assert_eq!(v.meter, "medium");
    let even: Vec<String> = vec!["one two three".into(), "four five six".into()];
    assert_eq!(analyze_verses(&even).unwrap().rhythm_score, 100);
}

#[test]
fn plan_stages_and_checklist() {
    let s = studio(DEMO_SEED, &demo_verses()).unwrap();
    let codes: Vec<&str> = s.plan.iter().map(|st| st.code).collect();
    assert_eq!(codes, ["gather", "draft", "make", "share"]);
    assert!(s.plan.iter().all(|st| st.days >= 1 && st.checklist.len() == 3));
}

#[test]
fn errors() {
    assert!(analyze_verses(&[]).is_err());
    assert!(analyze_verses(&["   ".into()]).is_err());
    assert!(parse_verses("{}").is_err());
    assert!(parse_verses("{\"verses\":[]}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/projeto.json").unwrap();
    let (seed, verses) = parse_studio_input(&raw).unwrap();
    assert_eq!(seed, 1339);
    assert_eq!(verses.len(), 4);
    let s = studio(seed, &verses).unwrap();
    let json = studio_json(&s);
    assert!(json.contains("\"agent\":\"ara1339\""));
    assert!(json.contains("\"scheme\":\"AABB\""));
    // poem-string form
    let (seed2, v2) = parse_studio_input("{\"seed\":5,\"poem\":\"a wall\\na call\"}").unwrap();
    assert_eq!(seed2, 5);
    assert_eq!(v2.len(), 2);
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("AABB"));
    assert!(chart_svg().contains("#f5ff00"));
}

#[test]
fn labels_trilingual() {
    for kind in ["theme", "form", "constraint", "material", "step"] {
        assert_ne!(label(kind, 0, "en"), label(kind, 0, "pt"));
        assert_ne!(label(kind, 0, "en"), label(kind, 0, "es"));
    }
}

#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1339-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "document.documentElement.lang"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Same key set in the 3 dictionaries: every key appears exactly 3x as key:"
    for key in ["title", "subtitle", "brief", "theme", "form", "constraint", "materials",
                "steps", "verse_title", "scheme", "rhythm", "plan", "gather", "draft",
                "make", "share", "generate", "limits", "poster_word", "theme_0", "theme_7",
                "form_0", "form_5", "constraint_0", "constraint_7", "material_0",
                "material_9", "step_0", "step_7", "chk_paste", "chk_archive"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md",
                     "assets/demo.gif", "assets/print.png", "assets/grafico.svg",
                     "assets/logo.svg", "13390"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
