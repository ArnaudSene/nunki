# État de la conception — nunki

<!-- Fichier tenu par l'agent orchestrateur. C'est la mémoire du processus :
     un agent qui reprend le projet sans historique de conversation doit pouvoir
     continuer en lisant ce seul fichier. Mettre à jour à chaque temps « Consigner »
     et en fin de session. -->

**Sigles et préfixes**, développés une fois pour tout le fichier : SRC (Source), SH (Stakeholder), BO (Business Objective), C (Constraint), H (Hypothesis), R (Risk), OD (Open Decision), UC (Use Case), AC (Acceptance Criterion), BR (Business Rule), ADR (Architecture Decision Record), IA (intelligence artificielle), HQ (Headquarters, le poste de commandement), API (Application Programming Interface), CI (Continuous Integration), PR (pull request, demande de fusion), BDD (Behavior-Driven Development), uid (user identifier), TDD (Test-Driven Development), CRAP (Change Risk Anti-Patterns).

## 1. Situation

| Clé | Valeur |
|---|---|
| Projet | nunki |
| Répertoire de conception | `design/` (racine du dépôt nunki) |
| Profil | Produit (décideur, 2026-11-26) |
| Mode d'interaction | Proposition : transposition d'un existant (principes § 16.2) |
| Guide | `ai-driven-software-design` : phase 1 lue sur `main` au commit `fb3589d` ; contrat de spec (`spec_format: 1`) lu sur `main` au commit `8c6b2ab` pour la migration de forme |
| Phase en cours | 1 — Cadrage, terminée : G1 revalidée le 2026-11-30. La phase 2, Analyse fonctionnelle, attend la migration de `design/` au format du contrat de spec (OD-25, R-14) |
| Temps de boucle | Phase 1, temps 7 (Gate) : G1, validée le 2026-11-29 puis rouverte par la relecture de sa pull request (Q1.33 à Q1.37), est revalidée le 2026-11-30, liste de contrôle à 10 sur 10 |
| Prochaine action | 1) Le décideur fusionne la pull request de G1 (#215) vers `dev`. 2) Une fois fusionnée : `design/**` et `design.config.yaml` dans les chemins protégés du projet (Q1.5 a). 3) Le HQ écrit la preuve par exécution d'OD-17 (Q1.32 c), que le décideur valide avant son lancement ; son détail et son résultat restent au HQ privé (Q1.29 a). 4) Le contrat de spec (OD-25) est fusionné dans le guide, sur `main` au commit `8c6b2ab` : migrer `design/` à son format dans une pull request à part, sans renuméroter, jusqu'à ce que son validateur ne rende aucun constat bloquant, puis ouvrir la phase 2 |
| Dernière mise à jour | 2026-11-30 |

**Pourquoi une transposition et non une adoption en place** (principes
§ 16.3) : SRC-1 n'a aucun identifiant stable, ses règles n'ont ni critère de
conformité ni exemples séparés, et il mêle sans cesse le problème et la
solution. L'adopter en place reviendrait à garder ces trois défauts.

**Ce qui fait foi pendant la transition** (décideur, 2026-11-28, Q1.2, précisé le 2026-11-29) : `SPEC.md` décrit ce que nunki fait aujourd'hui et reste la référence du code jusqu'à ce que le code cite les identifiants de `design/`, une migration qui suit G12 (Q1.37 a) ; il est gelé jusqu'à G12 — aucune mission ne change le comportement qu'il décrit, hormis les petites corrections et une correction de sécurité que le décideur approuve (Q1.32 c). `design/` ne change que dans une session de conception que le décideur conduit (Q1.37 a). `design/` décrit ce que nunki doit devenir : une phase validée fait foi pour la cible, pas encore pour le code. Après G12, une mission migre les citations `SPEC 4.x` du code vers les identifiants de `design/`, puis `SPEC.md` est supprimé (OD-18) ; `design/` est alors la seule spécification.

**Ce que décrit `design/`** (décideur, 2026-11-28, réponse « a » à Q1.6
reformulée) : le nunki **amélioré**, et non une copie des sources.

- **SRC-1 est l'existant** : ce que fait nunki tel qu'il est construit sur
  `dev` au commit `f97749a`, après la version 0.2.0. Chacun de ses éléments
  est gardé par défaut, et peut changer à n'importe quelle gate.
- **Les améliorations** viennent des cinq axes du décideur, énoncés le
  2026-11-22 et cités dans `01-scoping.md` § 1.
- **SRC-2 n'est pas une source de vérité** : « La mettre comme source de
  vérité est dangereux ». Chacune de ses décisions est une proposition à
  revalider une par une en phase 2, et OD-1 à OD-17 restent ouvertes.

swarm-forge, dépôt public de Robert C. Martin, est une inspiration pour
l'axe 3, et non une source. Le HQ l'a lu le 2026-11-22, en session, sans en
noter le commit (H-9).

## 2. Registre des sources (`SRC-n`)

| Id | Titre | Emplacement | Version lue (numéro, date ou commit) | Phases alimentées | Statut (à transposer, transposée, archivée) |
|---|---|---|---|---|---|
| SRC-1 | `SPEC.md` — la spécification de nunki | `SPEC.md`, à la racine du dépôt | commit `f97749a` (2026-11-27), 4 076 lignes | 1 à 12 | à transposer |
| SRC-2 | Discussion du HQ (Headquarters, le poste de commandement : la session qui pilote nunki pour le décideur) « livraison autonome » : décisions validées par le décideur, pas encore écrites dans SRC-1 (livraison automatique, porte 9 et `acceptance.sh`, relecteur, plan et parallèle, `notify`). Depuis le 2026-11-28 (Q1.6), ce ne sont plus que des propositions, à revalider une par une en phase 2 : SRC-2 n'est pas une source de vérité | `~/.nunki/<id>/hq/discussions/livraison-autonome.md`, dans le home du projet, hors du dépôt (`<id>` : l'identifiant que `nunki sessions` nomme) | fichier du 2026-11-27 05:24 UTC (temps universel coordonné), sha256 `15206710b882…`, 516 lignes. Le fichier s'allonge par son journal : la version lue reste ses 516 premières lignes, dont le sha256 est inchangé le 2026-11-29 | 1, 2, 3, 6, 12 | À transposer : propositions à revalider une par une en phase 2 ; pas une source de vérité (Q1.6) |
| SRC-3 | `AGENTS.md` — les règles du dépôt nunki (langues, git, preuve, tests, Rust, dépendances, ce que nunki ne fait jamais) | `AGENTS.md`, à la racine du dépôt (`CLAUDE.md` en est un lien) | commit `f97749a` (2026-11-27) | 1, 6, 7, 11, 12 | à transposer ; transposée pour la phase 1 (C-9, C-13, C-14). La PR de G1 la modifie (§ 1, § 2 et § 9 ; Q1.30 a, Q1.37 a), et la version suivante sera relue |

## 3. Gates

| Gate | Date | Décision | Dérogations | OD (décisions ouvertes) rattachées, non tranchées |
|---|---|---|---|---|
| G1 | 2026-11-30 | Validée par le décideur (« je valide G1 ») le 2026-11-29, puis rouverte le même jour par la relecture de sa pull request : un point bloquant, dix majeurs et quatre mineurs, traités par Q1.33 à Q1.37 et par les corrections du journal. Revalidée par le décideur (« je valide G1 ») le 2026-11-30, sans dérogation : liste de contrôle à 10 sur 10, vision amendée (Q1.34 a) comprise | Aucune. Les échéances de BO-9 et BO-10 passent par OD-19 | OD-25 (avant la phase 2) ; OD-1, OD-2, OD-3, OD-4, OD-5, OD-6, OD-7, OD-8, OD-9, OD-10, OD-12, OD-13, OD-14, OD-16, OD-24, OD-27, OD-28 (phase 2) ; OD-11, OD-19, OD-20, OD-21, OD-26 (phase 3) ; OD-22, OD-23 (phase 4) ; OD-15 (phase 6) ; OD-29 (phase 9) ; OD-17 (la preuve par exécution avant G12 et avant toute fusion par nunki ; décision écrite en phase 9) |
| G2 | | | | |
| G3 | | | | |
| G4 | | | | |
| G5 | | | | |
| G6 | | | | |
| G7 | | | | |
| G8 | | | | |
| G9 | | | | |
| G10 | | | | |
| G11 | | | | |
| G12 | | | | |

## 4. Questions en attente

Le premier lot (Q1.1 à Q1.5, réglage de la transposition) a reçu sa réponse
le 2026-11-28 : voir le journal.

Les questions ont plusieurs origines :

- Q1.6 à Q1.20 sont nées du premier brouillon de cadrage ;
- la réponse à Q1.6, le 2026-11-28, a changé le cadre ;
- les axes du décideur ont fait naître Q1.21 à Q1.24 ;
- les réponses du 2026-11-29 et la relecture critique ont fait naître Q1.25 à Q1.32 ;
- la relecture de la pull request de G1, le 2026-11-29, a fait naître Q1.33 à Q1.37.

La numérotation est stable : une question qui ne se pose plus est marquée
*Caduque*, et son numéro n'est jamais réutilisé. Les contradictions citées
sont numérotées comme au § 10 de `01-scoping.md`.

**État des questions**

