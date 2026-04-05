//Janela deslizante
use std::collections::VecDeque;

fn max_janela(lista: &[i32], tamanho: usize) -> Vec<i32> {
    let mut fila: VecDeque<usize> = VecDeque::new(); // guarda índices
    let mut saida: Vec<i32> = Vec::new();

    for i in 0..lista.len() {

        while let Some(&inicio) = fila.front() {
            if inicio + tamanho <= i {
                fila.pop_front();
            } else {
                break;
            }
        }

        while let Some(&fim) = fila.back() {
            if lista[fim] <= lista[i] {
                fila.pop_back();
            } else {
                break;
            }
        }

        fila.push_back(i);

        if i >= tamanho - 1 {
            let idx = *fila.front().unwrap();
            saida.push(lista[idx]);
        }
    }

    saida
}

pub fn executar() {
    println!("=== Exercício 15: Janela Deslizante ===\n");

    let casos: Vec<(&str, Vec<i32>, usize)> = vec![
        ("Exemplo básico",  vec![1, 3, -1, -3, 5, 3, 6, 7], 3),
        ("Janela de 1",     vec![4, 2, 7, 1, 9],             1),
        ("Janela total",    vec![4, 2, 7, 1, 9],             5),
        ("Valores iguais",  vec![2, 2, 2, 2, 2],             3),
        ("Decrescente",     vec![9, 7, 5, 3, 1],             2),
    ];

    for (titulo, numeros, k) in casos {
        let resultado = max_janela(&numeros, k);

        println!("  {}", titulo);
        println!("  Lista: {:?}", numeros);
        println!("  k = {} → Resultado: {:?}\n", k, resultado);
    }
}