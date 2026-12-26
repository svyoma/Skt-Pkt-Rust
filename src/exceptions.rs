//! Lexical exceptions: whole-word substitutions that take priority over the
//! rule pipeline. Hemacandra's listed irregular forms (8.1-8.2) plus patches
//! for words where the pipeline alone gives the wrong result.

/// (Prakrit form, sutra ids, note)
pub type Entry = (&'static str, &'static [&'static str], &'static str);

#[rustfmt::skip]
pub static EXCEPTIONS: &[(&str, &[Entry])] = &[
    // 8.1.17
    ("kṣudh", &[
        ("chuhā", &["8.1.17"], "kṣudh → chuhā (fem.)"),
    ]),
    // 8.1.19
    ("diś", &[
        ("disā", &["8.1.19"], "diś → disā (final C → sa)"),
    ]),
    ("prāvṛṣ", &[
        ("pāusā", &["8.1.19"], "prāvṛṣ → pāusā"),
    ]),
    // 8.1.21
    ("kakubh", &[
        ("kaühā", &["8.1.21"], "kakubh → kaühā"),
    ]),
    // 8.1.77
    ("āryā", &[
        ("ajjū", &["8.1.77"], "āryā (mother-in-law) → ajjū"),
        ("ajjā", &["8.1.77"], "āryā (general) → ajjā"),
    ]),
    // 8.2.125
    ("stoka", &[
        ("thokka", &["8.2.125"], "stoka → thokka"),
        ("thova", &["8.2.125"], "stoka → thova"),
        ("theva", &["8.2.125"], "stoka → theva"),
        ("thoa", &["8.2.125"], "stoka → thoa"),
    ]),
    // 8.2.126
    ("duhitṛ", &[
        ("dhūā", &["8.2.126"], "duhitṛ → dhūā"),
        ("duhiā", &["8.2.126"], "duhitṛ → duhiā"),
    ]),
    ("bhaginī", &[
        ("bahiṇī", &["8.2.126"], "bhaginī → bahiṇī"),
        ("bhaïṇī", &["8.2.126"], "bhaginī → bhaïṇī"),
    ]),
    // 8.2.127
    ("vṛkṣa", &[
        ("rukkha", &["8.2.127"], "nipātana: v→r, ṛ→u, kṣ→kkh"),
        ("vakkha", &["8.1.126", "8.2.3"], "ṛ→a, kṣ→kkh (regular)"),
        ("vaccha", &["8.1.126", "8.2.3"], "ṛ→a, kṣ→cch (regular, alt.)"),
        ("vikkha", &["8.1.128", "8.2.3"], "ṛ→i, kṣ→kkh (regular)"),
        ("viccha", &["8.1.128", "8.2.3"], "ṛ→i, kṣ→cch (regular, alt.)"),
    ]),
    ("kṣipta", &[
        ("chūḍha", &["8.2.127"], "kṣipta → chūḍha"),
    ]),
    // 8.2.128
    ("vanitā", &[
        ("vilayā", &["8.2.128"], "vanitā → vilayā"),
        ("vaniā", &["8.2.128"], "vanitā → vaniā"),
    ]),
    // 8.2.130
    ("strī", &[
        ("itthī", &["8.2.130"], "strī → itthī"),
        ("thī", &["8.2.130"], "strī → thī"),
    ]),
    // 8.2.131
    ("dhṛti", &[
        ("dihi", &["8.2.131"], "dhṛti → dihi"),
    ]),
    // 8.2.132
    ("mārjāra", &[
        ("mañjara", &["8.2.132"], "mārjāra → mañjara"),
        ("vañjara", &["8.2.132"], "mārjāra → vañjara"),
        ("majjāra", &["8.2.132"], "mārjāra → majjāra"),
    ]),
    // 8.2.133
    ("vaiḍūrya", &[
        ("verulia", &["8.2.133"], "vaiḍūrya → verulia"),
        ("veḍujja", &["8.2.133"], "vaiḍūrya → veḍujja"),
    ]),
    // 8.2.134
    ("idānīm", &[
        ("eṇhiṃ", &["8.2.134"], "idānīm → eṇhiṃ"),
        ("ettāhe", &["8.2.134"], "idānīm → ettāhe"),
    ]),
    // 8.2.135
    ("pūrva", &[
        ("purima", &["8.2.135"], "pūrva → purima"),
        ("puvva", &["8.2.135"], "pūrva → puvva"),
    ]),
    // 8.2.136
    ("trasta", &[
        ("hittha", &["8.2.136"], "trasta → hittha"),
        ("taṭṭha", &["8.2.136"], "trasta → taṭṭha"),
        ("tattha", &["8.2.136"], "trasta → tattha"),
    ]),
    // 8.2.138 (selected)
    ("malina", &[
        ("maïla", &["8.2.138"], "malina → maïla"),
    ]),
    ("ubhaya", &[
        ("avaha", &["8.2.138"], "ubhaya → avaha"),
    ]),
    ("śukti", &[
        ("sippi", &["8.2.138"], "śukti → sippi"),
    ]),
    ("padāti", &[
        ("pāikka", &["8.2.138"], "padāti → pāikka"),
    ]),
    // 8.2.139
    ("daṃṣṭrā", &[
        ("dāḍhā", &["8.2.139"], "daṃṣṭrā → dāḍhā"),
    ]),
    // 8.2.140
    ("bahis", &[
        ("bāhiṃ", &["8.2.140"], "bahis → bāhiṃ"),
        ("bāhira", &["8.2.140"], "bahis → bāhira"),
    ]),
    // 8.2.141
    ("adhas", &[
        ("heṭṭha", &["8.2.141"], "adhas → heṭṭha"),
    ]),
    // 8.2.143
    ("tiryac", &[
        ("tiricchi", &["8.2.143"], "tiryac → tiricchi"),
    ]),
    // 8.2.144
    ("gṛha", &[
        ("ghara", &["8.2.144"], "gṛha → ghara (not before pati)"),
    ]),
    // Common well-attested forms (multi-rule)
    ("kṛṣṇa", &[
        ("kaṇha", &["8.1.126", "8.1.260", "8.2.75"], "kṛṣṇa: ṛ→a, ṣ→s, kṣṇ-cluster → ṇha"),
        ("kiṇha", &["8.1.128", "8.1.260", "8.2.75"], "kṛṣṇa: ṛ→i, ṣ→s, → ṇha"),
    ]),
    ("brahman", &[
        ("bamha", &["8.2.74", "8.2.79"], "brahman: r-elision, hm → mh, final-n elision"),
        ("brahma", &["8.2.93"], "brahman: standard form"),
    ]),
    ("lakṣmī", &[
        ("lakkhi", &["8.2.3", "8.2.89"], "lakṣmī: kṣ→kh→kk, mī→hi"),
    ]),
    ("viṣṇu", &[
        ("viṇhu", &["8.1.260", "8.2.75"], "viṣṇu: ṣ→s, sṇ→ṇh"),
    ]),
    ("kṛpā", &[
        ("kipā", &["8.1.128"], "kṛpā: ṛ→i (kṛpā-class)"),
    ]),
    ("mṛtyu", &[
        ("maccu", &["8.1.130", "8.2.13"], "mṛtyu: ṛ→a, tyu→cu"),
    ]),
    ("śṛṅga", &[
        ("siṅga", &["8.1.130", "8.1.260"], "śṛṅga: ṛ→i, ś→s"),
    ]),
    ("ṛṣi", &[
        ("isi", &["8.1.140"], "ṛṣi: ṛ→ri (kevala), i-elision → isi"),
    ]),
    ("ṛtu", &[
        ("utu", &["8.1.131"], "ṛtu: ṛ→u (ṛtu-class)"),
    ]),
    // ENGINE PATCH: pipeline can only produce ṛ→a forms (8.1.126 obligatory fires
    ("mṛga", &[
        ("maga", &["8.1.126"], "mṛga: ṛ→a, g retained"),
        ("maa", &["8.1.126", "8.1.177"], "mṛga: ṛ→a, g→∅ intervocalic"),
        ("miga", &["8.1.128"], "mṛga: ṛ→i, g retained"),
        ("mia", &["8.1.128", "8.1.177"], "mṛga: ṛ→i, g→∅ intervocalic"),
    ]),
    ("svapna", &[
        ("siviṇa", &["8.2.108"], "svapna: i-epenthesis → siviṇo form"),
        ("sappaṇa", &["8.2.77", "8.2.89"], "svapna: cluster reduction"),
    ]),
    // Particles / indeclinables (Part XI)
    ("api", &[
        ("pi", &["8.1.41"], "api: a- elided → pi"),
        ("avi", &["8.1.41"], "api: opt. a- → avi"),
    ]),
    ("iti", &[
        ("tti", &["8.1.42"], "iti: i- elided after V → tti"),
        ("ti", &["8.1.42"], "iti: i- elided → ti"),
    ]),
    ("iva", &[
        ("vva", &["8.2.182"], "iva → vva"),
        ("va", &["8.2.182"], "iva → va"),
        ("via", &["8.2.182"], "iva → via"),
    ]),
    ("eva", &[
        ("eva", &[], "eva retained"),
        ("cia", &["8.2.184"], "eva: emphatic cia"),
    ]),
    // Numbers
    ("eka", &[
        ("ekka", &["8.2.98"], "eka: gemination → ekka"),
    ]),
    ("dvi", &[
        ("du", &["8.1.94"], "dvi: i→u"),
    ]),
    ("tri", &[
        ("ti", &["8.1.177"], "tri: r-cluster → ti"),
    ]),
    ("catur", &[
        ("cau", &["8.1.177"], "catur → cau"),
    ]),
    ("pañca", &[
        ("paṃca", &["8.1.25"], "pañca: ñ→ṃ before c"),
    ]),
    ("ṣaṣ", &[
        ("cha", &["8.1.265"], "ṣaṣ → cha"),
    ]),
    ("sapta", &[
        ("satta", &["8.2.45", "8.2.89"], "sapta: pt cluster → tta → satta"),
    ]),
    ("aṣṭa", &[
        ("aṭṭha", &["8.2.34", "8.2.89"], "aṣṭa → aṭṭha"),
    ]),
    ("nava", &[
        ("ṇava", &["8.1.229"], "nava: n→ṇ initial"),
    ]),
    ("daśan", &[
        ("dasa", &["8.1.260"], "daśan: ś→s, final n elision"),
    ]),
    // Common Sanskrit nouns
    ("śrī", &[
        ("siri", &["8.1.260", "8.2.104"], "śrī: ś→s, i-epenthesis"),
    ]),
    ("karma", &[
        ("kamma", &["8.2.79", "8.2.89"], "karma: r-elision, m-gemination"),
    ]),
    ("dharma", &[
        ("dhamma", &["8.2.79", "8.2.89"], "dharma: r-elision, m-gemination"),
    ]),
    ("mitra", &[
        ("mitta", &["8.2.79", "8.2.89"], "mitra: r-elision, t-gemination"),
    ]),
    ("putra", &[
        ("putta", &["8.2.79", "8.2.89"], "putra: r-elision, t-gemination"),
    ]),
    ("sarpa", &[
        ("sappa", &["8.2.79", "8.2.89"], "sarpa: r-elision, p-gemination"),
    ]),
    ("varṣa", &[
        ("vassa", &["8.1.260", "8.2.79", "8.2.89"], "varṣa: ṣ→s, r-elision, s-gemination"),
    ]),
    ("śabda", &[
        ("sadda", &["8.1.260", "8.2.77", "8.2.89"], "śabda: ś→s, bd cluster → dd"),
    ]),
    ("jagat", &[
        ("jaga", &["8.1.11"], "jagat: final t elision"),
        ("jagaṃ", &["8.1.23"], "jagat: final t→ṃ"),
    ]),
    ("manas", &[
        ("maṇa", &["8.1.11", "8.1.228"], "manas: final s elision, n→ṇ"),
    ]),
    ("tapas", &[
        ("tava", &["8.1.11", "8.1.231"], "tapas: final s elision, p→v"),
    ]),
    ("vayas", &[
        ("vaya", &["8.1.11", "8.1.177"], "vayas: final s elision, y→∅"),
    ]),
    ("śiras", &[
        ("sira", &["8.1.260", "8.1.11"], "śiras: ś→s, final s elision"),
    ]),
    ("duḥkha", &[
        ("dukha", &["8.2.72"], "duḥkha: cluster → h (opt.)"),
    ]),
    ("hasta", &[
        ("hattha", &["8.2.45", "8.2.89"], "hasta: st→th→ttha"),
    ]),
    ("sthāna", &[
        ("ṭhāṇa", &["8.2.9", "8.1.228"], "sthāna: st→ṭh, n→ṇ"),
    ]),
    ("satya", &[
        ("sacca", &["8.2.13", "8.2.89"], "satya: tya→ca→cca"),
    ]),
    ("jñāna", &[
        ("ṇāṇa", &["8.2.42", "8.1.228"], "jñāna: jñ→ṇ, n→ṇ"),
    ]),
    ("kāma", &[
        ("kāma", &[], "kāma: retained (m after ā not elided)"),
    ]),
    // ENGINE PATCH: pipeline gives aṇṇi (8.2.43 gna→ṇṇa over-applies to gni);
    ("agni", &[
        ("aggi", &["8.2.78", "8.2.89"], "agni: gn→gg (n is lower, elided; g doubled)"),
    ]),
    ("vāyu", &[
        ("vāu", &["8.1.177"], "vāyu: y→∅ intervocalic"),
        ("vāyu", &[], "vāyu: retained"),
    ]),
    ("pṛthivī", &[
        ("paḍhavī", &["8.1.88", "8.1.195"], "pṛthivī: ṛ→a, th→ḍh variant"),
    ]),
    ("tīrtha", &[
        ("tittha", &["8.1.104", "8.2.45"], "tīrtha: ī→u (h-variant), rt cluster"),
    ]),
    ("vyākaraṇa", &[
        ("vāgaraṇa", &["8.1.268"], "vyākaraṇa: vy-cluster reduction"),
    ]),
    ("ācārya", &[
        ("ajjhāvaa", &["8.1.73", "8.2.26"], "ācārya: ā→i (ācārya form), rya→jha"),
        ("āiriya", &["8.1.73"], "ācārya: standard Ardhamāgadhī"),
    ]),
    ("śayyā", &[
        ("sejjā", &["8.1.57", "8.2.89"], "śayyā: ś→s, init-V→e (śayyā-class), yy→jj"),
    ]),
    ("anna", &[
        ("aṇṇa", &["8.1.228", "8.2.89"], "anna: n→ṇ, gemination"),
    ]),
    ("kanna", &[
        ("kaṇṇa", &["8.1.228", "8.2.89"], "kanna: n→ṇ, gemination"),
    ]),
    ("parvata", &[
        ("pavvata", &["8.2.79", "8.2.89"], "parvata: r-elision, v-gemination"),
    ]),
    ("sarva", &[
        ("savva", &["8.2.79", "8.2.89"], "sarva: r-elision, v-gemination"),
    ]),
    ("jaya", &[
        ("jaa", &["8.1.177"], "jaya: y→∅"),
        ("jaya", &[], "jaya: retained"),
    ]),
    ("vijaya", &[
        ("vijaa", &["8.1.177"], "vijaya: y→∅"),
        ("vijaya", &[], "vijaya: retained"),
    ]),
    ("avyaya", &[
        ("avvaya", &["8.2.99"], "avyaya: v-gemination"),
    ]),
    ("saṃsāra", &[
        ("saṃsāra", &["8.1.25"], "saṃsāra: ṃ retained"),
    ]),
    // 8.1.261 special (nipātana)
    ("snuṣā", &[
        ("suṇhā", &["8.1.261"], "snuṣā → suṇhā: ṣ→ṇ (nipātana per 8.1.261)"),
    ]),
    // 8.2.86
    ("śmaśru", &[
        ("maṃsu", &["8.2.86", "8.1.260", "8.2.79", "8.1.25"], "śmaśru: initial ś elided (8.2.86), ś→s, r-elision"),
        ("massu", &["8.2.86", "8.1.260", "8.2.79"], "śmaśru: initial ś elided, s+r cluster → ss"),
    ]),
    ("śmaśāna", &[
        ("masāṇa", &["8.2.86", "8.1.260", "8.1.228"], "śmaśāna: initial ś elided (8.2.86), ś→s, n→ṇ intervocalic"),
    ]),
    // 8.2.21 (āścarya-class)
    ("āścarya", &[
        ("accharia", &["8.1.84", "8.2.21", "8.2.67"], "āścarya: ā→a (8.1.84), śca→ccha (8.2.21), rya→ria (8.2.67)"),
        ("acchajja", &["8.1.84", "8.2.21", "8.2.24"], "āścarya: ā→a (8.1.84), śca→ccha (8.2.21), rya→jja (8.2.24)"),
    ]),
];

pub fn lookup(stem: &str) -> Option<&'static [Entry]> {
    EXCEPTIONS
        .iter()
        .find(|(k, _)| *k == stem.trim())
        .map(|(_, v)| *v)
}