| Question | État |
|---|---|
| Q1.6 | Tranchée, après reformulation (décideur, 2026-11-28, réponse « a ») : `design/` décrit le nunki amélioré. SRC-1 est l'existant, gardé par défaut. SRC-2 n'est pas une source de vérité, et ses décisions sont des propositions à revalider en phase 2 |
| Q1.7 | Tranchée (décideur, 2026-11-29) : une fonctionnalité est un `UC-n`. On mesure d'abord, avec une cible expérimentale de 2 à 3 fonctionnalités par jour, sans intervention hors incident technique (OD-26). Reportée dans `01-scoping.md` (BO-1, BO-9). Son option c), retirer BO-7, est close par Q1.36 a), qui l'approuve |
| Q1.8 | Tranchée (décideur, 2026-11-29) : c), aussi des développeurs extérieurs. H-5 infirmée ; reportée dans SH-4, SH-11 et le contexte d'usage |
| Q1.9 | Tranchée (décideur, 2026-11-29) : a), aucune obligation légale de plus. Reportée dans `01-scoping.md` § 5 |
| Q1.10 | Caduque. Les gestes de l'humain sont ceux de l'existant (SRC-1 § 4.2, § 4.5), gardés par défaut. La phrase de SRC-1 § 1 est un écart de rédaction, corrigé dans la transposition. Déléguer la livraison est une proposition de SRC-2, pour la phase 2 |
| Q1.11 | Tranchée sans être posée, par une décision déjà prise du décideur (voir le journal) : le jeton du projet seul, comme dans l'existant (SRC-1 § 4.2) |
| Q1.12 | Tranchée sans être posée, par une décision déjà prise du décideur (voir le journal) : l'abonnement seul, sans clé d'API. La phrase du tableau des harnais est retirée dans la transposition |
| Q1.13 | Renvoyée en OD-28 pour la phase 2, comme elle le prévoyait sans réponse (relecture de la PR de G1, 2026-11-29) |
| Q1.14 | Renvoyée en OD-29 pour la phase 9, comme elle le prévoyait sans réponse (relecture de la PR de G1, 2026-11-29) |
| Q1.15 | Tranchée par défaut : a), comme elle le prévoyait sans réponse. En phase 2, l'orchestrateur relit `verify` et rapporte ce que fait le code ; la phrase fausse est corrigée dans la transposition |
| Q1.16 | Tranchée par défaut : a), comme elle le prévoyait sans réponse. Les trois corrections sont faites dans la transposition, et notées dans `traceability.md` § 6 |
| Q1.17 | Tranchée (décideur, 2026-11-29) : a), `AGENTS.md` est SRC-3. Reportée dans les citations de `01-scoping.md` |
| Q1.18 | Tranchée (décideur, 2026-11-29) : a). Reportée dans C-17 et dans la justification du profil |
| Q1.19 | Caduque. L'existant est gardé par défaut et peut changer à une gate (décideur, 2026-11-28). Rust et Docker sont des choix de l'existant, réexaminables en phase 7 |
| Q1.20 | Caduque. Le décideur a nommé le problème le 2026-11-22 : « son point faible est le temps d'une mission » |
| Q1.21 à Q1.24 | Tranchées (décideur, 2026-11-29) : Q1.21 a), Q1.22 a), Q1.23 a), Q1.24 b) et c). Reportées dans `01-scoping.md` (périmètre 14 à 18, BO-8, BO-10) |
| Q1.25 | Tranchée (décideur, 2026-11-29) : a), le contrat de spec. Reporté dans `01-scoping.md` (BO-11, périmètre 19, C-16) |
| Q1.26 | Tranchée (décideur, 2026-11-29) : a), « Je l'approuve telle qu'elle est écrite ». Reportée dans `01-scoping.md` § 1 ; la liste de G1 est à 10 sur 10 |
| Q1.27 | Tranchée (décideur, 2026-11-29) : a), « Oui : la cible suppose que le décideur n'a pas à relire avant la fusion ; BO-9 mesure ce qu'il choisit de relire, après la fusion ou par échantillon. Le débit se compte sur les `UC-n` tels que G2 les valide, et le délai d'une fonctionnalité a sa propre cible ». Cette cible est [seuil à fixer] (OD-26). Reportée dans BO-1, BO-9, SH-1 et le glossaire (« Intervention ») |
| Q1.28 | Tranchée (décideur, 2026-11-29) : a), « Garder la cible : la fusion par nunki entre dans la cible, et la façon de la faire reste une proposition à revalider en phase 2, avec ces quatre OD avant toute fusion ». OD-5, OD-8, OD-15 et OD-17 sont donc à trancher avant toute fusion par nunki. Reportée dans `01-scoping.md` § 3, § 4 C, § 10 n° 13 et 14, et dans OD-26 |
| Q1.29 | Tranchée (décideur, 2026-11-29) : a), « Garder dans `design/` la question en termes neutres (ce qui doit être garanti), sans le chemin d'attaque ; le détail reste dans le HQ privé ». Les passages concernés sont formulés en exigences, et resserrés par Q1.33 a) |
| Q1.30 | Tranchée (décideur, 2026-11-29) : a). La note de SRC-3 § 1 finit désormais par « After G12, once the code cites `design/`'s identifiers instead of `SPEC.md`'s sections, `design/` is the only specification and `SPEC.md` is removed. » ; l'orchestrateur l'a appliquée à `AGENTS.md` |
| Q1.31 | Tranchée (décideur, 2026-11-29) : a), des règles posées d'avance par le décideur ; un risque que sa politique ne couvre pas reste une intervention. C-10 est réécrite, et OD-27 ouverte |
| Q1.32 | Tranchée (décideur, 2026-11-29) : c), prouver d'abord par exécution, sans changer le comportement, ce qui tient dans le gel ; puis, si le risque est confirmé, une mission de sécurité avant G12. Reportée dans OD-17, C-15 et le § 1 |
| Q1.33 | Tranchée (décideur, 2026-11-29) : a), resserrer les passages dans un nouveau commit de la même pull request ; le commit déjà publié reste dans l'historique |
| Q1.34 | Tranchée (décideur, 2026-11-29) : a). La vision dit « garde les garanties de l'existant sur les agents » ; C-10 dit « la livraison jusqu'à la fusion, déclarée pour le projet » ; le périmètre gagne le point 20. La vision amendée est approuvée avec la revalidation de G1 (décideur, 2026-11-30) |
| Q1.35 | Tranchée (décideur, 2026-11-29) : a). OD-27 couvre ce que nunki peut trancher au nom du décideur : les risques au-dessus de `LOW` et les équivalences. Un cas que ses règles ne couvrent pas lui revient |
| Q1.36 | Tranchée (décideur, 2026-11-29) : a). G1 approuve la formulation de BO-7, les indicateurs de BO-8 et de BO-11, et les probabilités et impacts des risques ; ils restent révisables à chaque gate |
| Q1.37 | Tranchée (décideur, 2026-11-29) : a). Trois phrases au § 1 de `AGENTS.md`, et `design/` au § 9 (texte au journal) |

**Pour G1** : aucune question ne bloque plus. Q1.13 et Q1.14 sont renvoyées
en OD-28 et OD-29, et Q1.15 et Q1.16 sont tranchées par défaut. G1 est revalidée le
2026-11-30.

**Q1.26 — Approuvez-vous la vision ?** · impact : élevé · bloque : l'item ★ « vision approuvée » de G1
**Réponse du décideur (2026-11-29)** : a) — « Je l'approuve telle qu'elle est écrite ».
Contexte : la vision de `01-scoping.md` § 1 a été réécrite le 2026-11-29 avec vos réponses : la fonctionnalité (Q1.7), les développeurs extérieurs (Q1.8), le guide (Q1.21), le contrat de spec (Q1.25). C'est le seul item de la liste de G1 qui reste ouvert.
Options :
  a) Je l'approuve telle qu'elle est écrite — *recommandé : chacun de ses éléments vient de vos axes du 2026-11-22 ou de vos réponses du 2026-11-29, et la phrase ne fixe aucune solution*
  b) Je l'amende : …
Si vous ne tranchez pas maintenant : la vision reste une *proposition IA*, et G1 ne peut pas passer, puisque cet item est marqué ★.

**Q1.22 — Axes 1 et 2 : où vivent l'agent d'aide à la spécification et le découpeur, et sont-ils le même agent ?** · impact : élevé · bloque : les points 14 et 15 du périmètre, SH-2, SH-3, le contexte d'usage
**Réponse du décideur (2026-11-29)** : a) — deux capacités distinctes : l'aide à la rédaction, en dialogue avec le décideur, et le découpage, dont le plan est validé par le décideur ; où chacune tourne (session HQ ou agent lancé par nunki) se décide en phase 6.
**Option répondue** (relecture critique, 2026-11-29) : le décideur a répondu à l'option telle que l'orchestrateur la lui a présentée, et non au texte ci-dessous : « a) Deux capacités distinctes. La rédaction se fait en dialogue avec toi. Le découpage produit un plan que tu valides. Où chacune tourne, HQ ou nunki, se décide en phase 6. » L'option a) écrite ici, qui faisait du découpeur un agent lancé par nunki, n'est donc pas ce qui est tranché.
Contexte : vous demandez « À toi de me dire si cet agent doit être le même que l'agent de rédaction ». La réponse dépend d'où vivent ces agents, et cela change le périmètre de nunki. L'existant pose deux règles :
- « Aucun agent ne tourne jamais en interactif », hormis le HQ (SRC-1 § 4.1) ;
- un agent ne pose jamais de question bloquante (SRC-1 § 3.1.7).
L'aide à la spécification se fait en dialogue avec vous : elle ne peut donc pas être un agent que nunki lance, et elle reste dans la session HQ, le seul lieu interactif. Les trois options ci-dessous respectent ces deux règles. Ce qui les sépare est le découpeur. Le découpage peut se faire sans dialogue, puisque son résultat se valide. Un découpeur qui ne peut pas poser de question bloquante marque une tâche bloquée avec sa question, comme SRC-2 § 3 le propose déjà. SRC-2 propose d'en faire deux procédures du HQ, hors du code de nunki (SRC-2 § 6, point 7).
Options :
  a) L'aide à la spécification est une procédure de la session HQ, en dialogue avec vous. Le découpeur est un agent distinct, que nunki lance sans interaction. Vous validez le découpage, et nunki fige la spécification et le découpage validés — *recommandé (proposition IA) : un agent qui découpe un travail qu'il n'a pas spécifié garde l'indépendance de point de vue que SRC-1 § 2 donne à chaque rôle. Et un découpage que nunki lance, fige et vérifie ne dépend plus du contexte de la session HQ, qui se perd*
  b) Les deux sont des procédures de la session HQ, hors du code de nunki : c'est la proposition de SRC-2
  c) Un seul agent fait les deux, dans la session HQ
Si vous ne tranchez pas maintenant : j'ouvre une OD. Les axes 1 et 2 restent dans le périmètre sans dire ce que nunki en porte, et leur forme passe en phase 6.

**Q1.21 — Axe 1 : quelle méthode de spécification ?** · impact : élevé · bloque : le point 14 du périmètre, BO-8, le terme « Spécification » du glossaire
**Réponse du décideur (2026-11-29)** : a) — le guide, proportionné à la mission. À reporter dans `01-scoping.md` (périmètre 14, BO-8).
**Option répondue** (relecture critique, 2026-11-29) : le décideur a répondu à l'option telle que l'orchestrateur la lui a présentée : « a) Le guide, proportionné : phases 1 à 12 pour un projet neuf, phase 13 pour une évolution ». Le levier du profil (principes § 10 du guide) est gardé aussi, puisqu'il vient du guide lui-même.
Contexte : vous hésitez entre deux méthodes, et dites « À évaluer lequel correspond le mieux pour nous » :
- la spécification en Gherkin et son plan de recette, qu'évoque Robert C. Martin ;
- le guide `ai-driven-software-design`.
Les deux ne s'excluent pas. Le guide écrit déjà ses critères `AC-n` en Gherkin (règle d'or 13), et sa phase 11, la stratégie de test, tient le rôle d'un plan de recette. Mais le guide entier est lourd pour une petite mission sur un projet existant (OD-16 : la phase 13, ou la transposition). Je n'ai pas lu le texte de Robert C. Martin, faute d'accès réseau. SRC-2 propose le guide (« En bref » 1).
Options :
  a) Le guide, proportionné à la mission par son profil ou par sa phase 13, avec ses critères en Gherkin comme forme exécutable — *recommandé : d'après votre description, il couvre les deux artefacts de Robert C. Martin, et il y ajoute la traçabilité jusqu'au besoin. C'est déjà la méthode de cette conception*
  b) La spécification en Gherkin et le plan de recette seuls, plus légers
  c) Évaluer les deux sur une même mission réelle avant de choisir, en phase 2
Si vous ne tranchez pas maintenant : j'ouvre une OD. L'axe 1 garde « méthode à choisir », et BO-8 reste sans définition de « spécification ».

