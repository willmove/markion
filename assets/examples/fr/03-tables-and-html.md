# Tableaux et HTML

Modifiez l’alignement, ajoutez des cellules et essayez les fusions HTML.

[Retour à l’index](README.md)

## Tableau Markdown

| Tâche | Responsable | Heures |
| :--- | :---: | ---: |
| Préparer le plan | Camille | 2 |
| Relire le guide | Alex | 4 |
| [Vérifier les étapes](13-project-plan.md) | Lou | 1 |

Les marqueurs `:---`, `:---:` et `---:` alignent les colonnes à gauche, au centre et à droite. En édition visuelle, ajoutez une colonne « État », puis annulez l’ajout.

## Cellules fusionnées

En mode source, modifiez les attributs `rowspan` et `colspan`, puis observez la grille.

<table>
<tr><th rowspan="2">Phase</th><th colspan="2">Livrables</th></tr>
<tr><th>Document</th><th>Contrôle</th></tr>
<tr><td>Préparation</td><td>Plan</td><td>Relu</td></tr>
</table>

<div>
<p><strong>Conclusion</strong>, <em>précision</em>, <u>mise en évidence</u> et <s>texte retiré</s>.</p>
<p align="center"><img src="../images/markion.png" alt="Logo Markion fourni" width="96" height="96"></p>
</div>

Modifiez la largeur et la hauteur ensemble pour conserver les proportions de l’image.
