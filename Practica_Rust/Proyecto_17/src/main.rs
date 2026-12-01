//Vector que contiene estructuras y manejamos losstrings de sus atributos
// video: 4h:03min

struct Person {
    name: String,
    fav_color: String,
    age: i32,
}

fn print(data: &str){
    println!("{:?}", data);
}

fn main() {
    //Create and sttore at least 3 people in a vector
    let people = vec! [
        Person {
            name: String::from("George"),
            fav_color: String::from("green"),
            age: 7,
        },
        Person {
            name: String::from("Anna"),
            fav_color: String::from("purple"),
            age: 9
        },
        Person {
            name: String::from("Katie"),
            fav_color: String::from("blue"),
            age:14,
        }
    ];

    //Iterate through vector using for..in loop
    for person in people{
        if person.age <= 10 {
            print(&person.name);
            print(&person.fav_color);
        }
    }
     
}
