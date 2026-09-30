fn main() {
    //Ejercicio vectores

    //Imprimir: 10, 20, "Treinta" y 40
    //imprimir longitud del vector

    let my_numbers = vec![10,20,30,40];

    for num in &my_numbers { //usop & oara prestar el vector: sino la propiedad se mueve al metodo iterator por el for
        match num {
            30 => println!("Treinta"),
            _ => println!("{:?}", num),
        }
    }

    println!("Número de elementos en el vector: {}", my_numbers.len());
}
