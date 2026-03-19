use std::fs::File;
use std::io::{BufRead, BufReader};



fn main() {

    let ruta = "hola.txt";
    let archivo = File::open(ruta).expect("No se encontró el libro");
    let lector = BufReader::new(archivo);

    let palabra_a_buscar = "hola";
    let mut contador = 0;

    for linea in lector.lines() {
        let contenido = linea.unwrap().to_lowercase();
        for palabra_linea in contenido.split_whitespace() {
            if palabra_linea.trim_matches(|c: char| !c.is_alphanumeric()) == palabra_a_buscar {
                contador += 1;
            }
        }
    }
    println!("La palabra '{}' aparece {} veces.", palabra_a_buscar, contador);
}