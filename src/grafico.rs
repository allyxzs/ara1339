use crate::nucleo::{analyze_verses, demo_verses};

/// Syllables per demo verse as neon-yellow poster bars, deterministic.
pub fn chart_svg() -> String {
    let v = analyze_verses(&demo_verses()).expect("demo verses are valid");
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" role=\"img\" aria-label=\"Syllables per verse\">\n");
    out.push_str("<rect width=\"880\" height=\"460\" fill=\"#0a0a05\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#f5ff00\">ARA 1339 — Syllables per verse (demo)</text>\n");
    out.push_str(&format!(
        "<text x=\"40\" y=\"76\" font-family=\"monospace\" font-size=\"16\" fill=\"#fef9c3\">rhyme scheme {} · rhythm {}/100 · mean {:.2} syllables</text>\n",
        v.scheme, v.rhythm_score, v.mean_syllables
    ));
    for (i, l) in v.lines.iter().enumerate() {
        let y = 110 + i * 78;
        let w = l.syllables as f64 * 44.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#fef9c3\">{} · {}</text>",
            y + 20, l.rhyme_letter, crate::json::escape(&l.text)
        ));
        out.push_str(&format!(
            "<rect x=\"40\" y=\"{}\" width=\"{:.1}\" height=\"30\" rx=\"6\" fill=\"#f5ff00\"/>",
            y + 30, w
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{} syllables</text>\n",
            52.0 + w, y + 52, l.syllables
        ));
    }
    out.push_str("</svg>\n");
    out
}
