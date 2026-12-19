use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Section {
    S1,
    S2,
    S3,
    S4,
    S45,
    S5,
}

impl Section {
    pub fn from_label(s: &str) -> Option<Self> {
        match s {
            "Sección 1" => Some(Self::S1),
            "Sección 2" => Some(Self::S2),
            "Sección 3" => Some(Self::S3),
            "Sección 4" => Some(Self::S4),
            "Sección 4;5" => Some(Self::S45),
            "Sección 5" => Some(Self::S5),
            _ => None,
        }
    }

    pub fn place(self) -> &'static str {
        match self {
            Self::S1 => "Sección 1ª · Formación común",
            Self::S2 => "Sección 2ª · Mercancías",
            Self::S3 => "Sección 3ª · Viajeros",
            Self::S4 => "Sección 4ª · Complementaria mercancías",
            Self::S45 => "Secciones 4ª y 5ª · Complementaria común",
            Self::S5 => "Sección 5ª · Complementaria viajeros",
        }
    }
}

#[derive(Clone)]
pub struct Question {
    pub cod: u32,
    pub section: Section,
    pub objective: &'static str,
    pub text: String,
    pub options: [String; 4],
    pub answer: u8,
    pub norma: String,
    pub referencia: String,
}

pub struct Objective {
    pub key: &'static str,
    pub section: Section,
    pub title: &'static str,
}

pub struct Bank {
    pub questions: Vec<Question>,
    pub by_cod: HashMap<u32, usize>,
}

static BANK: OnceLock<Bank> = OnceLock::new();

const RAW: &str = include_str!("../data/questions.tsv");

pub fn bank() -> &'static Bank {
    BANK.get_or_init(|| {
        let mut questions = Vec::with_capacity(9000);
        let mut by_cod = HashMap::with_capacity(9000);
        for line in RAW.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() < 11 {
                continue;
            }
            let Some(section) = Section::from_label(f[0]) else {
                continue;
            };
            let Ok(cod) = f[2].parse::<u32>() else {
                continue;
            };
            let answer = match f[8] {
                "A" => 0,
                "B" => 1,
                "C" => 2,
                "D" => 3,
                _ => continue,
            };
            let idx = questions.len();
            questions.push(Question {
                cod,
                section,
                objective: objective_key(f[1]),
                text: f[3].to_string(),
                options: [f[4].to_string(), f[5].to_string(), f[6].to_string(), f[7].to_string()],
                answer,
                norma: f[9].to_string(),
                referencia: f[10].to_string(),
            });
            by_cod.insert(cod, idx);
        }
        Bank { questions, by_cod }
    })
}

fn objective_key(raw: &str) -> &'static str {
    match raw {
        "1.1" => "1.1",
        "1.2" => "1.2",
        "1.3" => "1.3",
        "1.3BIS" => "1.3BIS",
        "2.1" => "2.1",
        "3.1" => "3.1",
        "3.2" => "3.2",
        "3.3" => "3.3",
        "3.4" => "3.4",
        "3.5" => "3.5",
        "3.6" => "3.6",
        "1.4" => "1.4",
        "2.2" => "2.2",
        "3.7" => "3.7",
        "1.5" => "1.5",
        "1.6" => "1.6",
        "2.3" => "2.3",
        "3.8" => "3.8",
        "M1" => "M1",
        "M2" => "M2",
        "M3" => "M3",
        "M4" => "M4",
        "M5" => "M5",
        "M6" => "M6",
        "M9" => "M9",
        "M7V4" => "M7V4",
        "M8V5" => "M8V5",
        "V1" => "V1",
        "V2" => "V2",
        "V3" => "V3",
        "V6" => "V6",
        "V7" => "V7",
        "V8" => "V8",
        _ => "",
    }
}

pub fn key_label(key: &str) -> &'static str {
    match key {
        "1.3BIS" => "1.3 bis",
        _ => match objective_key(key) {
            "" => "Otros",
            _ => objective_key(key),
        },
    }
}

pub const OBJECTIVES: &[Objective] = &[
    Objective { key: "1.1", section: Section::S1, title: "Cadena cinemática" },
    Objective { key: "1.2", section: Section::S1, title: "Dispositivos de seguridad" },
    Objective { key: "1.3", section: Section::S1, title: "Optimizar el consumo de carburante" },
    Objective { key: "1.3BIS", section: Section::S1, title: "Anticipar y evaluar los riesgos del tráfico" },
    Objective { key: "2.1", section: Section::S1, title: "Entorno social y reglamentación" },
    Objective { key: "3.1", section: Section::S1, title: "Riesgos de la carretera y accidentes de trabajo" },
    Objective { key: "3.2", section: Section::S1, title: "Delincuencia y tráfico de personas" },
    Objective { key: "3.3", section: Section::S1, title: "Prevención de riesgos físicos" },
    Objective { key: "3.4", section: Section::S1, title: "Aptitud física y mental" },
    Objective { key: "3.5", section: Section::S1, title: "Situaciones de emergencia" },
    Objective { key: "3.6", section: Section::S1, title: "Imagen de marca de la empresa" },
    Objective { key: "1.4", section: Section::S2, title: "Operación de carga" },
    Objective { key: "2.2", section: Section::S2, title: "Reglamentación del transporte de mercancías" },
    Objective { key: "3.7", section: Section::S2, title: "Entorno económico del transporte de mercancías" },
    Objective { key: "1.5", section: Section::S3, title: "Seguridad y comodidad de los pasajeros" },
    Objective { key: "1.6", section: Section::S3, title: "Operación de carga" },
    Objective { key: "2.3", section: Section::S3, title: "Reglamentación del transporte de viajeros" },
    Objective { key: "3.8", section: Section::S3, title: "Entorno económico del transporte de viajeros" },
    Objective { key: "M1", section: Section::S4, title: "Mercancías peligrosas (formación básica)" },
    Objective { key: "M2", section: Section::S4, title: "Cisternas y contenedores-cisterna" },
    Objective { key: "M3", section: Section::S4, title: "Explosivos" },
    Objective { key: "M4", section: Section::S4, title: "Materias radiactivas" },
    Objective { key: "M5", section: Section::S4, title: "Protección de los animales" },
    Objective { key: "M6", section: Section::S4, title: "Sujeción de cargas" },
    Objective { key: "M9", section: Section::S4, title: "Mercancías bajo temperatura dirigida" },
    Objective { key: "M7V4", section: Section::S45, title: "Sensibilización y educación vial" },
    Objective { key: "M8V5", section: Section::S45, title: "Tacógrafo digital" },
    Objective { key: "V1", section: Section::S5, title: "Viajeros con discapacidad" },
    Objective { key: "V2", section: Section::S5, title: "Transporte escolar y de menores" },
    Objective { key: "V3", section: Section::S5, title: "Primeros auxilios" },
    Objective { key: "V6", section: Section::S5, title: "Atención al cliente" },
    Objective { key: "V7", section: Section::S5, title: "Atención e información a bordo" },
    Objective { key: "V8", section: Section::S5, title: "Protocolo de actuación ante un accidente" },
];

pub fn objective_title(key: &str) -> &'static str {
    OBJECTIVES
        .iter()
        .find(|o| o.key == key)
        .map(|o| o.title)
        .unwrap_or("Otros")
}