**Q1.7 — Cibles et échéances des objectifs** · impact : élevé · bloque : BO-1, BO-7, BO-8, BO-9 (OD-19, OD-20) · question de découverte
**Réponse du décideur (2026-11-29)** : une fonctionnalité est un `UC-n` ; « trop de lignes de code » vaut pour les deux raisons, ce que le décideur relit et la taille de chaque mission ; on mesure d'abord, avec une **cible expérimentale de 2 à 3 fonctionnalités par jour, sans intervention du décideur sauf incident technique** (« manque d'espace disque, docker down, plus de crédit IA, etc. »). À reporter dans `01-scoping.md` : BO-1 (délai d'une fonctionnalité, de sa spec validée à sa fusion ; interventions du décideur et attente cumulée par fonctionnalité), BO-9 (lignes que le décideur relit ; taille d'une mission) ; la cible expérimentale avec une OD qui la confirme après mesure.
Contexte : BO-1, la durée d'une mission, est l'objectif de tête. Les sources lui donnent des valeurs de départ, mais aucune cible ni échéance :
- 109 h et 77 % d'attente sur une mission rejouée (mesure rapportée par SRC-2, à revérifier) ;
- 42 % d'attente sur sept missions (SRC-1 § 7) ;
- 10 missions sur 50 au-delà de trois retours au codeur (SRC-1 § 4.5).
Pour les autres : BO-8 part d'absent, BO-9 est à mesurer, BO-4 a sa cible (0), et BO-10 est atteint.
Options (*proposition IA à confirmer*) :
  a) Pour chaque BO, une cible et une échéance (une date ou une version)
  b) « Mesurer d'abord » : il reste [seuil à fixer], et OD-20 porte la mesure sur les missions archivées
  c) Retirer un BO qui ne vous sert pas. BO-7 est une *proposition IA*
Recommandation : répondez d'abord pour BO-1 : quelle durée visez-vous, et pour quelle sorte de mission ? Dites aussi quelle valeur de départ fait référence (77 % ou 42 %), et si BO-9 se mesure par mission ou par tâche (OD-24).
Si vous ne tranchez pas maintenant : OD-19 et OD-20 restent ouvertes. G1 peut passer avec ces [seuil à fixer], puisque chacun a son OD, son responsable et son échéance.

**Q1.9 — Obligations légales et réglementaires** · impact : élevé · bloque : l'item « contraintes légales demandées » de G1, et les contraintes C-n · question de découverte
**Réponse du décideur (2026-11-29)** : a) — aucune obligation de plus que C-5, C-13 et les conditions des fournisseurs. L'item « contraintes légales demandées » de G1 est coché.
Contexte : les sources ne nomment que trois choses :
- les conditions d'utilisation des fournisseurs tiers (C-5) ;
- les conditions de l'abonnement du harnais et de la forge (C-1 à C-7) ;
- la licence Apache-2.0 (C-13).
nunki garde pourtant des données qui peuvent être personnelles ou sensibles : votre identité (`me.yaml`), les journaux du HQ, des jetons, des identifiants de test, et bientôt les spécifications écrites en amont. Et les pull requests sont publiques.
Options (*proposition IA à confirmer*) :
  a) Aucune obligation de plus que C-5, C-13 et les conditions des fournisseurs
  b) Des obligations sur les données personnelles que nunki garde, au titre du RGPD (Règlement général sur la protection des données)
  c) D'autres : les licences des dépendances, l'export, les conditions d'un client
Recommandation : confirmez a) ou nommez celles qui s'appliquent. « Aucune » est une réponse valable.
Si vous ne tranchez pas maintenant : j'ouvre une OD, et l'item de G1 reste non coché.

**Q1.8 — Qui d'autre que vous utilise ou utilisera nunki ?** · impact : élevé · bloque : SH-4, SH-11, H-5, le contexte d'usage · question de découverte
**Réponse du décideur (2026-11-29)** : c) — aussi des développeurs extérieurs, qui installent les versions publiées. H-5 est infirmée ; SH-4 et SH-11 à reprendre dans `01-scoping.md`.
Contexte : les sources décrivent un seul humain. SRC-1 § 4.3 prévoit pourtant le cas où « ils sont deux » : l'arbitre d'une mission. Et le dépôt est public et publie des versions.
Options (*proposition IA à confirmer*) :
  a) Vous seul, pour la version cible
  b) Aussi d'autres humains sur vos projets : un arbitre, un relecteur de pull request
  c) Aussi des développeurs extérieurs, qui installent les versions publiées
Recommandation : citez toutes celles qui s'appliquent, chacune avec son ordre de grandeur aujourd'hui et dans trois ans.
Si vous ne tranchez pas maintenant : je garde H-5, c'est-à-dire l'option a). SH-4 et SH-11 restent « à identifier ».

**Q1.24 — Axe 5 : que reste-t-il à faire ?** · impact : moyen · bloque : BO-10, le point 18 du périmètre, le point 4 de « Plus tard » · question de découverte en partie
**Réponse du décideur (2026-11-29)** : b) et c) — une stack TypeScript sans Next.js, et qu'une branche puisse changer de version épinglée sans bloquer les autres slots du projet. L'axe 5 n'est donc atteint qu'en partie (BO-10 à réviser).
Contexte : l'axe 5 est livré pour les trois stacks : un lancement refuse une version que le projet n'épingle pas exactement (SRC-1 § 4.2 ; missions `exact-versions` et `versions-hardening`). SRC-1 laisse pourtant trois écarts écrits :
- vous citez « typescript », mais nunki ne connaît TypeScript que par la stack Next.js, c'est-à-dire un `package.json` qui dépend de `next` (SRC-1 § 4.2) ;
- les outils de nunki lui-même restent épinglés par le fragment, et « Les relever est une décision à part » (SRC-1 § 4.2) ;
- l'image est partagée par les slots d'un projet : un slot dont la branche épingle autrement est refusé à son lancement suivant (SRC-1 § 4.2).
Options (*proposition IA à confirmer*) :
  a) Rien de plus : l'axe 5 est atteint (BO-10)
  b) Une stack TypeScript sans Next.js dans la version cible
  c) Qu'une branche puisse changer de version épinglée sans bloquer les autres slots du projet
  d) Un autre langage (le « etc. ») : lequel ?
Recommandation : citez ceux de b) à d) qui correspondent à un projet que vous orchestrez aujourd'hui. Les autres restent sous « Plus tard ».
Si vous ne tranchez pas maintenant : BO-10 reste atteint, et b) à d) restent sous le point 4 de « Plus tard ».

**Q1.23 — Axe 3 : que prendre de swarm-forge, et jusqu'où changer les agents techniques ?** · impact : moyen · bloque : le point 16 du périmètre
**Réponse du décideur (2026-11-29)** : a) — les trois rôles actuels sont gardés et leurs règles améliorées ; ce que swarm-forge confie à un rôle, nunki le confie à une porte partout où une mesure peut le vérifier (par exemple le score CRAP et les doublons plutôt qu'un rôle de nettoyage).
Contexte : vous écrivez « il faudrait les améliorer au besoin en s'inspirant de swarm-forge ». swarm-forge est un dépôt public de Robert C. Martin sur la coordination d'agents de code. Je ne l'ai pas lu, faute d'accès réseau. Vous êtes satisfait du résultat du travail actuel. SRC-2 propose « des règles, pas de nouveaux rôles » (« En bref » 3).
Options :
  a) Pour la version cible, améliorer les règles et les consignes des trois rôles actuels, sans changer leur nombre. Lire swarm-forge avant la phase 2, et en tirer des propositions une par une — *recommandé : le résultat actuel vous satisfait, et la phase 2 pourra élargir si la lecture le justifie*
  b) Permettre aussi de revoir le jeu des rôles (en ajouter, en scinder) selon le modèle de swarm-forge
  c) Décider après la lecture de swarm-forge
Pour la lecture : cloner le dépôt en lecture seule, à côté de nunki (principes § 16.1.4), et le citer comme inspiration, pas comme source.
Si vous ne tranchez pas maintenant : je suis a), et j'ouvre une OD.

**Q1.18 — Budget, délai, équipe** · impact : moyen · bloque : les contraintes C-n, la justification du profil · question de découverte
**Réponse du décideur (2026-11-29)** : a) — aucun budget au-delà de l'abonnement, aucune échéance imposée, une équipe d'un humain et de ses agents.
Contexte : les sources ne disent ni budget (hors l'abonnement, C-1), ni échéance, ni taille d'équipe.
Options (*proposition IA à confirmer*) :
  a) Aucun budget au-delà de l'abonnement, aucune échéance imposée, une équipe d'un humain et de ses agents
  b) Autre : un budget, une date, des personnes
Recommandation : dites ce qui est imposé de l'extérieur (une contrainte C-n), et ce qui n'est qu'une préférence.
Si vous ne tranchez pas maintenant : j'ouvre une OD, et aucune contrainte n'est écrite.

**Q1.17 — Déclarer l'`AGENTS.md` du dépôt comme source SRC-3** · impact : faible · bloque : C-9, C-13, C-14
**Réponse du décideur (2026-11-29)** : a) — `AGENTS.md` du dépôt déclaré SRC-3, lu au commit `f97749a`.
**Note** (relecture critique, 2026-11-29) : les trois contraintes du contexte sont C-13 (licence et dépendances) et C-14 (langues). C-9 cite aussi SRC-3, à son § 8, d'où sa présence sous « bloque ».
Contexte : trois contraintes (licence, dépendances, langues) ne sont écrites que dans l'`AGENTS.md` du dépôt. Le refus d'être un générateur de projets s'y trouve aussi. Le registre des sources ne le déclare pas.
Options :
  a) Le déclarer SRC-3, lu au commit `f97749a` — *recommandé : chaque élément doit citer une source déclarée (règle d'or 3)*
  b) Le citer comme règles du dépôt, sans le déclarer
Si vous ne tranchez pas maintenant : je le cite comme « `AGENTS.md` du dépôt, `f97749a` », comme aujourd'hui.

**Q1.13 — Une mission `prototype` qui expose une surface** · impact : moyen · bloque : les règles de forme (phase 2) ; ne bloque pas G1
Contexte : c'est la contradiction n° 5, interne à l'existant. SRC-1 § 2 dit : « `security: agent` s'impose dès que la mission a des services, une surface exposée (HTTP, fichier importé, message reçu), de l'authentification, de la cryptographie, ou un parseur d'entrée non fiable ». La ligne `rigor` de la même table dit : « Un `prototype` est la forme code seul par construction : `mission new`, le démarrage et le recadrage refusent des services ou l'agent sécurité à côté de lui ». Rien ne dit ce que devient un prototype qui expose une surface.
Options :
  a) L'obligation l'emporte : une mission qui expose une surface ne peut pas être `prototype`, et le cadrage le refuse en donnant la raison — *recommandé : « refuser est sûr » (SRC-1 § 3.2), et la liste des chemins « empêche la facilité » (SRC-1 § 2)*
  b) Le niveau l'emporte : un prototype peut exposer une surface sans agent sécurité, et il le dit
  c) Autre : …
Si vous ne tranchez pas maintenant : j'ouvre une OD pour la phase 2.

**Q1.14 — Un HQ en environnement interactif voit-il tout le home du projet ?** · impact : moyen · bloque : la phase 9 ; ne bloque pas G1
Contexte : c'est la contradiction n° 6, interne à l'existant. Le tableau des montages de SRC-1 § 4.1, ligne « interactif (HQ) », dit : « tout `~/.nunki/<projet>/` ». SRC-1 § 4.1, « le HQ du projet », dit : « Jamais monté dans un conteneur, hormis le dossier de chaque mission ». Et SRC-1 § 4.2 dit : « Aucun conteneur ne monte le home du projet ni ce fichier », c'est-à-dire le jeton du projet.
Options :
  a) La règle « jamais monté » l'emporte : un HQ en environnement interactif ne voit pas les jetons — *recommandé : c'est le sens du refus du générateur et de C-10*
  b) L'exception du HQ (SRC-1 § 2) s'étend à tout le home, jeton compris, et la règle générale le dit
