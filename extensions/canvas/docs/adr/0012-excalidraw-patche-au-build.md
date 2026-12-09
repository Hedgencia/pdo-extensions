# Canvas : Excalidraw est patché au build, en des points vérifiés, plutôt que forké

> Statut : accepted (2026-12-09).

Écrire au stylet sur une tablette demande trois choses qu'Excalidraw 0.18.1 (la dernière version
publiée) ne permet pas : garder **tous** les échantillons du stylet (il n'ajoute qu'un point par
`pointermove`, alors que Chrome regroupe dans chaque événement tous les échantillons d'une image),
dessiner le trait en cours dans un canvas **basse latence** (contexte 2D `desynchronized`), et
**forcer l'interface mobile** quelle que soit la taille de l'écran (il la déduit de la seule taille
de son conteneur). Nous avons décidé de **patcher le code d'Excalidraw au build**, comme le fait
déjà le retrait de l'icône de lien sur les Nodes de canvas : chaque patch vise un motif précis du
bundle, et **le build échoue** si le motif n'est plus là après une montée de version. Chaque patch
reste désactivable à l'exécution par le Board (un drapeau qu'il pose), et sans drapeau Excalidraw
se comporte comme à l'origine.

## Alternatives écartées

- **Forker Excalidraw** : un dépôt et une publication à tenir, et chaque montée de version
  devient une fusion, pour trois modifications de quelques lignes.
- **Suivre la branche master d'Excalidraw**, qui a ajouté `UIOptions.getFormFactor` : non
  publiée, elle ne couvre que l'interface forcée, ni les points perdus ni le canvas basse latence.
- **Reconstruire le trait hors d'Excalidraw** (un calque de saisie à nous, rendu puis converti en
  Élément `freedraw` au lever) : deux moteurs de rendu de l'encre, un raccord visible au lever.

## Conséquences

Une montée de version d'Excalidraw passe par la vérification des patchs (le build le force). Le
jour où une version publiée offre l'équivalent d'un patch, ce patch est retiré au profit de l'API.
