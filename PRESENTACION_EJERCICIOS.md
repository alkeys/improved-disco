# Presentacion: Busqueda y Conteo de Palabras en Rust

## 1) Objetivo de la practica
Aprender a procesar texto con Rust usando archivos reales.

En estos ejercicios:
- `ContarPalabras.rs`: cuenta una palabra en `hola.txt`.
- `busqueda/src/main.rs`: descarga un libro y cuenta palabras como `rosa` y `triste`.

---

## 2) Mapa general del proyecto

![Flujo de datos del proyecto](assets/flujo_datos.svg)

---

## 3) Ejercicio 1: `ContarPalabras.rs`

### Paso a paso
1. Abre `hola.txt` con `File::open`.
2. Crea un lector eficiente con `BufReader`.
3. Recorre cada linea con `lines()`.
4. Pasa a minusculas con `to_lowercase()`.
5. Divide en tokens con `split_whitespace()`.
6. Limpia simbolos con `trim_matches`.
7. Compara contra `"hola"` e incrementa el contador.

### Paso a paso detallado 
1. `File::open("hola.txt")`
Abre el archivo y devuelve un objeto `File`.
Si el archivo no existe, el programa falla con `expect("No se encontró el libro")`.

2. `BufReader::new(archivo)`
Envuelve el archivo en un lector por buffer.
Leer con buffer es mas eficiente porque evita hacer lecturas pequenas repetidas del disco.

3. `for linea in lector.lines()`
Recorre el archivo linea por linea.
Cada elemento de `lines()` es un `Result<String, Error>`, por eso luego se usa `unwrap()`.


4. `linea.unwrap().to_lowercase()`
`unwrap()` extrae la cadena de texto de la linea.
`to_lowercase()` convierte todo a minusculas para comparar sin errores por mayusculas.
Ejemplo: `"HOLA"`, `"Hola"`, `"hola"` pasan a ser `"hola"`.

5. `split_whitespace()`
Separa la linea en palabras usando espacios, tabs o saltos como separadores.
Ejemplo: `"hola mundo cruel"` se convierte en `"hola"`, `"mundo"`, `"cruel"`.

6. `trim_matches(|c: char| !c.is_alphanumeric())`
Limpia caracteres no alfanumericos al inicio y al final de cada token.
Sirve para quitar puntuacion como comas o puntos.
Ejemplo: `"hola,"` -> `"hola"`, `"(hola)"` -> `"hola"`.

7. Comparacion e incremento
Si la palabra limpia coincide con la palabra buscada, se incrementa `contador`.
Codigo clave:
```rust
if palabra_linea.trim_matches(|c: char| !c.is_alphanumeric()) == palabra_a_buscar {
	contador += 1;
}
```
Al final se imprime el total acumulado.

### Flujo de datos de este ejercicio

![Flujo del ejercicio 1](assets/flujo_datos.svg)

### Ejecutar
```bash
rustc ContarPalabras.rs -o contar && ./contar
```

### Ejemplo real explicado (Ejercicio 1)
Supongamos este contenido en `hola.txt`:

```text
Hola, mundo.
hola! HOLA?
adios hola.
```

Si buscas la palabra `"hola"`, el programa hace esto:
1. Convierte cada linea a minusculas.
2. Separa por espacios.
3. Limpia signos (`hola,`, `hola!`, `hola?`, `hola.` -> `hola`).
4. Compara cada token con `"hola"`.

Conteo final esperado:
- Linea 1: `Hola,` -> 1
- Linea 2: `hola! HOLA?` -> 2
- Linea 3: `adios hola.` -> 1
- Total: `4`

Salida esperada en consola:
```text
La palabra 'hola' aparece 4 veces.
```

---

## 4) Ejercicio 2: Proyecto `busqueda`

### Funciones principales
- `descargar_libro()`: usa `wget` para obtener `El_principito.txt`.
- `leer_archivo(ruta)`: devuelve un `BufReader<File>`.
- `contar_palabra_en_linea(lector, palabra)`: realiza el conteo total.

### Ejecutar
```bash
cd busqueda
cargo run
```

### Ejemplo real explicado (Ejercicio 2)
Con `El_principito.txt` descargado, el flujo en `main` es:

```rust
let palabra_a_buscar = "rosa";
let contador = contar_palabra_en_linea(lector, palabra_a_buscar);
println!("La palabra '{}' aparece {} veces en el libro.", palabra_a_buscar, contador);
```

Luego se repite con otra palabra (`"triste"`).

Ejemplo de salida (los numeros cambian segun edicion del libro):
```text
Libro descargado exitosamente.
La palabra 'rosa' aparece 44 veces en el libro.
La palabra 'triste' aparece 30 veces en el libro.
```

---

## 5) Arquitectura de funciones

![Arquitectura de funciones](assets/arquitectura_funciones.svg)

## 5.1) Grafico de conteo como ejemplo de lo que esperamos 

![Grafico de barras de conteo](assets/grafico_conteo_ejemplo.svg)

---

## 6) Conceptos de Rust que practicas
- Manejo de archivos: `std::fs::File`
- Lectura por buffer: `BufReader` + `lines()`
- Limpieza y transformacion de texto
- Reutilizacion de funciones
- Errores simples con `expect`
- Ejecucion de comandos del sistema con `Command`

### Mini ejemplo de transformacion interna
Este fragmento es la clave para que el conteo sea correcto:

```rust
let contenido = linea.unwrap().to_lowercase();
for palabra_linea in contenido.split_whitespace() {
	if palabra_linea.trim_matches(|c: char| !c.is_alphanumeric()) == palabra {
		contador += 1;
	}
}
```

Ejemplo de como se transforma:
- Token original: `"Rosa,"`
- Tras `to_lowercase()`: `"rosa,"`
- Tras `trim_matches(...)`: `"rosa"`
- Comparacion con `"rosa"`: coincide, suma `1`

---


## 7) Ejercicio final (reto)

### Enunciado
Extiende `busqueda` para analizar otro libro `.txt` y buscar palabras nuevas.

### Requisitos
1. Cambiar la URL por otro libro de dominio publico.
2. Guardarlo con otro nombre, por ejemplo `don_quijote.txt`.
3. Buscar al menos 3 palabras distintas.
4. Mostrar resultados en consola con el formato:
`La palabra 'amor' aparece X veces en el libro.`


### Pista tecnica
```rust
let lector = leer_archivo("don_quijote.txt");
let total = contar_palabra_en_linea(lector, "amor");
println!("La palabra 'amor' aparece {} veces.", total);
```

### Bonus
Pedir las palabras por teclado con `std::io` para que la busqueda sea dinamica.

