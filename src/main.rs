use clap::{Parser, ValueEnum};
use std::{collections::HashMap, sync::LazyLock};

const MORSE: &[(char, &str)] = &[
    ('a', ".-"),
    ('b', "-..."),
    ('c', "-.-."),
    ('d', "-.."),
    ('e', "."),
    ('f', "..-."),
    ('g', "--."),
    ('h', "...."),
    ('i', ".."),
    ('j', ".---"),
    ('k', "-.-"),
    ('l', ".-.."),
    ('m', "--"),
    ('n', "-."),
    ('o', "---"),
    ('p', ".--."),
    ('q', "--.-"),
    ('r', ".-."),
    ('s', "..."),
    ('t', "-"),
    ('u', "..-"),
    ('v', "...-"),
    ('w', ".--"),
    ('x', "-..-"),
    ('y', "-.--"),
    ('z', "--.."),
    ('0', "-----"),
    ('1', ".----"),
    ('2', "..---"),
    ('3', "...--"),
    ('4', "....-"),
    ('5', "....."),
    ('6', "-...."),
    ('7', "--..."),
    ('8', "---.."),
    ('9', "----."),
    ('.', ".-.-.-"),
    (',', "--..--"),
    ('?', "..--.."),
    ('!', "-.-.--"),
];

static A_MORSE: LazyLock<HashMap<char, &'static str>> =
    LazyLock::new(|| MORSE.iter().copied().collect());

static DE_MORSE: LazyLock<HashMap<&'static str, char>> =
    LazyLock::new(|| MORSE.iter().map(|&(c, m)| (m, c)).collect());

#[derive(Parser)]
struct Args {
    /// texto de entrada
    texto: String,

    /// Decodificar a texto
    #[arg(short, long)]
    decodificar: bool,

    /// Tipo de codificacion
    #[arg(value_enum)]
    tipo: Tipo,
}

#[derive(Clone, ValueEnum)]
enum Tipo {
    Hex,
    Bin,
    Morse,
}

fn main() {
    let args = Args::parse();

    let resultado: String = match (args.tipo, args.decodificar) {
        (Tipo::Hex, false) => args.texto.bytes().map(|b| format!("{b:02x}")).collect(),
        (Tipo::Hex, true) => {
            let bytes: Vec<u8> = args
                .texto
                .as_bytes()
                .chunks(2)
                .map(|par| {
                    let texto = std::str::from_utf8(par).unwrap();
                    u8::from_str_radix(texto, 16).unwrap()
                })
                .collect::<Vec<u8>>();
            String::from_utf8(bytes).unwrap()
        }
        (Tipo::Bin, false) => args
            .texto
            .bytes()
            .map(|b| format!("{b:08b}"))
            .collect::<Vec<String>>()
            .join(" "),
        (Tipo::Bin, true) => {
            let bytes: Vec<u8> = args
                .texto
                .split_whitespace()
                .map(|g| u8::from_str_radix(g, 2).unwrap())
                .collect::<Vec<u8>>();
            String::from_utf8(bytes).unwrap()
        }
        (Tipo::Morse, false) => args
            .texto
            .to_lowercase()
            .split_whitespace()
            .map(|palabra| {
                palabra
                    .chars()
                    .filter_map(|c| A_MORSE.get(&c).copied())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect::<Vec<_>>()
            .join("/"),
        (Tipo::Morse, true) => args
            .texto
            .split("/")
            .map(|palabra| {
                palabra
                    .split_whitespace()
                    .filter_map(|m| DE_MORSE.get(m).copied())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join(" "),
    };

    println!("  -> {}", resultado);
}
