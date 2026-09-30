fn main() {
    //Vectors

    //Creo un vector inmutable
    let v = vec![1,2,3];

    println!("Vector estatico[0]: {}", v[0]);
    println!("Vector estatico[1]: {}", v[1]);

    //uso el anterior vector como mutable

    let mut vector_estatico = Vec::new();

    vector_estatico.push(1);
    vector_estatico.push(2);
    vector_estatico.push(3);

    vector_estatico.pop();//eleimino el ultimo elemento del vector
    vector_estatico.len();

    println!("Vector mutable:");
    for i in vector_estatico {
        println!("{}", i);
    }
}
