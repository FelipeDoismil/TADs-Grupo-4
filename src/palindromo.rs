//Palindromo com deque
use std::collections::VecDeque;

fn verificar_palindromo(frase: &str) -> bool {

    let mut fila: VecDeque<char> = frase
        .chars()
        .filter(|c| c.is_alphabetic())
        .map(|c| c.to_lowercase().next().unwrap())
        .collect();

    while fila.len() > 1 {
        let inicio = fila.pop_front();
        let fim = fila.pop_back();

        if inicio != fim {
            return false;
        }
    }

    true
}

pub fn executar() {
    println!("=== Exercício 14: Verificação de Palíndromo ===\n");

    let exemplos = vec![
        "A man a plan a canal Panama",
        "racecar",
        "hello",
        "Was it a car or a cat I saw",
        "Rust",
        "Anotaram a data da maratona",
    ];

    for frase in exemplos {
        let resposta = if verificar_palindromo(frase) {
            "É palíndromo"
        } else {
            "Não é palíndromo"
        };

        println!("  \"{}\"\n   → {}\n", frase, resposta);
    }
}