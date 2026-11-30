# Código, fórmulas y diagramas

Prueba el resaltado de sintaxis, las fórmulas y un diagrama Mermaid.

[Volver al índice](README.md)

## Bloques de código

El nombre del lenguaje en la apertura del bloque activa el resaltado de sintaxis. Cámbialo para comparar el resultado.

```python
tareas = ["leer las fuentes", "escribir el borrador", "revisar"]
for numero, tarea in enumerate(tareas, start=1):
    print(f"{numero}. {tarea}")
```

## Fórmulas

Dentro de un párrafo, $d/n$ indica la proporción de tareas terminadas. Sustituye las variables por números en la fórmula de abajo.

$$
p = \frac{d}{n} \times 100\%
$$

## Diagrama de flujo

Añade un paso de revisión entre el borrador y la decisión.

```mermaid
flowchart TD
    A[Reunir fuentes] --> B[Escribir un borrador]
    B --> C{¿Listo para compartir?}
    C -->|Sí| D[Exportar]
    C -->|No| B
```

Comprueba el aspecto de los bloques en la vista previa y después de exportar.
