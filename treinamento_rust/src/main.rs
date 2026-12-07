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
    }

}

fn mostrar_pontuacao(p:i32) -> i32{
    return p+LIMITE;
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
*/