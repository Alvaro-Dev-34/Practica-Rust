use std::env;
use std::fs;

use colored::Colorize;

fn main() {

    ls2();

}

fn ls2() {
    //let path = Path::new(".");//Directorio actual
    let path = env::current_dir().unwrap();//Directorio actual
    match fs::read_dir(&path){
        Ok(entries) => {
            //println!("{}", "path".red());
            println!("{}", path.to_string_lossy().yellow());

            for entry in entries.flatten() {
                println!("{}", entry.file_name().to_string_lossy());
            }
        }
        Err(e) => eprintln!("Error: {}", e),
    }
}


