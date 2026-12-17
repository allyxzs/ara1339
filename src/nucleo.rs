//! Core of ARA 1339 Poetry Studio: seeded project briefs, verse analysis
//! (heuristic syllables / rhyme scheme / rhythm) and a project plan.
//! Everything is deterministic and offline; no external crates.

/// xorshift64* PRNG — tiny, deterministic, seedable.
#[derive(Debug, Clone)]
pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        // Avoid the all-zero fixed point.
        Rng(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed ^ 0xA076_1D64_78BD_642F })
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
    /// Pick `k` distinct indices from `0..n`, deterministically.
    pub fn pick_distinct(&mut self, n: usize, k: usize) -> Vec<usize> {
        let mut pool: Vec<usize> = (0..n).collect();
        let mut out = Vec::new();
        for _ in 0..k.min(n) {
            let i = self.below(pool.len());
            out.push(pool.remove(i));
        }
        out
    }
}

pub const THEMES: usize = 8;
pub const FORMS: usize = 6;
pub const CONSTRAINTS: usize = 8;
pub const MATERIALS: usize = 10;
pub const STEP_POOL: usize = 8;

#[derive(Debug, Clone, PartialEq)]
pub struct Brief {
    pub seed: u64,
    pub theme: usize,
    pub form: usize,
    pub constraint: usize,
    pub materials: Vec<usize>,
    pub steps: Vec<usize>,
    pub verses_target: usize,
    pub days: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LineAnalysis {
    pub text: String,
    pub syllables: usize,
    pub words: usize,
    pub rhyme_key: String,
    pub rhyme_letter: char,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VerseAnalysis {
    pub lines: Vec<LineAnalysis>,
    pub scheme: String,
    pub total_syllables: usize,
    pub mean_syllables: f64,
    pub rhythm_score: usize, // 0..=100, regularity of line lengths
    pub meter: &'static str, // short|medium|long|none
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stage {
    pub code: &'static str, // gather|draft|make|share
    pub days: usize,
    pub checklist: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Studio {
    pub brief: Brief,
    pub verse: VerseAnalysis,
    pub plan: Vec<Stage>,
}

/// Deterministic brief for a seed: same seed, same project, forever.
pub fn make_brief(seed: u64) -> Brief {
    let mut rng = Rng::new(seed);
    let theme = rng.below(THEMES);
    let form = rng.below(FORMS);
    let constraint = rng.below(CONSTRAINTS);
    let materials = rng.pick_distinct(MATERIALS, 3);
    let steps = rng.pick_distinct(STEP_POOL, 4);
    let verses_target = 4 + rng.below(13); // 4..=16 verses
    let days = 3 + rng.below(12); // 3..=14 days
    Brief { seed, theme, form, constraint, materials, steps, verses_target, days }
}

fn is_vowel(c: char) -> bool {
    matches!(
        c.to_lowercase().next().unwrap_or(c),
        'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'á' | 'à' | 'â' | 'ã' | 'é' | 'è' | 'ê' | 'í'
            | 'ï' | 'ó' | 'ò' | 'ô' | 'õ' | 'ú' | 'ù' | 'ü' | 'ä' | 'ë' | 'ö'
    )
}

/// Approximate syllable count of one word: vowel groups, minus a silent
/// final "e" (English heuristic), at least 1 for a word with letters.
pub fn syllables_word(word: &str) -> usize {
    let letters: Vec<char> = word.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.is_empty() {
        return 0;
    }
    let mut groups = 0;
    let mut prev_vowel = false;
    for &c in &letters {
        let v = is_vowel(c);
        if v && !prev_vowel {
            groups += 1;
        }
        prev_vowel = v;
    }
    // Silent final e: "paste", "yellow"? no — only consonant+e ending.
    let n = letters.len();
    if groups > 1
        && letters[n - 1].eq_ignore_ascii_case(&'e')
        && !is_vowel(letters[n - 2])
    {
        groups -= 1;
    }
    groups.max(1)
}

pub fn syllables_line(line: &str) -> usize {
    line.split_whitespace().map(syllables_word).sum()
}

/// Rhyme key of a line: from the last vowel group of the last word to the
/// end ("wall"/"call" -> "all", "light"/"night" -> "ight", "rain"/"train"
/// -> "ain"). A heuristic ending match, not phonetics.
pub fn rhyme_key(line: &str) -> String {
    let last = match line.split_whitespace().last() {
        Some(w) => w,
        None => return String::new(),
    };
    let clean: Vec<char> = last
        .chars()
        .filter(|c| c.is_alphabetic())
        .flat_map(|c| c.to_lowercase())
        .collect();
    if clean.is_empty() {
        return String::new();
    }
    // Start of the last vowel group.
    let mut start = clean.len() - 1;
    let mut i = clean.len();
    while i > 0 {
        i -= 1;
        if is_vowel(clean[i]) {
            start = i;
            // Walk to the beginning of this vowel group.
            while start > 0 && is_vowel(clean[start - 1]) {
                start -= 1;
            }
            break;
        }
    }
    // Drop a silent final e so "paste"/"haste" share "ast".
    let mut end = clean.len();
    if end - start > 2 && clean[end - 1] == 'e' && !is_vowel(clean[end - 2]) {
        end -= 1;
    }
    clean[start..end].iter().collect()
}

pub fn analyze_verses(verses: &[String]) -> Result<VerseAnalysis, String> {
    let lines_in: Vec<&String> = verses.iter().filter(|v| !v.trim().is_empty()).collect();
    if lines_in.is_empty() {
        return Err("no verses".into());
    }
    if lines_in.len() > 200 {
        return Err("too many verses (max 200)".into());
    }
    let mut keys: Vec<String> = Vec::new();
    let mut lines = Vec::new();
    for text in &lines_in {
        let key = rhyme_key(text);
        let idx = match keys.iter().position(|k| *k == key) {
            Some(i) => i,
            None => {
                keys.push(key.clone());
                keys.len() - 1
            }
        };
        let letter = (b'A' + (idx % 26) as u8) as char;
        lines.push(LineAnalysis {
            text: (*text).clone(),
            syllables: syllables_line(text),
            words: text.split_whitespace().count(),
            rhyme_key: key,
            rhyme_letter: letter,
        });
    }
    let scheme: String = lines.iter().map(|l| l.rhyme_letter).collect();
    let total: usize = lines.iter().map(|l| l.syllables).sum();
    let mean = total as f64 / lines.len() as f64;
    let mean_dev: f64 =
        lines.iter().map(|l| (l.syllables as f64 - mean).abs()).sum::<f64>() / lines.len() as f64;
    let rhythm_score = (100.0 - mean_dev * 18.0).clamp(0.0, 100.0).round() as usize;
    let meter = if mean <= 6.0 {
        "short"
    } else if mean <= 10.0 {
        "medium"
    } else {
        "long"
    };
    Ok(VerseAnalysis {
        lines,
        scheme,
        total_syllables: total,
        mean_syllables: (mean * 100.0).round() / 100.0,
        rhythm_score,
        meter,
    })
}

/// Four-stage plan whose durations split the brief's day budget.
pub fn make_plan(brief: &Brief) -> Vec<Stage> {
    let d = brief.days;
    let gather = (d / 6).max(1);
    let draft = (d / 3).max(1);
    let make = (d / 3).max(1);
    let share = d.saturating_sub(gather + draft + make).max(1);
    vec![
        Stage { code: "gather", days: gather, checklist: vec!["chk_collect", "chk_read_aloud", "chk_pick_wall"] },
        Stage { code: "draft", days: draft, checklist: vec!["chk_first_draft", "chk_constraint", "chk_rhyme_pass"] },
        Stage { code: "make", days: make, checklist: vec!["chk_layout", "chk_print_test", "chk_tape"] },
        Stage { code: "share", days: share, checklist: vec!["chk_paste", "chk_photo", "chk_archive"] },
    ]
}

pub fn studio(seed: u64, verses: &[String]) -> Result<Studio, String> {
    let brief = make_brief(seed);
    let verse = analyze_verses(verses)?;
    let plan = make_plan(&brief);
    Ok(Studio { brief, verse, plan })
}

pub fn demo_verses() -> Vec<String> {
    vec![
        "we paste the poem on the wall".into(),
        "and let the yellow letters call".into(),
        "the city reads it in the rain".into(),
        "then sings it back on the last train".into(),
    ]
}

pub const DEMO_SEED: u64 = 1339;

/// Trilingual labels for brief codes (CLI). The web page carries the same
/// strings in its i18n dictionary.
pub fn label(kind: &str, idx: usize, lang: &str) -> &'static str {
    let table: &[&[&str; 3]] = match kind {
        "theme" => &[
            &["the city at dawn", "a cidade ao amanhecer", "la ciudad al amanecer"],
            &["rivers and bridges", "rios e pontes", "ríos y puentes"],
            &["grandmother's kitchen", "a cozinha da avó", "la cocina de la abuela"],
            &["trains that never arrive", "trens que nunca chegam", "trenes que nunca llegan"],
            &["the sea inside a room", "o mar dentro de um quarto", "el mar dentro de una habitación"],
            &["letters never sent", "cartas nunca enviadas", "cartas nunca enviadas"],
            &["night markets", "feiras noturnas", "mercados nocturnos"],
            &["a garden on the roof", "um jardim no telhado", "un jardín en el tejado"],
        ],
        "form" => &[
            &["poster poem (lambe-lambe)", "poema-cartaz (lambe-lambe)", "poema-cartel (lambe-lambe)"],
            &["sonnet, broken on purpose", "soneto, quebrado de propósito", "soneto, roto a propósito"],
            &["haiku chain", "corrente de haicais", "cadena de haikus"],
            &["spoken-word piece", "peça de spoken word", "pieza de spoken word"],
            &["visual / concrete poem", "poema visual / concreto", "poema visual / concreto"],
            &["poetry postcards", "cartões-postais poéticos", "postales poéticas"],
        ],
        "constraint" => &[
            &["no letter 'e' anywhere", "sem a letra 'e' em lugar nenhum", "sin la letra 'e' en ninguna parte"],
            &["every line ends with a color", "todo verso termina com uma cor", "cada verso termina con un color"],
            &["only questions, no answers", "só perguntas, sem respostas", "solo preguntas, sin respuestas"],
            &["each verse has exactly seven syllables", "cada verso com exatamente sete sílabas", "cada verso con exactamente siete sílabas"],
            &["write it backwards, then flip it", "escreva de trás para frente e vire", "escríbelo al revés y dale la vuelta"],
            &["one verb per verse", "um verbo por verso", "un verbo por verso"],
            &["borrow the last word of a stranger", "pegue emprestada a última palavra de um estranho", "toma prestada la última palabra de un extraño"],
            &["rhyme scheme AABB, no exceptions", "esquema de rimas AABB, sem exceções", "esquema de rimas AABB, sin excepciones"],
        ],
        "material" => &[
            &["yellow poster paper", "papel cartaz amarelo", "papel cartel amarillo"],
            &["wheat paste glue", "cola de polvilho (lambe-lambe)", "engrudo para carteles"],
            &["black marker, thick tip", "marcador preto de ponta grossa", "rotulador negro de punta gruesa"],
            &["recycled cardboard", "papelão reciclado", "cartón reciclado"],
            &["stencil letters", "letras em estêncil", "letras en plantilla"],
            &["old newspaper pages", "páginas de jornal velho", "páginas de periódico viejo"],
            &["masking tape", "fita crepe", "cinta de carrocero"],
            &["watercolor wash", "aguada de aquarela", "aguada de acuarela"],
            &["typewriter ribbon", "fita de máquina de escrever", "cinta de máquina de escribir"],
            &["chalk, white and yellow", "giz branco e amarelo", "tiza blanca y amarilla"],
        ],
        _ => &[
            &["collect five images from the street", "colete cinco imagens da rua", "recoge cinco imágenes de la calle"],
            &["read the draft out loud twice", "leia o rascunho em voz alta duas vezes", "lee el borrador en voz alta dos veces"],
            &["cut every third word, see what survives", "corte cada terceira palavra e veja o que sobra", "corta cada tercera palabra y mira qué sobrevive"],
            &["swap the first and last verse", "troque o primeiro e o último verso", "intercambia el primer y el último verso"],
            &["set the type huge, then bigger", "componha a tipografia enorme, depois maior", "compón la tipografía enorme, luego más grande"],
            &["test one poster before the full run", "teste um cartaz antes da tiragem toda", "prueba un cartel antes de la tirada completa"],
            &["photograph the wall at three hours", "fotografe o muro em três horários", "fotografía el muro a tres horas"],
            &["invite a stranger to add a verse", "convide um estranho a acrescentar um verso", "invita a un extraño a añadir un verso"],
        ],
    };
    let row = table.get(idx % table.len()).unwrap();
    match lang {
        "pt" => row[1],
        "es" => row[2],
        _ => row[0],
    }
}

pub fn studio_json(s: &Studio) -> String {
    let esc = crate::json::escape;
    let mats: Vec<String> = s.brief.materials.iter().map(|m| m.to_string()).collect();
    let steps: Vec<String> = s.brief.steps.iter().map(|m| m.to_string()).collect();
    let lines: Vec<String> = s
        .verse
        .lines
        .iter()
        .map(|l| {
            format!(
                "{{\"text\":\"{}\",\"syllables\":{},\"words\":{},\"rhyme_key\":\"{}\",\"rhyme\":\"{}\"}}",
                esc(&l.text), l.syllables, l.words, esc(&l.rhyme_key), l.rhyme_letter
            )
        })
        .collect();
    let stages: Vec<String> = s
        .plan
        .iter()
        .map(|st| {
            let chk: Vec<String> = st.checklist.iter().map(|c| format!("\"{}\"", c)).collect();
            format!("{{\"code\":\"{}\",\"days\":{},\"checklist\":[{}]}}", st.code, st.days, chk.join(","))
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1339\",\"date\":\"2026-12-17\",\"seed\":{},\"brief\":{{\"theme\":{},\"form\":{},\"constraint\":{},\"materials\":[{}],\"steps\":[{}],\"verses_target\":{},\"days\":{}}},\"verse\":{{\"scheme\":\"{}\",\"total_syllables\":{},\"mean_syllables\":{},\"rhythm_score\":{},\"meter\":\"{}\",\"lines\":[{}]}},\"plan\":[{}]}}",
        s.brief.seed, s.brief.theme, s.brief.form, s.brief.constraint,
        mats.join(","), steps.join(","), s.brief.verses_target, s.brief.days,
        s.verse.scheme, s.verse.total_syllables, s.verse.mean_syllables,
        s.verse.rhythm_score, s.verse.meter, lines.join(","), stages.join(",")
    )
}