Si vous ne tranchez pas maintenant : j'ouvre une OD pour la phase 9.

**Q1.15 — nunki relit-il la fin d'un run du codeur ?** · impact : moyen · bloque : les règles du flux (phase 2) ; ne bloque pas G1
Contexte : c'est la contradiction n° 7, interne à l'existant. SRC-1 § 4.3 dit : « Aujourd'hui seuls les runs que `nunki` relit — intégrateur et sécurité — y passent : la fin d'un run du codeur n'est pas encore relue par `nunki`. » La même section, sous « Un run par lot », dit : « `nunki verify` relit le run du codeur dans cet ordre ». Et SRC-1 § 7 dit : « le premier run du codeur compris ».
Options :
  a) Laisser le code trancher en phase 2 : je relis `verify` et rapporte ce qu'il fait, puis la phrase fausse est corrigée dans la transposition — *recommandé : `AGENTS.md` § 1 du dépôt fait de l'écart entre le code et la spec un constat*
  b) Décider maintenant de la règle voulue : …
Si vous ne tranchez pas maintenant : je fais a).

**Q1.16 — Trois écarts de rédaction de l'existant** · impact : faible · bloque : — ; ne bloque pas G1
Contexte : ce sont les contradictions n° 8 à 10 :
- `watch` a deux états selon § 4.3, et trois selon § 4.2 ;
- § 4.3 parle de « cinq paramètres », en nomme six et ne donne que cinq valeurs par défaut ;
- § 4.4 (porte 8) dit « la section 7 interdit les dépendances git », alors que la règle est au § 7 de l'`AGENTS.md` du dépôt.
Options :
  a) Corriger dans la transposition : `watch` a trois états (tourne, fini, gelé, comme `Paused` dans le code) ; il y a six paramètres, dont le plafond d'attente du harnais à six heures ; la règle cite `AGENTS.md` § 7 — *recommandé : chaque correction suit un autre passage de SRC-1, ou le code*
  b) Une autre lecture : …
Si vous ne tranchez pas maintenant : je fais a), et je le note dans `traceability.md` § 6.

**Q1.25 — Quand définir le contrat de spec entre le guide et nunki ?** · impact : élevé · bloque : phase 2, OD-25
**Réponse du décideur (2026-11-29)** : a) — finir G1 en ajoutant ce contrat aux objectifs et au périmètre de nunki, puis le définir dans le dépôt du guide avant la phase 2, que l'on écrira directement dans ce format. Le décideur lance la mise à niveau du guide dans une session parallèle.
Contexte : le décideur (2026-11-29) : « il faut que ce que je bâtis avec le guide de conception crée une structure que nunki peut exploiter » ; « Il faut un cadre déterministe que nunki doit pouvoir valider car une étape importante c'est qu'on puisse tester et valider la spec. »

**Q1.27 — Relire le code avant la fusion, est-ce une intervention ?** · impact : élevé · bloque : BO-1, BO-9 (relecture critique, M4)
**Réponse du décideur (2026-11-29)** : a) — relire avant la fusion est une intervention. La cible du délai d'une fonctionnalité est [seuil à fixer] (OD-26).
Contexte : la cible expérimentale (Q1.7) est « sans intervention du décideur sauf incident technique » ; BO-9 compte les lignes que le décideur relit. Si cette relecture précède la fusion, elle est une intervention. Le débit visé (2 à 3 fonctionnalités par jour) monterait aussi en scindant un `UC-n` en plusieurs.
Options :
  a) Oui : la cible suppose que le décideur n'a pas à relire avant la fusion ; BO-9 mesure ce qu'il choisit de relire, après la fusion ou par échantillon. Le débit se compte sur les `UC-n` tels que G2 les valide, et le délai d'une fonctionnalité a sa propre cible, [seuil à fixer] (OD-26) — *recommandé : c'est le sens de « sans intervention », et un `UC-n` scindé après G2 ne gonfle pas le compte*
  b) Non : relire reste un geste du décideur, hors du compte des interventions
Si vous ne tranchez pas maintenant : j'ouvre une OD, et la cible de BO-1 reste marquée à confirmer.

**Q1.28 — La cible suppose que nunki fusionne : la garder ?** · impact : élevé · bloque : BO-1, le périmètre (relecture critique, B3)
**Réponse du décideur (2026-11-29)** : a) — la cible est gardée, fusion par nunki comprise. OD-5, OD-8, OD-15 et OD-17 sont à trancher avant toute fusion par nunki.
Contexte : sans intervention du décideur, la fusion n'est plus humaine (SRC-1 § 3.1.1 : « le merge est humain »). La manière d'y arriver est la proposition de livraison de SRC-2, qui reste à revalider en phase 2 (Q1.6) ; OD-5, OD-8, OD-15 et OD-17 devraient être tranchées avant toute fusion par nunki.
Options :
  a) Garder la cible : la fusion par nunki entre dans la cible, et la façon de la faire reste une proposition à revalider en phase 2, avec ces quatre OD avant toute fusion — *recommandé : c'est la conséquence de votre cible, sans décider la solution*
  b) La cible s'arrête à la pull request ouverte : la fusion reste humaine et compte pour une intervention acceptée par fonctionnalité
Si vous ne tranchez pas maintenant : la cible reste marquée *proposition IA* sur ce point.

**Q1.29 — Publier, dans un dépôt public, une faiblesse ouverte ?** · impact : moyen · bloque : la PR de G1 (relecture critique, M11)
**Réponse du décideur (2026-11-29)** : a).
Contexte : certaines garanties de la cible ne sont pas encore prouvées par exécution. Le projet retient de ses pull requests le détail d'un constat de sécurité non corrigé (SRC-1 § 4.5, SH-9).
Options :
  a) Garder dans `design/` la question en termes neutres (ce qui doit être garanti), sans le chemin d'attaque ; le détail reste dans le HQ privé — *recommandé : la spec doit nommer l'exigence, pas la faiblesse*
  b) Publier tel quel
  c) Tout retirer de `design/`, et garder les identifiants avec un renvoi au HQ
Si vous ne tranchez pas maintenant : la PR de G1 attend.

**Q1.30 — Préciser l'ordre dans la note de `AGENTS.md`** · impact : faible · bloque : la PR de G1 (relecture critique, M1)
**Réponse du décideur (2026-11-29)** : a) — appliquée à `AGENTS.md` par l'orchestrateur.
Contexte : la note validée dit « After G12, `design/` is the only specification, and `SPEC.md` is removed. » OD-18 fixe un ordre : migrer d'abord les citations du code, puis supprimer `SPEC.md`.
Options :
  a) « After G12, once the code cites `design/`'s identifiers instead of `SPEC.md`'s sections, `design/` is the only specification and `SPEC.md` is removed. » — *recommandé : c'est l'ordre d'OD-18*
  b) Garder le texte validé
Si vous ne tranchez pas maintenant : je garde le texte validé.

**Q1.31 — C-10 : l'humain reste-t-il le point de contrôle par un geste à chaque fonctionnalité, ou par des règles posées d'avance ?** · impact : élevé · bloque : C-10, la contradiction n° 14
**Réponse du décideur (2026-11-29)** : a) — C-10 est réécrite dans ce sens, et la politique de risque est OD-27.
Contexte : avec Q1.28 a), nunki fusionne sans geste du décideur. La partie de C-10 sur les agents tient, puisque nunki n'est pas un agent. Mais trois textes font de la fusion un geste humain :
- SRC-1 § 3.1.1 (« le merge est humain ») ;
- SRC-3 § 8 (« `nunki push` does, on an explicit human argument ») ;
- C-10 (« L'humain reste le point de contrôle »).

Et il reste un trou : sans intervention, qui accepte un risque au-dessus de `LOW` (SRC-1 § 4.5) ?
Options :
  a) Des règles posées d'avance par le décideur : la spécification validée, le découpage validé, `delivery: merge` déclaré pour le projet, et une politique de risque déclarée. Un risque que cette politique ne couvre pas reste une intervention. C-10 est réécrite dans ce sens ; SRC-3 § 8 change avec la mission qui livrera la fusion, après G12 — *recommandé : c'est la conséquence de Q1.28 a), et le contrôle reste humain, sans geste à chaque fonctionnalité*
  b) Un geste à chaque fonctionnalité : cela revient à revoir Q1.28, et la cible s'arrête à la pull request
Si vous ne tranchez pas maintenant : j'ouvre une OD rattachée à G1, et C-10 reste écrite comme dans l'existant, en contradiction marquée avec la cible.

**Q1.32 — Quand traiter l'intégrité du verdict (OD-17) ?** · impact : élevé · bloque : R-4 ; le gel strict (C-15) ; ne bloque pas G1
**Réponse du décideur (2026-11-29)** : c) — prouver d'abord par exécution ; puis, si le risque est confirmé, une mission de sécurité avant G12.
Contexte : avec Q1.27 a) et Q1.28 a), l'intégrité du verdict devient le garde principal avant une fusion par nunki. Elle n'est pas encore prouvée par exécution (R-4).
Options :
  a) Attendre la phase 9 et G12, sous le gel strict
  b) Une exception au gel : une mission de sécurité maintenant
  c) Prouver d'abord par exécution, sans changer le comportement, ce qui tient dans le gel. Puis, si le risque est confirmé, faire b) — *recommandé : SRC-3 § 4, « Prove by executing »*
Si vous ne tranchez pas maintenant : a).

**Q1.33 — Resserrer la formulation déjà publiée ?** · impact : moyen · bloque : la PR de G1 (relecture de la PR, B1)
**Réponse du décideur (2026-11-29)** : a).
Contexte : la relecture de la pull request de G1 a trouvé que, prise dans son ensemble, la formulation en disait plus que l'exigence que demande Q1.29 a). La branche est publique.
Options :
  a) Resserrer les passages dans un nouveau commit de la même pull request, sans réécrire l'historique ; le commit déjà publié y reste — *recommandé : une autre pull request ne retirerait pas ce commit*
  b) Fermer la pull request et en ouvrir une autre

**Q1.34 — La vision et C-10 face à la fusion par nunki** · impact : élevé · bloque : l'item ★ « vision approuvée » de G1 ; C-10 ; le périmètre (relecture de la PR, M3 et M4)
**Réponse du décideur (2026-11-29)** : a).
Contexte : la vision disait « garde toutes les garanties de l'existant », alors que « le merge est humain » en était une (SRC-1 § 3.1.1) et que la cible la remplace (Q1.28 a). C-10 citait `delivery: merge`, un nom de solution venu de SRC-2. Et le périmètre ne nommait pas la livraison jusqu'à la fusion.
Options :
  a) La vision dit « garde les garanties de l'existant sur les agents » ; C-10 dit « la livraison jusqu'à la fusion, déclarée pour le projet », sans nom de clé ; le périmètre gagne « livrer jusqu'à la fusion sans geste du décideur, sous des règles posées d'avance ». La vision change, et G1 est à revalider — *recommandé*
  b) Garder le texte tel quel

