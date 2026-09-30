
struct Empleado {
    name: String,
    //name: &str,
        //da error si uso &str : un atributo debe ser proiedad de struct, no puede ser prestado
}

fn main() {
    let emp_name = "Jayson".to_owned();
    let emp_name = String::from("Jayson");
    let emp = Empleado {
        name: emp_name
    };

    println!("{}", emp.name);
}
