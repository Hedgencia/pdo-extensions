# Canvas

Des tableaux Excalidraw infinis, rangés par Projet PDO, où l'on dessine, écrit à la main et pose des
Nodes de canvas. Principe : **l'encre d'abord**, ce qu'on trace s'affiche sans attendre le réseau ni
le travail de fond.

## Language

**Trait en cours**:
Un trait à main levée (Élément `freedraw`) entre l'appui et le lever du stylet, du doigt ou de la
souris ; il reste dans le navigateur jusqu'au lever (ADR-0013).
_Avoid_: stroke actif, dessin en cours

**Interface tablette**:
L'interface mobile d'Excalidraw (barre d'outils en bas, panneaux réduits) imposée quelle que soit la
taille de l'écran ; réglage **par navigateur**, libellé « Tablet interface » dans le menu ☰ (ADR-0012).
_Avoid_: mode mobile, mode compact

**Encre basse latence**:
Le Trait en cours dessiné dans un canvas désynchronisé du compositeur ; réglage par navigateur,
libellé « Low-latency ink », actif par défaut dès qu'un stylet est détecté (ADR-0012).
_Avoid_: mode stylet (c'est le « pen mode » d'Excalidraw, qui ignore le doigt)

**Mesures de latence**:
Les chiffres d'un Trait en cours, pris à son lever : échantillons reçus et gardés, délai de
l'entrée à l'image (médiane, p95), tâches longues ; montrés par le panneau « Latency measures » (par
navigateur) et produits par le banc de latence.
_Avoid_: stats, métriques de perf