**Q1.35 — Les équivalences, sous la politique du décideur ?** · impact : moyen · bloque : C-10, OD-27, BO-1 (relecture de la PR, M6)
**Réponse du décideur (2026-11-29)** : a).
Contexte : un mutant survit, et quelqu'un doit le déclarer équivalent (SRC-1 § 4.4). Q1.31 a) couvre les risques, pas ce geste-là, qui compterait pour une intervention à chaque fonctionnalité.
Options :
  a) OD-27 couvre ce que nunki peut trancher au nom du décideur : les risques au-dessus de `LOW` et les équivalences ; un cas que ses règles ne couvrent pas lui revient — *recommandé*
  b) Une décision ouverte à part pour les équivalences

**Q1.36 — Les propositions de l'orchestrateur restées dans un livrable validé** · impact : faible · bloque : G1 (relecture de la PR, M8)
**Réponse du décideur (2026-11-29)** : a).
Contexte : la formulation de BO-7, les indicateurs de BO-8 et de BO-11, et les probabilités et impacts des risques étaient marqués *proposition IA* dans un livrable validé, sans décision ouverte.
Options :
  a) G1 les approuve : leurs marques sont retirées, et ils restent révisables à chaque gate — *recommandé*
  b) Une décision ouverte pour chacun, à trancher en phase 3

**Q1.37 — Trois trous dans `AGENTS.md`** · impact : moyen · bloque : R-1, R-2 (relecture de la PR, M10)
**Réponse du décideur (2026-11-29)** : a).
Contexte : rien ne disait ce qui fait foi entre G12 et la migration des citations ; le gel n'y figurait pas ; et rien n'interdisait de changer `design/` hors d'une session de conception.
Options :
  a) Trois phrases au § 1 : « Until the code cites `design/`'s identifiers, a migration that follows gate G12, `SPEC.md` stays the reference for the code. » ; « Until G12, no change alters the behaviour `SPEC.md` describes, except small fixes and a security fix the owner has approved. » ; « `design/` changes only in a design session the owner leads. » Et le § 9 dit « anything that changes `SPEC.md` or `design/` » — *recommandé*
  b) Garder le texte validé

## 5. Registre des décisions ouvertes (`OD-n`)

OD-1 à OD-16 reprennent les points P1 à P16 relevés par le HQ (Headquarters, le poste de commandement) : P1 à P13 dans un document de travail privé, « Flux de mission nunki » (établi le 2026-11-25 sur SRC-1 et le code au commit `7cf2744`, revu le 2026-11-27) ; P14 et P15 en session, le 2026-11-26 ; P16 dans SRC-2 (section « État »). Ce document de travail n'est pas déclaré comme source : il est privé, et chaque point est repris ici en entier. Les points ne sont tranchés ni ici ni en silence : ils seront discutés avec le décideur (décideur, 2026-11-28, Q1.4).

**La cible expérimentale de BO-1 est gardée, et la fusion par nunki en fait
partie** (décideur, 2026-11-29, Q1.28 a) : OD-5, OD-8, OD-15 (échéance :
phase 6) et OD-17 (phase 9) sont à trancher avant toute fusion par nunki. La
manière dont nunki fusionnera reste la proposition de SRC-2, à revalider en
phase 2 (Q1.6). *Proposition IA* de l'orchestrateur (2026-11-29) : la phase
2 aura aussi à trancher OD-1, OD-3, OD-6 et OD-14 ; sans elles,
l'acceptation d'un risque au-dessus de `LOW` et l'arbitrage des
équivalences resteraient des interventions pour chaque fonctionnalité
(`01-scoping.md` § 3 ; OD-26 ; Q1.31). OD-27 les couvre par une politique
que le décideur déclare d'avance (Q1.35 a).

| Id | Question | Options | Recommandation | Bloque | Responsable | Échéance | Statut | Résolution |
|---|---|---|---|---|---|---|---|---|
| OD-1 | (P1) Quand une livraison automatique publie sans relecture du HQ, qu'est-ce qui remplace la lecture de `PR.md` sur laquelle SRC-1 § 4.5 fait reposer une limite de sécurité ? | a) le relecteur lit `PR.md` avant toute publication automatique ; b) une mission dont un constat est accepté sans être corrigé s'arrête avant de publier | a, et b tant que a n'est pas écrit | livraison automatique | décideur | Phase 2 | Ouverte | |
| OD-2 | (P2) `notify` ne couvre pas tous les arrêts : la liste de SRC-2 en oublie qui existent déjà (décision attendue, services non approuvés, retenues, campagne incomplète, moniteur arrêté, rapport non bloquant en attente). | a) une liste fermée ; b) lancer `notify` partout où `mission wait` rend la main pour quelqu'un, et distinguer l'attente de la fenêtre du compte d'une retenue | b | `notify` | décideur | Phase 2 | Ouverte | |
| OD-3 | (P3) En mode autonome, qui renvoie au codeur sur `DEVIATIONS` ou `FINDINGS` ? | a) toujours s'arrêter ; b) renvoyer seul quand le niveau dit que le rapport bloque, s'arrêter sinon | b | livraison automatique | décideur | Phase 2 | Ouverte | |
| OD-4 | (P4) Une mission d'un plan doit-elle partir de `origin/<base>` et vérifier que la fusion de chaque dépendance en est un ancêtre (lié à l'issue #203) ? | a) oui, au lancement ; b) laisser la base locale | a | plan et parallèle | décideur | Phase 2 | Ouverte | |
| OD-5 | (P5) Après une mise à jour de la branche par la forge, quelle preuve tient sur le commit fusionné ? | a) un check requis de la CI (Continuous Integration, intégration continue) joue les scénarios ; b) nunki rejoue la porte 9 sur le commit de la forge avant de fusionner | b | `delivery: merge` | décideur | Phase 2 | Ouverte | |
| OD-6 | (P6) Une livraison automatique refusée (proposition d'équivalence en attente, autre refus de `nunki push`) est-elle un arrêt ? Et `AwaitingRuling` passe-t-il au relecteur quand il existe ? | a) tout refus est un arrêt, avec `notify` et la raison ; b) la mission reste `Verified` | a ; la seconde question reste à trancher | livraison automatique | décideur | Phase 2 | Ouverte | |
| OD-7 | (P7) Qui écrit les étapes des scénarios d'acceptation : le codeur, qui n'a pas les services, ou l'intégrateur ? | a) le codeur écrit les scénarios, et leurs étapes sans services ; avec services, les étapes sont au câblage de l'intégrateur | a | porte 9 | décideur | Phase 2 | Ouverte | |
| OD-8 | (P8) Une mission prototype peut-elle aller jusqu'à `merge` sans mutation ni agent de sécurité ? | a) plafonner prototype à `pull_request` ; b) le permettre | a | `delivery: merge` | décideur | Phase 2 | Ouverte | |
| OD-9 | (P9) Les tours du relecteur ne sont pas bornés, et rien ne dit quel rapport bloque. | a) la règle de la sécurité : des tours par niveau, puis seuls les écarts HIGH renvoient | a | relecteur | décideur | Phase 2 | Ouverte | |
| OD-10 | (P10) La borne des volets : SRC-1 § 4.5 se lit comme un arrêt au troisième rouge ; le code rend la mission au quatrième. | a) écrire ce que fait le code (« au quatrième rouge, les quatre causes côte à côte ») ; b) changer le code | a | — | décideur | Phase 2 | Ouverte | |
| OD-11 | (P11) Un volet qui ne change que des tests rejoue tout le cycle (portes, intégrateur, sécurité). | a) étendre la règle de l'ancêtre aux autres rôles quand le volet ne touche que la zone de tests, après mesure | a, mesuré d'abord | coût | décideur | Phase 3 | Ouverte | |
| OD-12 | (P12) Un plan n'a ni plafond de temps ni plafond de jetons à lui. | a) un `max_work_hours` de plan, vérifié avant chaque lancement | a | plan et parallèle | décideur | Phase 2 | Ouverte | |
| OD-13 | (P13) Où se joue la porte 8 : trois formulations pour une même règle (SRC-1 § 4.4, son schéma du § 4.5, SRC-2). | a) aligner sur SRC-1 § 4.4 : à chaque run et à la fin | a | — | décideur | Phase 2 | Ouverte | |
| OD-14 | (P14) Une fois les tours de sécurité épuisés, un volet peut changer du code que l'agent de sécurité ne verra jamais ; en mode autonome, personne ne lit le signal de `nunki push`. | à proposer | — | livraison automatique | décideur | Phase 2 | Ouverte | |
| OD-15 | (P15) Le conteneur d'un agent reste levé après son run, jusqu'au lancement suivant ; c'est l'origine du constat de `rebuild-while-live`. | a) l'arrêter en fin de run ; b) le garder | à proposer en phase 6 | `delivery: merge` | décideur | Phase 6 | Ouverte | |
| OD-16 | (P16) SRC-2 dit qu'un projet existant suit la phase 13 du guide, qui suppose un `design/` complet. Un projet existant sans `design/` passe d'abord par la transposition (principes § 16). | a) l'écrire ainsi | a | — | décideur | Phase 2 | Ouverte | |
| OD-17 | Garantir que le verdict que l'hôte lit est celui que l'agent a rendu, prouvé par exécution, avant toute fusion par nunki. *Révisée le 2026-11-29* : formulée en exigence (Q1.29 a) | à proposer après la preuve par exécution (Q1.32 c) | — | toute fusion par nunki (Q1.28 a) ; R-4 | décideur | Phase 9 pour la décision écrite ; la preuve par exécution avant G12 (Q1.32 c) | Ouverte | |
| OD-18 | Le code cite `SPEC 4.x` dans ses commentaires ; le guide demande d'y citer les identifiants (`BR-n`, principes § 8.2). Quand migrer ces citations, par une mission nunki, et quand retirer `SPEC.md` ? | a) à la phase 12, une mission qui migre les citations, puis `SPEC.md` archivé ; b) garder `SPEC.md` à côté de `design/` | a | retrait de SRC-1 | décideur | Phase 12 | Tranchée | a) (décideur, 2026-11-29) : à G12, une mission migre les citations `SPEC 4.x` du code vers les identifiants de `design/`, puis `SPEC.md` est supprimé ; l'historique git le garde. |
| OD-19 | Les cibles et les échéances des objectifs métier BO-7, BO-8, BO-9, BO-10 (son échéance) et BO-11 : aucune source n'en donne (`01-scoping.md` § 3). *Révisée le 2026-11-28* : BO-2, BO-3, BO-5 et BO-6 sont abandonnés. *Révisée le 2026-11-29* : BO-1 a sa cible expérimentale (OD-26), BO-10 sa cible (Q1.24), BO-11 est ajouté ; le décideur demande de mesurer d'abord, et n'impose aucune échéance (Q1.7, Q1.18). *Révisée le 2026-11-29, après la relecture critique* : BO-8 et BO-11 mesurent un effet, et BO-10 reçoit son échéance par cette OD | a) une cible et une échéance par BO ; b) « mesurer d'abord » pour un BO (OD-20) ; c) retirer un BO | b, puis a après la mesure (Q1.7) | BO-7, BO-8, BO-9, BO-10, BO-11 | décideur | Phase 3 | Ouverte | |
| OD-20 | Les valeurs de départ à mesurer. *Révisée le 2026-11-29* : elles se mesurent par fonctionnalité, un `UC-n` (Q1.7). Pour BO-1 : le délai d'une fonctionnalité de sa spécification validée à sa fusion, les interventions du décideur, l'attente cumulée et le débit par jour, puis, pour en voir les causes, les heures de travail de l'outil et la part des missions au-delà de la borne des retours au codeur. Pour BO-9 : les lignes que le décideur relit par fonctionnalité, et la taille de chaque mission. Puis BO-4, BO-7, BO-8 (écarts à la spécification après la fusion) et BO-11 (missions refusées pour une spécification invalide, retours dus à la spécification). Et la part de la durée qui revient à la taille des missions, et celle qui revient à l'attente (H-8). Les mesures par mission (77 % rapportés par SRC-2, 42 % selon SRC-1 § 7) ne sont plus qu'un contexte. *Révisée le 2026-11-28* | a) mesurer sur les missions archivées (50 missions, SRC-1 § 4.5 ; 662 runs, SRC-1 § 7) ; b) mesurer sur les prochaines missions | a, puis b pour ce que les archives ne portent pas. Les missions archivées n'ont pas de `UC-n` : comment les compter en fonctionnalités est à fixer avec la mesure | BO-1, BO-4, BO-7, BO-8, BO-9, BO-11 ; H-8 | décideur ; mesure par le HQ | Phase 3 | Ouverte | |
| OD-21 | Le critère d'ouverture d'un quatrième rôle, adversaire dédié aux tests. SRC-1 § 2 dit « régulièrement » et « reste haut », sans valeur | a) une fréquence de défauts trouvés par l'intégrateur ou la sécurité qu'un test unitaire aurait dû attraper, et un taux de survivants, tous deux [seuil à fixer] ; b) garder un critère qualitatif | a | point 5 de « Plus tard » (`01-scoping.md` § 4) | décideur | Phase 3 | Ouverte | |
| OD-22 | Deux collisions de nom dans les sources. « Acceptation » a quatre sens : l'étape de Humble et Farley (SRC-1 § 2), la porte 9 (SRC-2 § 4.2), le critère `AC-n`, l'acceptation d'un risque (`mission accept`, SRC-1 § 4.5). « Relecteur » en a deux : les relecteurs que le HQ lance à la demande (SRC-1 § 2), et le rôle bloquant de SRC-2 « En bref » 4 | a) un terme par sens, fixé au glossaire en phase 4 | a | `glossary.md` | décideur | Phase 4 | Ouverte | |
| OD-23 | Le code nomme « volet » en français (`max_volets`, `VoletsExhausted`), contre la règle d'or 13 et `AGENTS.md` § 2 du dépôt | a) un nom anglais choisi en phase 4, et migré par une mission ; b) garder « volet » comme terme du domaine, tel quel | à proposer en phase 4 | `glossary.md` | décideur | Phase 4 | Ouverte | |
| OD-24 | Ce qu'est une « tâche », celle que produit le découpage d'une mission (décideur, 2026-11-22, axe 2) : une petite mission, ou un lot d'une mission ? SRC-2 propose une mission par élément de backlog INVEST (Independent, Negotiable, Valuable, Estimable, Small, Testable), dont les lots seraient les critères | a) une tâche est une petite mission, avec son cadre, sa branche et sa pull request ; b) une tâche est un lot d'une mission ; c) les deux niveaux, nommés différemment | à proposer en phase 2, après Q1.22 | BO-9 (son indicateur), le point 15 du périmètre, le terme « Tâche » du glossaire | décideur | Phase 2 | Ouverte | |
| OD-25 | Le contrat de spec : le format déterministe des livrables du guide, que nunki lit et valide (identifiants, statuts, liens, critères `AC-n` en Gherkin exécutables, validateur), et sa version. Défini dans le dépôt du guide, nunki en étant le premier consommateur (décideur, 2026-11-29, Q1.25). | Où il est défini est tranché : dans le dépôt du guide, avant la phase 2 (Q1.25 a). Reste son contenu : a) le minimum ci-contre, versionné, nunki refusant une spécification d'une version qu'il ne connaît pas ; b) un contenu plus large dès la première version (exemples des règles, traçabilité complète) | a, puis élargir version par version | phase 2 et suivantes ; BO et périmètre du contrat | décideur | avant la phase 2 | Ouverte | |
| OD-26 | *Révisée le 2026-11-29* (Q1.27 a) : elle fixe aussi la cible du délai d'une fonctionnalité, [seuil à fixer], et le débit se compte sur les `UC-n` tels que G2 les valide. *Révisée le 2026-11-29*, après la relecture de la PR de G1 : elle fixe aussi l'échéance de BO-1, ce que compte « par jour » dans le débit, et comment se compte une évolution faite par la phase 13 du guide, qui n'a pas de G2. La confirmation, après la mesure (OD-20), de la cible expérimentale de BO-1 : 2 à 3 fonctionnalités par jour, sans intervention du décideur hors incident technique (décideur, 2026-11-29, Q1.7). Et le point de départ du délai d'une fonctionnalité, puisque le décideur valide aussi le plan qui sort du découpage (Q1.22). *Proposition IA* : la validation de la spécification et celle du découpage sont deux gestes en amont, et non des interventions ; le délai part de la seconde | a) confirmer la cible et la *proposition IA* ; b) réviser la cible au vu de la mesure ; c) faire partir le délai de la spécification validée, la validation du découpage comptant alors comme une intervention | mesurer, puis trancher | BO-1 ; avant toute fusion par nunki, OD-5, OD-8, OD-15 et OD-17 (Q1.28 a) ; en phase 2, OD-1, OD-3, OD-6 et OD-14 (*proposition IA*) | décideur | Phase 3 | Ouverte | |
| OD-27 | La politique de risque que le décideur déclare d'avance : ce que nunki peut trancher en son nom, c'est-à-dire accepter un risque au-dessus de `LOW` et déclarer une équivalence, et comment elle se déclare (Q1.31 a). *Révisée le 2026-11-29* : elle couvre aussi les équivalences (Q1.35 a) | à proposer | — | BO-1, C-10. Elle ne bloque pas une fusion par nunki : sans politique, chaque risque au-dessus de `LOW` et chaque équivalence sont une intervention | décideur | Phase 2 ; phase 9 pour le volet sécurité | Ouverte | |
| OD-28 | (Q1.13 ; contradiction n° 5 de `01-scoping.md` § 10) Une mission `prototype` qui expose une surface. SRC-1 § 2 impose `security: agent` dès qu'une mission a une surface exposée, et sa ligne `rigor` fait d'un `prototype` la forme code seul | a) l'obligation l'emporte : une mission qui expose une surface ne peut pas être `prototype`, et le cadrage le refuse en donnant la raison ; b) le niveau l'emporte : un prototype peut exposer une surface sans agent sécurité, et il le dit | a | les règles de forme | décideur | Phase 2 | Ouverte | |
| OD-29 | (Q1.14 ; contradiction n° 6 de `01-scoping.md` § 10) Ce qu'un HQ en environnement interactif voit du home du projet. L'exigence : aucun conteneur ne monte le jeton du projet (SRC-1 § 4.2, `nunki push`). Le tableau des montages de SRC-1 § 4.1 donne pourtant tout le home au profil interactif | a) la règle « jamais monté » l'emporte : un HQ en environnement interactif ne voit pas les jetons ; b) l'exception du HQ s'étend à tout le home, et la règle générale le dit | a | la phase 9 | décideur | Phase 9 | Ouverte | |

