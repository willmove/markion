# Tablas y HTML

Alinea columnas y combina celdas en una tabla HTML.

[Volver al índice](README.md)

## Tabla Markdown

| Tarea | Responsable | Horas |
| :--- | :---: | ---: |
| Reunir materiales | Ana | 2 |
| Revisar el borrador | Dani | 4 |
| [Comprobar los hitos](13-project-plan.md) | Sam | 1 |

En la fila separadora, `:---`, `:---:` y `---:` alinean a la izquierda, al centro y a la derecha. Añade una columna «Estado» en edición visual y deshaz el cambio.

## Celdas combinadas

Pasa a código fuente, cambia `rowspan` y `colspan` y comprueba la cuadrícula.

<table>
<tr><th rowspan="2">Fase</th><th colspan="2">Entregables</th></tr>
<tr><th>Documento</th><th>Revisión</th></tr>
<tr><td>Preparación</td><td>Plan</td><td>Revisado</td></tr>
</table>

<div>
<p><strong>Negrita</strong>, <em>cursiva</em>, <u>subrayado</u> y <s>tachado</s>.</p>
<p align="center"><img src="../images/markion.png" alt="Logotipo de Markion incluido" width="96" height="96"></p>
</div>

Cambia el ancho y el alto a la vez para mantener las proporciones de la imagen.
