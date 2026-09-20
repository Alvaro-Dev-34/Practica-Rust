//Practica: impl --> añade metodos a los struct

struct Temperatura {
    degrees_f: f64,
}

impl Temperatura {
    fn show_temp(&self) {
            println!("{} degrees F", self.degrees_f);
    }

    //este fn me cuesta, es complicado
    fn funcion_2 () -> Self{
        Self { degrees_f: 32.0 }
    }
}

fn main() {
   let temp = Temperatura {degrees_f:0.0};
   
   temp.show_temp();
    temp.show_temp();
   temp.show_temp();
   temp.show_temp();

    println!("{}", temp.degrees_f); //esta linea es para comprobar que se devulve la propiedad de "temp"

   let cold = Temperatura::funcion_2();
   

   cold.show_temp();

}
