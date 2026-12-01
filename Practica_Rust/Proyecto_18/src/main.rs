//
// video: 4h:16min

fn main() {

    //rust intuye el tipo de dato, pero mejor especificar
    let numbers: Vec<i32> = vec![1, 2, 3];


    // en enum Scroll(i32) --> ramificas dentro de una misma opcio
    enum Mouse {
        leftClick,
        RightClick,
        Scroll(i32),
    }

}
