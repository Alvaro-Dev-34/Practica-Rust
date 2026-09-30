

fn metodo_print(texto: &str){
    println!("{:?}", texto);
}

fn main() {
    //String: owned property para almacenar en struct
    //&str: borrowed cuando se pasa a una funcion

    //tipo &str : este texto se presta automaticamente al pasar a la funcion
    metodo_print("texto sin propiedad");
    //este string se le da propieda al usar: to_owned()
    let owned_string = "owned string".to_owned();

    let another_owned_string = String::from("Another");
    metodo_print(&owned_string);
    metodo_print(&another_owned_string);
}
