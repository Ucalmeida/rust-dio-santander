const TIPO_DE_DADO: i8 = 2; // Escopo GLobal. Pode ser visto por todo o código
static UMA_VARIAVEL_ESTATICA: i8 = 3;
static mut UMA_VARIAVEL_ESTATICA_MUT: i8 = 3; // Multável

fn main() {
    // const TIPO_DE_DADO:i8 = 2; -> Escopo local, na função main. Só pode ser visto dentro dessa função
    variaveis();
    imprime();
}

fn variaveis() {
    let mut x: i32 = 5;
    println!("{}", x);
    x += 6;
    println!("Valor de X: {}", x);
    println!("Dentro da função variaveis: {}", TIPO_DE_DADO);
    println!("Static dentro de variaveis: {}", UMA_VARIAVEL_ESTATICA);
    // Posso trabalhar de modo unsafe por minha escolha
    unsafe {
        UMA_VARIAVEL_ESTATICA_MUT = 42;
        let valor: i8 = UMA_VARIAVEL_ESTATICA_MUT;
        println!("Variável Estática Mut: {}", valor);
    }
}

fn imprime() {
    println!("Constante: {}", TIPO_DE_DADO);
    println!("Static: {}", UMA_VARIAVEL_ESTATICA);
    unsafe {
        UMA_VARIAVEL_ESTATICA_MUT = 42;
        let valor: i8 = UMA_VARIAVEL_ESTATICA_MUT;
        println!("Variável Estática Mut: {}", valor);
    }
}
