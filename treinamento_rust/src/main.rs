use std::io;


const TIPO_DE_DADO:i8 = 2; //Nao pode ser mutavel e tem tipo declarado explicitamente
const PI:f64 = 3.14159;
const NOME:&str = "Rust";
const TAXA:f64 = 0.05;
static mut UMA_VARIAVEL_ESTATICA:i8 = 4; //Pode ser mutavel

//Exercicio proposto pelo chat
const LIMITE:i32 = 100;

fn main() {
    let mut x: i8 = 5;
    x += 6;
    println!("{}", x);

    let valor:f64 = 1000.0;
    let resultado = valor * TAXA;

    let pontuacao:i32 = 25;
    println!("Pontuação: {}",mostrar_pontuacao(pontuacao));
    println!("---------------------------------");
    println!("Resultado: {}", resultado);
    println!("---------------------------------");
    println!("Constante: {}", TIPO_DE_DADO);
    println!("---------------------------------");
    println!("Constante: {}", PI);
    println!("---------------------------------");
    println!("Constante: {}", NOME);
    println!("---------------------------------");
    imprime();
}

fn imprime(){
    unsafe{
        UMA_VARIAVEL_ESTATICA = 12;
        let valor = UMA_VARIAVEL_ESTATICA + 12;
        println!("Constante: {}", TIPO_DE_DADO);
        println!("---------------------------------");
        println!("Constante: {}", PI);
        println!("---------------------------------");
        println!("Constante: {}", NOME);
        println!("---------------------------------");
        println!("Estatica: {}", valor);
        println!("---------------------------------");
    }

    calc_idade();
    condicionais();
    tabuada();
}

fn mostrar_pontuacao(p:i32) -> i32{
    return p+LIMITE;
}

fn calc_idade(){
    let name: &str = "Fulano";

    let ano_nascimento: u16 = 2002;
    let ano_atual: u16 = 2026;

    let mes_nascimento: u8 = 7;
    let mes_atual: u8 = 7;

    let dia_nascimento: u8 = 18;
    let dia_atual: u8 = 19;
    let mut idade_atual: u16 = ano_atual - ano_nascimento;
    
    if mes_nascimento >= mes_atual && dia_nascimento > dia_atual{
        idade_atual -= 1;
    }
    println!("O {name}, tem {idade_atual} anos");
}

fn condicionais(){
    let mes: u8 = 6;

    if mes > 5 && mes <= 10{
        println!("Estamos no meio do ano");
    }else if mes >= 1 && mes <= 5{
        println!("É começo de ano")
    }

    match mes {
        1 => println!("Janeiro"),
        2 => println!("Fevereiro"),
        3 => println!("Março"),
        4 => println!("Abril"),
        5 => println!("Maio"),
        6 => println!("Junho"),
        7 => println!("Julho"),
        8 => println!("Agosto"),
        9 => println!("Setembro"),
        10 => println!("Outubro"),
        11 => println!("Novembro"),
        12 => println!("Dezembro"),
        _ => println!("Opção invalida")
    }
    let mut contatador: i8 = 0;

    loop{
        println!("contatador: {contatador}");
        
        contatador += 1;
        if contatador == 5 {
            break;
        }
    }

    let nomes: [&str; 3] = ["Ana", "Jonas", "Maria"];

    for (indice, nome) in nomes.iter().enumerate(){
        println!("Posição: {indice}, Nome: {nome}")
    }

    let mut x: i16 = 3;
    while x < 20{
        println!("novamente");
        println!("------------");
        if x > 3 { break; }
        x += 1;
    }
}

fn tabuada(){
    println!("Digite o valor da tabuada: ");
    let mut valor_tabuada: String = String::new();
    io::stdin()
    .read_line(&mut valor_tabuada)
    .expect("Falha ao ler linha");

    let valor_tabuada: i32 = valor_tabuada.trim().parse().expect("Por favor, digite um numero");
    for multiplicador in 1..=10{
        println!("{} x {} = {}", multiplicador, valor_tabuada, (multiplicador * valor_tabuada))
    }
}
/*
Para variaveis statics onde podemos utilizar o mut, deve-se ter cuido com casos
de multi-thread.
A propria linguagem exige que use tal variavel em um bloco de codigo chamado unsafe{}
*/

/*
Exercício: 
1. Criar uma constante chamada 'LIMITE', que ira guardar o valor 100; 
    Depois criar uma variavel mutavel chamada 'pontuacao' que começara com 25;
    Por fim, criar uma função (fn) chamada mostrar_pontuacao que vai receber como parametro a pontuação e imprima seu valor.

2. Criar função para calcular idade, usando o ano de nascimento e o ano atual. Utilizar metodos condicionais para validar o mês de nascimento,
   e se caso o mês de nascimento for menor que mes atual, remove um do ano atual.
*/