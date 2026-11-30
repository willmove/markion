# Code, formules et diagrammes

Essayez la coloration syntaxique, les équations et un organigramme Mermaid.

[Retour à l’index](README.md)

## Bloc de code

Le nom de langage après les accents graves active la coloration. Changez-le et comparez le résultat.

```python
taches = ["lire les sources", "écrire le brouillon", "relire"]
for numero, tache in enumerate(taches, start=1):
    print(f"{numero}. {tache}")
```

## Formules

Dans un paragraphe, $d/n$ représente la part des tâches terminées. Remplacez les variables par des nombres dans la formule ci-dessous.

$$
p = \frac{d}{n} \times 100\%
$$

## Diagramme de déroulement

Ajoutez une étape de relecture entre le brouillon et la décision.

```mermaid
flowchart TD
    A[Consulter les sources] --> B[Rédiger le brouillon]
    B --> C{Prêt à partager ?}
    C -->|Oui| D[Exporter]
    C -->|Non| B
```

Vérifiez les blocs dans l’aperçu et dans le format exporté.
