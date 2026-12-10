use std::io;

fn main() {
    menu();
}

fn menu(){
    loop{
        println!(r#"
|--------------------------|
|Opção 1
|--------------------------|
|Opção 2 (Recursiva)
|--------------------------|
|Opção 3 (Retorna String)
|--------------------------|
|Opção 4 (Soma)
|--------------------------|
|Opção 5 (Multiplicar)
|--------------------------|
|Opção 0 (Sair)
|--------------------------|
        "#);
        println!("Digite uma das opções: ");        
        let mut opcao: String = String::new();
        io::stdin()
        .read_line(&mut opcao)
        .expect("Falha ao ler a linha");

        let opcao: i32 = opcao.trim().parse().expect("Por favor, digite um numero");

        match opcao {
            1 => println!("Você escolheu a opção Um"),
            2 => {
                let mostrar_na_tela:i32 = recursiva(1);
                println!("{}", mostrar_na_tela);
            },
            3 => {
                println!("{}",retorna_string(3));
            },
            4 => {
                let n1: i16 = 5;
                let n2: i16 = 5; 
                let resultado: i16 = somar(&n1, &n2); 
                println!("Resultado de soma: {}", resultado)
            },
            5 => { 
                let resultado_multi: i32 = multiplicar(2, 5); 
                println!("Resultado da multiplicação: {}", resultado_multi)
            },
            0 => break,
            _ => println!("Você escolheu a opção inválida"),
        }
    }
}

fn somar(x:&i16, y:&i16) -> i16{
    let r:i16 = x + y; 
    return r;
}

fn multiplicar(x:i32, y:i32) -> i32{
    return x*y;
}

fn retorna_string(param: i32) -> String{
    if param == 10{
       return String::from("Este numero é igual a 10");
    }
    String::from("teste")
}

fn recursiva(i: i32) -> i32{
    if i > 10{
        return 0;
    }
    println!("O valor de i é : {}", i);
    recursiva(i + 1)
}