## 6. Registre des hypothèses (`H-n`)

| Id | Hypothèse | Source | Vérification prévue (comment, quand) | Statut |
|---|---|---|---|---|
| H-1 | Les décisions de SRC-2 sont dans le périmètre de la version cible. Elles l'emportent sur SRC-1 pour les passages que SRC-2 § 1 liste | SRC-2 § 1 ; § 2 de ce fichier, où SRC-2 alimente les phases 1, 2, 3, 6 et 12 | Q1.6, avant G1 | Infirmée (décideur, 2026-11-28 : SRC-2 n'est pas une source de vérité, et ses décisions sont des propositions à revalider en phase 2) |
| H-2 | Les outils BDD (Behavior-Driven Development) des trois stacks écrivent tous un rapport au format JSON (JavaScript Object Notation) de Cucumber, qui marque `undefined` une étape non définie. Ces outils sont `pytest-bdd`, la crate `cucumber`, `@cucumber/cucumber` et `playwright-bdd` | SRC-2 § 3 ; § 5 | Par exécution des quatre outils, avant la phase 7, si la proposition de SRC-2 (porte d'acceptation) est retenue en phase 2 | À vérifier |
| H-3 | Une mise à jour de branche par l'API (Application Programming Interface) de GitHub, `PUT /pulls/{n}/update-branch`, relance les workflows `pull_request`. Et l'API des checks distingue un workflow qui n'a pas encore démarré | SRC-2 § 5 | Par exécution, avant la phase 7 et avant `delivery: merge`, si la proposition de SRC-2 (file de fusion) est retenue en phase 2 | À vérifier |
| H-4 | Le champ `permissions.push` que GitHub rend pour le dépôt suffit à dire qu'un jeton à portée fine peut fusionner | SRC-2 § 4.3 ; § 5 | Par exécution, en phase 9, si la proposition de SRC-2 (fusion par nunki) est retenue en phase 2 | À vérifier |
| H-5 | Le décideur est aujourd'hui le seul humain qui se sert de nunki | Les sources ne décrivent qu'un propriétaire. SRC-1 § 4.3 prévoit « dès qu'ils sont deux » | Q1.8, en phase 1 | Infirmée (décideur, 2026-11-29, Q1.8 c : aussi des développeurs extérieurs, qui installent les versions publiées) |
| H-6 | Un cycle complet au pire cas dure « une journée » sur un projet moyen | SRC-1 § 7. C'est une estimation, que la source ne présente pas comme une mesure | Mesure sur les missions archivées (OD-20), en phase 3 | À vérifier |
| H-7 | Les homes et les états qu'écrivent nunki 0.2.0 et les versions construites depuis sur `dev` doivent rester lisibles par la version cible, sans migration | SRC-1 § 4.4 et § 4.5 traitent souvent le cas d'« un état écrit par un `nunki` plus ancien » | Question au décideur en phase 8 (données) | À vérifier |
| H-8 | La taille des missions est une cause principale de leur durée. L'attente de l'humain en est une autre : 42 % de l'horloge sur sept missions (SRC-1 § 7), et 77 % sur une mission rejouée (mesure rapportée par SRC-2) | décideur, 2026-11-22 : le découpage est « un des points les plus importants qui fait qu'une mission est trop longue » | Mesure sur les missions archivées : séparer le travail de l'attente, et rapporter la durée de travail à la taille de la mission (lots, lignes changées) (OD-20), en phase 3 | À vérifier |
| H-9 | La description de swarm-forge tient : six rôles (un spécificateur, un codeur en TDD (Test-Driven Development) strict, un nettoyeur, un architecte, un durcisseur, une assurance qualité par l'interface), une constitution commune, et des mesures outillées (mutation, score CRAP (Change Risk Anti-Patterns) au plus 6, doublons) | Lecture du dépôt public par le HQ (l'orchestrateur), le 2026-11-22, en session ; commit non noté (relecture critique, 2026-11-29) | Relire le dépôt, cloné en lecture seule à un commit noté (principes § 16.1.4), avant la phase 2 | À vérifier |

## 7. Registre des risques (`R-n`)

Les probabilités et les impacts sont approuvés à G1 (décideur, 2026-11-29,
Q1.36 a), et révisables à chaque gate. Seule la probabilité de R-4 reste à
confirmer par exécution (Q1.32 c).

| Id | Risque | Type (projet, technique, dette) | Probabilité | Impact | Réponse (éviter, réduire, transférer, accepter) | Action | Incrément | Statut |
|---|---|---|---|---|---|---|---|---|
| R-1 | Deux autorités pendant la transition : un agent codeur prend une phase validée de `design/`, qui décrit la cible, pour la référence du code, ou l'inverse. *Révisé le 2026-11-29* : `SPEC.md` reste la référence du code jusqu'à G12, et `design/` décrit la cible. | projet | Moyenne | Élevé | réduire | une note de transition au § 1 de `AGENTS.md`, dans la PR (pull request, demande de fusion) de G1 ; `SPEC.md` gelé jusqu'à G12 | — | Ouvert |
| R-2 | Un agent réécrit `design/`, la spécification contre laquelle on le juge. | technique | Basse | Élevé | éviter | `design/**` et `design.config.yaml` ajoutés à `protected_paths.refuse` du `nunki.yaml` du projet dès que `design/` arrive sur `dev` (décideur, 2026-11-28, Q1.5) | — | Ouvert |
| R-3 | La transposition, longue (12 gates), retient les missions qui changeraient la spécification, dont la livraison automatique. | projet | Haute | Moyen | accepter | décidé par le décideur le 2026-11-26 : la transposition passe avant `delivery` | — | Ouvert |
| R-4 | Le verdict que l'hôte lit pourrait ne pas être celui que l'agent a rendu. Avec une fusion par nunki, un jugement faussé mènerait à une fusion (OD-17). *Révisé le 2026-11-29* : formulé en exigence (Q1.29 a, Q1.33 a) | technique | Moyenne (*proposition IA*, à confirmer par exécution : Q1.32 c) | Élevé | éviter | l'exigence : le verdict que l'hôte lit est celui que l'agent a rendu, et rien d'autre ne peut l'écrire ni le changer ; c'est prouvé par exécution avant G12 et avant toute fusion par nunki (OD-17) | — | Ouvert |
| R-5 | Des missions en parallèle et la session HQ saturent les fenêtres de l'abonnement (SRC-1 § 7 ; SRC-2 § 4.5) | projet | Haute (SRC-1 § 7 dit que « plusieurs slots en parallèle la saturent ») | Moyen | réduire | des seuils par compte (SRC-2 « Nouveau dans ce brouillon » 8) et des plafonds par mission (SRC-1 § 7). *Révisé le 2026-11-28* : BO-5 et BO-6 sont abandonnés, et c'est BO-1 qu'il faut cibler en tenant compte de ce risque | — | Ouvert |
| R-6 | L'éditeur du harnais change son outil ou ses conditions, et les missions s'arrêtent. Par exemple : un mode par défaut qui ignore le jeton d'abonnement, le classifieur, les fenêtres (SRC-1 § 4.3) | technique | Moyenne | Élevé | réduire | un adaptateur jetable, testé contre la version installée du harnais (SRC-1 § 4.3), puis un second adaptateur (point 1 de « Plus tard ») | — | Ouvert |
| R-7 | La révocation du jeton du harnais arrête tous les slots d'un coup (SRC-1 § 7) | technique | Basse | Moyen | accepter | le geste annuel (C-3) est écrit, et une panne d'authentification va tout de suite à l'humain (SRC-1 § 4.3) | — | Ouvert |
| R-8 | L'agnosticité au harnais n'est pas prouvée tant qu'un seul adaptateur existe. SRC-1 § 4.3 : « le second est ce qui prouvera que la frontière tient » | dette | Moyenne | Moyen | accepter | point 1 de « Plus tard ». C-8 et C-9 sont relus à chaque ADR qui touche la frontière | — | Ouvert |
| R-9 | Les portes reposent sur des comportements d'outils tiers qui ne sont pas des interfaces et peuvent changer sans prévenir : une fonction interne de `mutmut`, le statut de Stryker qui « ne dit rien », la disposition d'une base d'avis (SRC-1 § 4.2, § 4.4) | technique | Moyenne | Moyen | réduire | des outils épinglés à une version, un échec fermé, et la version de l'outil liée aux comptes (SRC-1 § 4.4) | — | Ouvert |
| R-10 | Si la livraison automatique proposée par SRC-2 est retenue en phase 2, plus personne ne lit ce que l'humain lisait avant de pousser : le texte de la pull request, publié tel quel, et le rendu des services (SRC-1 § 3.2 ; § 4.5, « La limite, écrite » ; SRC-2) | projet | Moyenne | Élevé | réduire | trancher OD-1 et OD-14 en phase 2, avec la proposition de livraison qu'elles concernent ; les décisions à prendre avant toute fusion par nunki sont celles de Q1.28 a) | — | Ouvert |
| R-11 | La dette de mutation et les avis préexistants d'un dépôt ne se résorbent pas d'eux-mêmes : « aucune mission de fonctionnalité ne la forcera » (SRC-1 § 4.4, portes 7 et 8) | dette | Haute (la source le dit comme un fait) | Moyen | accepter | une campagne sur tout le code avant chaque mise en production, puis des missions de durcissement (SRC-1 § 4.4) | — | Ouvert |
| R-12 | Les étapes ajoutées en amont et en aval (l'aide à la spécification, le découpage, l'évaluation) allongent la mission et consomment plus de l'abonnement, au lieu de la raccourcir (décideur, 2026-11-22 ; BO-1) | projet | Moyenne | Élevé (BO-1 est l'objectif de tête) | réduire | mesurer la durée de chaque étape ajoutée avec les indicateurs de BO-1, et proportionner la méthode à la mission (Q1.21) | — | Ouvert |
| R-13 | L'agent d'évaluation (axe 4) rend un vert creux : il juge conforme un code que rien d'exécuté ne prouve. « Le rapport d'un agent n'est jamais la vérité, le livrable l'est » (SRC-1 § 2) | technique | Moyenne | Élevé | réduire | en phase 2, séparer ce qu'une porte déterministe peut prouver de ce que seul un agent juge ; garder le second sous la règle de l'existant | — | Ouvert |
| R-14 | La phase 2 attend le contrat de spec du guide (OD-25) : si sa définition s'allonge, la transposition s'arrête après G1. | projet | Moyenne | Moyen | réduire | session parallèle sur le dépôt du guide, lancée par le décideur le 2026-11-29 | — | Ouvert |
| R-15 | La spécification contre laquelle nunki juge une mission vit dans le dépôt orchestré (le `design/` du projet), et un agent pourrait la réécrire pendant la mission. R-2 ne couvre que le `design/` de nunki lui-même (relecture critique, 2026-11-29) | technique | Moyenne | Élevé (un juge que le jugé réécrit ne juge plus) | éviter | en phase 2 : protéger la spécification de chaque projet comme un chemin refusé (SRC-1 § 3.1.4), et faire juger la mission sur la spécification figée et validée au lancement, non sur celle de l'arbre (BO-11, OD-25) | — | Ouvert |

