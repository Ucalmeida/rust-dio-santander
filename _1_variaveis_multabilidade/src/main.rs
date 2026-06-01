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
}

fn imprime() {
        println!("Imprime um teste!");
}
