# Code, Formeln und Diagramme

Probieren Sie Syntaxhervorhebung, mathematische Formeln und ein Flussdiagramm aus.

[Zur Übersicht](README.md)

## Codeblock

Die Sprachangabe am Anfang des Blocks steuert die Syntaxhervorhebung. Ändern Sie sie und vergleichen Sie die Darstellung.

```python
aufgaben = ["Quellen lesen", "Entwurf schreiben", "Text prüfen"]
for nummer, aufgabe in enumerate(aufgaben, start=1):
    print(f"{nummer}. {aufgabe}")
```

## Formeln

Im Absatz steht $d/n$ für den Anteil erledigter Aufgaben. Setzen Sie in der abgesetzten Formel konkrete Werte ein.

$$
p = \frac{d}{n} \times 100\%
$$

## Mermaid-Flussdiagramm

Fügen Sie nach dem Entwurf einen Schritt zur Überprüfung hinzu.

```mermaid
flowchart TD
    A[Quellen sammeln] --> B[Entwurf schreiben]
    B --> C{Bereit zur Freigabe?}
    C -->|Ja| D[Exportieren]
    C -->|Nein| B
```

Kontrollieren Sie die Darstellung in der Vorschau und nach dem Export.
