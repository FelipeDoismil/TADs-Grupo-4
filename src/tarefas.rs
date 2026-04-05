//Tarefas com prioridade
use std::collections::VecDeque;

#[derive(Debug)]
enum Nivel {
    Alta,
    Baixa,
}

struct Acao {
    descricao: String,
    nivel: Nivel,
}

pub fn executar() {
    println!("=== Exercício 16: Gerenciador de Tarefas ===\n");

    let mut fila: VecDeque<Acao> = VecDeque::new();

    let lista: Vec<(&str, Nivel)> = vec![
        ("Enviar relatório",       Nivel::Baixa),
        ("Responder e-mail",       Nivel::Baixa),
        ("Servidor caiu!",         Nivel::Alta),
        ("Reunião de alinhamento", Nivel::Baixa),
        ("Bug em produção!",       Nivel::Alta),
        ("Atualizar documentação", Nivel::Baixa),
        ("Cliente sem acesso!",    Nivel::Alta),
    ];

    println!("--- Inserindo tarefas ---");
    for (desc, nivel) in lista {
        match nivel {
            Nivel::Alta => {
                println!("  [ALTA → frente] {}", desc);
                fila.push_front(Acao {
                    descricao: desc.to_string(),
                    nivel,
                });
            }
            Nivel::Baixa => {
                println!("  [baixa → fundo ] {}", desc);
                fila.push_back(Acao {
                    descricao: desc.to_string(),
                    nivel,
                });
            }
        }
    }

    println!("\n--- Processando tarefas ---");
    let mut pos = 1;

    while let Some(item) = fila.pop_front() {
        println!(
            "  {}º → [{:?}] {}",
            pos, item.nivel, item.descricao
        );
        pos += 1;
    }

    println!("\nFila vazia? {}\n", fila.is_empty());
}