## 8. Journal

| Date | Phase | Événement |
|---|---|---|
| 2026-11-26 | — | Décision du décideur : `SPEC.md` passe au format du guide avant la livraison automatique, par transposition (principes § 16, mode Proposition). Livrables en français (`language: fr`), profil Produit. |
| 2026-11-28 | 1 | Initialisation de la conception sur la branche `docs/design`, depuis `f97749a`. Réglages tranchés par le décideur (Q1.1 à Q1.5, réponses « 1a 2a 3a 4a 5a ») : un commit et une PR vers `dev` à chaque gate, poussés avec le jeton du projet, avec son accord durable pour commiter `design/` à chaque gate ; `SPEC.md` gelé jusqu'à G12, une note de transition au § 1 de `AGENTS.md` et l'exception de langue au § 2, au texte soumis avant la PR de G1 ; SRC-2 déclarée ; P1 à P16 ouverts en OD-1 à OD-16 ; `design/` protégé dès son arrivée sur `dev`. |
| 2026-11-28 | 1 | Temps 3 (Proposer), fait par l'analyste métier, qui a lu SRC-1 et SRC-2 en entier. Écrits : `01-scoping.md` v0.1, au statut Brouillon (11 SH, 7 BO, 15 C, 15 éléments dans le périmètre, 15 hors périmètre et 10 pour plus tard, 11 contradictions au § 10) ; `glossary.md` amorcé (77 termes, 5 acronymes) ; `traceability.md` § 6. Ouverts : H-1 à H-7, R-4 à R-11, OD-19 à OD-23. En attente : Q1.6 à Q1.20, le premier lot étant Q1.6 à Q1.10. Hypothèse de travail du brouillon : SRC-2 est dans le périmètre (H-1). |
| 2026-11-28 | 1 | Q1.11 et Q1.12 tranchées sans être posées, par des décisions du décideur déjà prises (2026-11-26 et 2026-09-09) : le jeton du projet seul ; l'abonnement seul, sans clé d'API. Premier lot posé : Q1.6 à Q1.10. |
| 2026-11-28 | 1 | Q1.6, reformulée, tranchée par le décideur (« a ») : `design/` décrit le nunki amélioré. SRC-1 est l'existant, gardé par défaut et modifiable à toute gate. SRC-2 n'est pas une source de vérité : ses décisions sont des propositions à revalider en phase 2. Les objectifs et le périmètre viennent des cinq axes du décideur (2026-11-22). H-1 infirmée. Brouillon repris par l'analyste métier dans `01-scoping.md` : vision réécrite ; BO-1 révisé en objectif de tête, la durée d'une mission ; BO-2, BO-3, BO-5 et BO-6 abandonnés ; BO-8 à BO-10 ajoutés, BO-10 atteint ; périmètre organisé en existant, axes 1 à 5 et propositions hors axes ; contradictions de SRC-1 contre SRC-2 traitées comme « l'existant contre une proposition ». Ouverts : H-8, R-12, R-13, OD-24. Révisées : OD-19, OD-20. Questions : Q1.10, Q1.19 et Q1.20 caduques ; Q1.7 réécrite ; Q1.21 à Q1.24 ajoutées. Le lot suivant est Q1.22, Q1.21, Q1.7, Q1.9, Q1.8. |
| 2026-11-29 | 1 | Réponses du décideur : Q1.21 a) (le guide), Q1.8 c) (aussi des développeurs extérieurs), Q1.9 a) (aucune obligation légale de plus). Q1.22 et Q1.7 en discussion. |
| 2026-11-29 | 1 | Q1.25 tranchée (a) : le contrat de spec (format déterministe que nunki valide) entre aux objectifs et au périmètre de nunki, et sera défini dans le dépôt du guide avant la phase 2 (OD-25, R-14). Le décideur lance la mise à niveau du guide dans une session parallèle. |
| 2026-11-29 | 1 | Q1.22 tranchée (a) : l'aide à la rédaction et le découpage sont deux capacités distinctes ; leur lieu est renvoyé à la phase 6. Q1.7 et le texte de la note de `AGENTS.md` en discussion. |
| 2026-11-29 | 1 | Q1.7 tranchée : fonctionnalité = `UC-n` ; lignes relues et taille de mission ; mesurer d'abord, cible expérimentale de 2 à 3 fonctionnalités par jour sans intervention du décideur hors incident technique. |
| 2026-11-29 | 1 | Décisions du décideur : OD-18 tranchée (a, `SPEC.md` supprimé à G12 après la migration des citations) ; gel strict jusqu'à G12 — aucune mission ne change le comportement que décrit `SPEC.md`, hormis les petites corrections ; texte de `AGENTS.md` validé, à appliquer dans la PR de G1 — § 1 : « It is written in French, by choice, as is `design/`. » puis « **`SPEC.md` is being replaced by `design/`.** Until `design/STATE.md` records gate G12, `SPEC.md` stays the reference for the code, and `design/` is the specification being written, not yet a reference for a change. After G12, `design/` is the only specification, and `SPEC.md` is removed. » (phrase remplacée le 2026-11-29 par Q1.30 a : « After G12, once the code cites `design/`'s identifiers instead of `SPEC.md`'s sections, `design/` is the only specification and `SPEC.md` is removed. ») ; § 2 : « The exceptions, all deliberate: `SPEC.md`; `design/`, the specification in the design guide's format (`language: fr` in `design.config.yaml`), whose identifiers, names meant for code and acceptance criteria (Gherkin) stay in English; and the HQ files […] ». Q1.13 à Q1.16 renvoyées à leurs phases. |
| 2026-11-29 | 1 | Réponses du décideur : Q1.17 a) (SRC-3 déclaré), Q1.18 a), Q1.23 a) (trois rôles, des portes plutôt que des rôles là où une mesure vérifie), Q1.24 b) et c) (stack TypeScript sans Next.js ; changer de version épinglée sans bloquer les autres slots). |
| 2026-11-29 | 1 | Réponses reportées par l'analyste métier dans `01-scoping.md` v0.1 (Brouillon, daté du 2026-11-29), `glossary.md` et `traceability.md` § 6. Objectifs : BO-1 (le délai d'une fonctionnalité, avec la cible expérimentale), BO-9 et BO-10 révisés ; BO-11 (le contrat de spec) ajouté. Périmètre : axes 1 à 5 mis à jour, point 19 (le contrat de spec), point 13 hors périmètre ; une stack TypeScript sans Next.js entre dans la version cible. Parties prenantes : SH-4, SH-5 et SH-11 révisés, et le contexte d'usage de SH-11 ajouté. Contraintes : citations de SRC-3 ; C-15 (le gel strict), C-16 (le format défini dans le guide) et C-17 (budget, délai, équipe). Glossaire : 4 termes ajoutés (« Fonctionnalité », « Intervention », « Incident technique », « Contrat de spec »). Registres : H-5 infirmée ; OD-19 et OD-20 révisées ; OD-26 ouverte ; OD-1, OD-3, OD-6 et OD-14 deviennent obligatoires en phase 2. Gate : la liste de G1 est à 9 sur 10, et seule manque l'approbation de la vision, posée par Q1.26. Prochaine étape : le temps 4, Critiquer. |
| 2026-11-29 | 1 | Corrections de la relecture critique, appliquées par l'analyste métier aux quatre fichiers. Vision remplacée par le texte de l'orchestrateur (B1, toujours *proposition IA*, Q1.26). Les passages « obligatoires » sont réécrits comme une *proposition IA* qui ne décide rien en phase 1, avec une seule liste partout : OD-1, OD-3, OD-6, OD-14 ; avant toute fusion par nunki, OD-5, OD-8, OD-15, OD-17 (B3). L'existant est nommé « nunki tel que construit sur `dev` au commit `f97749a` », et BO-10 n'est atteint que sur `dev` (M2). Les options répondues de Q1.21 et Q1.22 sont notées sous les questions, et le découpage n'a plus de lieu fixé (M3). BO-8 et BO-11 mesurent un effet (M5). Contraintes requalifiées en « externe » ou « choisie par le décideur », et C-6 et C-7 scindées en C-18 et C-19 (M6). Diagramme : moteur de conteneurs, fusion sur la forge, découpage ; contexte d'usage de SH-4 (M7). « En parallèle » au point 3 (M8). R-15 ouvert (M9). H-9 ouverte, et swarm-forge cité comme lu par le HQ le 2026-11-22 (M10). L'échéance de BO-10 passe par OD-19 (M12). Mineurs : sigles en tête des quatre fichiers ; exclusions 9, 10 et 15 rétablies au statut *Abandonné*, et numéros d'origine rendus ; lignes de traçabilité ajoutées ; options d'OD-25 ; « Intervention » ne fixe plus le départ du délai ; probabilités de R-1 à R-3 et de R-14 marquées, et réponse de R-14 « réduire » ; SH-3, SH-9 et SH-11 corrigées ; statuts de SRC-2 et de SRC-3 ; C-14 et l'exception de langue ; exclusion 4 fidèle à SRC-1. Note sur les comptes du journal du 2026-11-28 : sa ligne « 15 hors périmètre » reste vraie pour le premier brouillon ; les exclusions 9, 10 et 15 sont depuis *Abandonnées*, et le point de G1 sur le décideur seul (H-5) est infirmé. |
| 2026-11-29 | 1 | Réponses du décideur à Q1.26 a) (vision approuvée), Q1.27 a) (relire avant la fusion est une intervention), Q1.28 a) (la cible est gardée, fusion par nunki comprise ; OD-5, OD-8, OD-15 et OD-17 avant toute fusion par nunki) et Q1.30 a) (note de `AGENTS.md`, appliquée par l'orchestrateur). Q1.29 en discussion. Reportées par l'analyste métier : `01-scoping.md` (vision approuvée ; BO-1 avec le débit sur les `UC-n` de G2 et la cible du délai, [seuil à fixer] (OD-26) ; BO-9 ; SH-1 ; § 3 et § 4 C sans condition ; diagramme ; § 10 n° 13 et n° 14), `glossary.md` (« Intervention »), `traceability.md` (une ligne). Posées : Q1.31 (C-10, bloque G1) et Q1.32 (l'intégrité du verdict, ne bloque pas G1). La liste de G1 est à 10 sur 10. |
| 2026-11-29 | 1 | Réponses du décideur à Q1.29 a) (`design/` nomme l'exigence, jamais le chemin d'attaque), Q1.31 a) (le décideur contrôle par des règles posées d'avance) et Q1.32 c) (prouver d'abord par exécution, puis, si le risque est confirmé, une mission de sécurité avant G12). La formulation a été neutralisée selon Q1.29 a) dans les quatre fichiers, journal et traçabilité compris : R-4, OD-17, SH-10, l'arête du diagramme, la liste des risques, la ligne « SRC-2 « État » » et le contexte de Q1.29. C-10 est réécrite, la contradiction n° 14 est tranchée pour la cible, et OD-27 (la politique de risque) est ouverte. Glossaire : « Politique de risque » ajouté, « Intervention » complété. G1 n'a plus de question bloquante. |
| 2026-11-29 | 1 | G1 validée par le décideur (« je valide G1 »), sans dérogation : liste de contrôle à 10 sur 10, aucune objection bloquante du relecteur non résolue. Le décideur a demandé, avant de valider, si G1 attendait le contrat de spec ; réponse de l'orchestrateur : non, l'ordre est celui de Q1.25 a), et le contrat change la forme des éléments, pas leur sens ; la migration se fera dans une pull request à part, et G1 ne repasse que si elle change le sens d'un élément. `01-scoping.md` passe au statut Validé (1.0). La phase 2 attend la fiche du contrat (OD-25, R-14). |
| 2026-11-29 | 1 | Relecture de la pull request de G1 (#215) par un relecteur indépendant : G1 ne tenait pas telle qu'elle était consignée (un point bloquant, dix majeurs, quatre mineurs). Réponses du décideur : Q1.33 a) à Q1.37 a). Corrections de l'orchestrateur : formulation resserrée selon Q1.29 a) (Q1.33 a) ; vision amendée, C-10 sans nom de clé, point 20 du périmètre (Q1.34 a) ; OD-27, C-10, BO-1, § 3 et le glossaire étendus aux équivalences (Q1.35 a) ; marques retirées de BO-7, des indicateurs de BO-8 et de BO-11 et des probabilités et impacts des risques (Q1.36 a) ; `AGENTS.md` § 1 et § 9 (Q1.37 a, texte à la ligne suivante). Sans question : la probabilité de R-4 ; l'échéance de BO-1, « par jour » et l'évolution par la phase 13 portés par OD-26 ; les missions archivées sans `UC-n` dans OD-20 ; « Agent » au glossaire, dont la session HQ n'est pas un ; Q1.13 et Q1.14 renvoyées en OD-28 et OD-29, Q1.15 et Q1.16 tranchées par défaut (a), comme elles le prévoyaient ; l'exception de sécurité dans C-15 ; R-10 aligné sur Q1.28 a) ; la version lue de SRC-2 et le commit du guide consignés ; des restes de rédaction. Non repris : l'indicateur 1 de BO-9, qui suit le texte de Q1.27 a). La vision ayant changé, G1 est à revalider, et la liste est à 9 sur 10 d'ici là. |
| 2026-11-29 | 1 | Texte de `AGENTS.md` après Q1.37 a). § 1 : « **`SPEC.md` is being replaced by `design/`.** Until `design/STATE.md` records gate G12, `design/` is the specification being written, not yet a reference for a change. Until the code cites `design/`'s identifiers, a migration that follows gate G12, `SPEC.md` stays the reference for the code. Until G12, no change alters the behaviour `SPEC.md` describes, except small fixes and a security fix the owner has approved. `design/` changes only in a design session the owner leads. After G12, once the code cites `design/`'s identifiers instead of `SPEC.md`'s sections, `design/` is the only specification and `SPEC.md` is removed. » § 9 : « anything that changes `SPEC.md` or `design/` ». |
| 2026-11-30 | 1 | G1 revalidée par le décideur (« je valide G1 »), sans dérogation : liste de contrôle à 10 sur 10, la vision amendée (Q1.34 a) approuvée avec elle ; aucune objection bloquante du relecteur non résolue ; un mineur non repris (l'indicateur 1 de BO-9). `01-scoping.md` repasse au statut Validé (1.1). Le contrat de spec est fusionné dans le guide, sur `main` au commit `8c6b2ab` : la migration de `design/` à son format se fera dans une pull request à part, et la phase 2 l'attend. |
| 2026-12-01 | 1 | Migration de `design/` au format du contrat de spec (`spec_format: 1`, guide `8c6b2ab`), de pure forme, dans une pull request à part : ajout de `spec_format: 1` à `design.config.yaml` ; ancres `SH-n`, `BO-n`, `C-n` aux titres des § 2, 3 et 5 ; colonne Statut aux trois registres (Validé partout, Abandonné pour BO-2, BO-3, BO-5 et BO-6) ; OD des plages écrites une par une dans la ligne de G1 ; statut de SRC-2 ouvert par « À transposer » ; matrice de `traceability.md` générée par `--write-matrix`, et son § 5 renommé « Décisions sur les orphelins ». Aucun identifiant renuméroté, aucun sens changé : `01-scoping.md` reste Validé. Le validateur rend 0 constat à `--gate G1`. |
