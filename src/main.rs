fn main() {
    // Shadowing with normal variable
    let x = 5;
    let x = 2;
    
    println!("Shadowing with normal variable: {x}");
    
    // Shadowing with mut variable
    let mut x = 10;
    let x = "anonymous"; // you can shadow with a new type
    
    println!("Shadowing with mut variable: {x}");
}
