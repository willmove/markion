# Tabellen und HTML

Richten Sie Spalten aus und verbinden Sie Zellen in einer HTML-Tabelle.

[Zur Übersicht](README.md)

## Markdown-Tabelle

| Aufgabe | Zuständig | Stunden |
| :--- | :---: | ---: |
| Unterlagen sammeln | Alex | 2 |
| Entwurf prüfen | Kim | 4 |
| [Meilensteine abgleichen](13-project-plan.md) | Toni | 1 |

Die Trennzeile enthält `:---`, `:---:` oder `---:` für linksbündige, zentrierte oder rechtsbündige Spalten. Fügen Sie beim visuellen Bearbeiten eine Spalte „Status“ hinzu und machen Sie die Änderung rückgängig.

## Verbundene Zellen

Wechseln Sie zum Quelltext. Ändern Sie `rowspan` und `colspan` und prüfen Sie das Raster.

<table>
<tr><th rowspan="2">Phase</th><th colspan="2">Ergebnisse</th></tr>
<tr><th>Dokument</th><th>Prüfung</th></tr>
<tr><td>Vorbereitung</td><td>Projektplan</td><td>Gelesen</td></tr>
</table>

<div>
<p><strong>Fett</strong>, <em>kursiv</em>, <u>unterstrichen</u> und <s>gestrichen</s>.</p>
<p align="center"><img src="../images/markion.png" alt="Mitgeliefertes Markion-Logo" width="96" height="96"></p>
</div>

Ändern Sie die Breite und Höhe gemeinsam, damit das Seitenverhältnis erhalten bleibt.
