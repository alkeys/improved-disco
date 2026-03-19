use std::process::Command;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    descargar_libro();

    let ruta = "El_principito.txt";
    let lector = leer_archivo(ruta);

    let palabra_a_buscar = "rosa";
    let contador = contar_palabra_en_linea(lector, palabra_a_buscar);
    println!("La palabra '{}' aparece {} veces en el libro.", palabra_a_buscar, contador);

    let lector = leer_archivo(ruta);

    let palabra_a_buscar = "triste";
    let contador = contar_palabra_en_linea(lector, palabra_a_buscar);
    println!("La palabra '{}' aparece {} veces en el libro.", palabra_a_buscar, contador);

}



fn leer_archivo(ruta: &str) -> BufReader<File> {
    let archivo = File::open(ruta).expect("No se encontró el libro");
    BufReader::new(archivo)
}

/**
 * Función para contar cuántas veces aparece una palabra específica en una línea de texto.
 * La función toma una línea de texto y la palabra a buscar, y devuelve el número de veces que la palabra aparece en esa línea, sin importar mayúsculas o minúsculas.
 * - Parámetros:
 *  - `linea`: La línea de texto en la que se buscará la palabra
 * - `palabra`: La palabra que se desea contar en la línea
 * - Retorna:
 * - El número de veces que la palabra aparece en la línea, sin importar mayúsculas o minúsculas.
 * - Ejemplo de uso:
 * let linea = "La rosa es una flor hermosa. La rosa tiene espinas.";
 * let palabra = "rosa";
 * let contador = contar_palabra_en_linea(linea, palabra);
 * println!("La palabra '{}' aparece {} veces en la línea.", palabra, contador);
 * - Salida:
 * La palabra 'rosa' aparece 2 veces en la línea.
 * - Nota: La función ignora las mayúsculas y minúsculas
* return contador;
 */
fn contar_palabra_en_linea(lector: BufReader<File>, palabra: &str) -> usize {
    let mut contador = 0;
    let palabra = palabra.to_lowercase();
// Iterar sobre cada línea del archivo
    for linea in lector.lines() {
        // Convertir la línea a minúsculas para hacer la búsqueda insensible a mayúsculas
        let contenido = linea.unwrap().to_lowercase();
        // Dividir la línea en palabras y contar cuántas veces aparece la palabra buscada
        for palabra_linea in contenido.split_whitespace() {
            // Eliminar caracteres no alfanuméricos de la palabra de la línea antes de compararla con la palabra buscada
            if palabra_linea.trim_matches(|c: char| !c.is_alphanumeric()) == palabra {
                contador += 1;
            }
        }
    }

    contador
}



/** Función para descargar un libro desde una URL utilizando el comando `curl`.
 * wget https://archive.org/download/ElPrincipitoAntoineDeSaintExupery/El_principito-_Antoine_De_Saint_Exupery_djvu.txt
 */
fn descargar_libro() {
    let output = Command::new("wget")
        .arg("-O")
        .arg("El_principito.txt")
        .arg("https://archive.org/download/ElPrincipitoAntoineDeSaintExupery/El_principito-_Antoine_De_Saint_Exupery_djvu.txt")
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        println!("Libro descargado exitosamente.");
    } else {
        eprintln!("Error al descargar el libro: {}", String::from_utf8_lossy(&output.stderr));
    }
}