# Matrice de traçabilité — nunki

<!-- Mise à jour au temps « Consigner » de chaque phase (principes § 12).
     Une cellule vide là où un lien est attendu est un orphelin : le signaler au décideur.
     Dès que le code existe, la colonne « Test réel » peut être générée à partir des
     identifiants cités dans les noms ou étiquettes de tests. -->

**Sigles et préfixes**, développés une fois pour tout le fichier : SRC (Source), SH (Stakeholder), BO (Business Objective), C (Constraint), H (Hypothesis), R (Risk), OD (Open Decision), UC (Use Case), AC (Acceptance Criterion), BR (Business Rule), IR (Interaction Requirement), QS (Quality Scenario), BC (Bounded Context), ADR (Architecture Decision Record), FF (Fitness Function), SLO (Service Level Objective), T (Threat), HQ (Headquarters, le poste de commandement), IA (intelligence artificielle), BDD (Behavior-Driven Development).

## 1. Exigences fonctionnelles

| Objectif (BO) | Cas d'utilisation (UC) | Règle (BR) / exemple | Critère (AC) | Contexte (BC) | Décision (ADR) | Test prévu (type) | Test réel | Incrément |
|---|---|---|---|---|---|---|---|---|

## 2. Exigences d'interaction

| Exigence (IR) | Cas d'utilisation (UC) | Écran (phase 5) | Test prévu | Test réel | Incrément |
|---|---|---|---|---|---|

## 3. Exigences qualité

| Scénario (QS) | Priorité | Origine (BO, C, BR, IR) | ADR | Fonction d'aptitude (FF) | Objectif de service (SLO) | Test prévu | Statut |
|---|---|---|---|---|---|---|---|

## 4. Menaces

| Menace (T) | Mesure | ADR / BR / QS | Vérification | Statut |
|---|---|---|---|---|

## 5. Décisions sur les orphelins

| Date | Élément | Lien manquant | Action |
|---|---|---|---|

## 6. Correspondance des sources

<!-- SRC-1 et SRC-2 ne portent aucun identifiant stable : chaque passage
     transposé est relié ici aux identifiants qu'il a reçus (principes § 16.2.5).
     Une ligne par passage, remplie au temps « Consigner » de chaque phase. -->

Depuis le 2026-11-28 (Q1.6), SRC-1 est **l'existant**, gardé par défaut.
Une ligne de SRC-2 ne donne que des **propositions**, à revalider en phase 2.
Les numéros de périmètre renvoient à `01-scoping.md` § 4. Les points 1 à 13
« dans le périmètre » sont l'existant, les points 14 à 18 sont les axes, le
point 19 est le contrat de spec, le point 20 la livraison jusqu'à la fusion (Q1.34 a), et « hors axes » désigne les propositions
de SRC-2 qui ne relèvent d'aucun axe. Les exclusions gardent les numéros
du premier brouillon ; 9, 10 et 15 sont abandonnées. SRC-3 est l'`AGENTS.md` du dépôt,
déclaré le 2026-11-29 (Q1.17).

| Source et passage | Identifiants attribués | Phase | Remarque |
|---|---|---|---|
| décideur, 2026-11-22 (axes 1 à 5, cités dans `01-scoping.md` § 1) | vision ; BO-1 (révisé), BO-8, BO-9, BO-10 ; périmètre 14 à 18 ; SH-1, SH-3 ; H-8 ; R-12, R-13 ; OD-24 ; glossaire (« Tâche », « Spécification », « Agent d'aide à la spécification », « Découpeur », « Agent d'évaluation ») | 1 | Ils fondent les objectifs et le périmètre de la version cible. Q1.21 à Q1.24 ont été tranchées le 2026-11-29 (ligne suivante) |
| décideur, 2026-11-28 (réponse « a » à Q1.6 reformulée) | ce que décrit `design/` (`01-scoping.md`, en-tête) ; H-1 infirmée ; BO-2, BO-3, BO-5, BO-6 abandonnés ; `01-scoping.md` § 10 | 1 | SRC-1 est l'existant ; SRC-2 ne donne que des propositions |
| décideur, 2026-11-26 (la transposition avant la livraison automatique ; les livrables en français ; le profil Produit) | profil (`01-scoping.md` § 8) ; C-14 ; R-3 | 1 | |
| décideur, 2026-11-28, Q1.1 à Q1.5 (réglages de la transposition) | C-15 (Q1.2, le gel) ; R-1 ; R-2 (Q1.5) ; SRC-2 déclarée ; OD-1 à OD-16 (Q1.4) | 1 | Le détail de chaque réponse est au journal de `STATE.md` |
| relecture critique, 2026-11-29 (points B1, B3, M2 à M12, m1 à m8) | vision (texte de l'orchestrateur, approuvé : Q1.26 a) ; BO-8, BO-10 et BO-11 révisés ; C-6 et C-7 scindées en C-18 et C-19 ; contexte d'usage de SH-4 ; diagramme de contexte (moteur de conteneurs, fusion sur la forge, découpage) ; hors périmètre 4, 9, 10 et 15 ; R-15 ; H-9 | 1 | Corrections du cadrage ; Q1.26 à Q1.30 posées par l'orchestrateur |
| décideur, 2026-11-29, Q1.26, Q1.27, Q1.28 et Q1.30 | vision approuvée (Q1.26 a) ; BO-1 (débit compté sur les `UC-n` de G2, cible du délai liée à OD-26), BO-9 (ce que le décideur choisit de relire), SH-1, glossaire (« Intervention ») (Q1.27 a) ; `01-scoping.md` § 3, § 4 C, § 10 n° 13 et 14, diagramme de contexte (Q1.28 a) ; note de SRC-3 § 1 (Q1.30 a) | 1 | Q1.29 et Q1.31 ont été tranchées ensuite (ligne suivante) |
| décideur, 2026-11-29, Q1.29, Q1.31 et Q1.32 | C-10 réécrite, contradiction n° 14 tranchée pour la cible, OD-27, BO-1, glossaire (« Politique de risque », « Intervention ») (Q1.31 a) ; R-4, OD-17, SH-10, diagramme de contexte, liste des risques, ligne « SRC-2 « État » » formulés en exigences (Q1.29 a) ; R-4, OD-17 et prochaine action de `STATE.md` (Q1.32 c) | 1 | G1 n'a plus de question bloquante |
| relecture de la pull request de G1, 2026-11-29 ; décideur, 2026-11-29, Q1.33 à Q1.37 | formulation resserrée (Q1.33 a) ; vision amendée, C-10, périmètre 20, § 10 n° 14 (Q1.34 a) ; OD-27, C-10, BO-1, § 3, glossaire (« Politique de risque », « Intervention ») (Q1.35 a) ; BO-7, BO-8, BO-11, registre des risques (Q1.36 a) ; SRC-3 § 1 et § 9 (Q1.37 a) ; R-4 (probabilité) ; OD-20, OD-26 ; OD-28, OD-29 ; C-15 ; R-10 ; glossaire (« Agent », « Humain ») ; SH-2, SH-3 | 1 | Q1.13 et Q1.14 renvoyées en OD-28 et OD-29 ; Q1.15 et Q1.16 tranchées par défaut (a) |
| `CHANGELOG.md`, section « [Unreleased] » (lue le 2026-11-29 ; non déclarée comme source) | existant ; BO-10 (valeur de départ) | 1 | Les versions exactes, le jeton du projet et `max_work_hours` ne sont pas encore dans une version publiée |
| décideur, 2026-11-29, Q1.7 (la fonctionnalité, la cible expérimentale) | BO-1 et BO-9 révisés ; OD-26 ; contexte d'usage de SH-1 ; `01-scoping.md` § 3 (conséquence : avant toute fusion par nunki, OD-5, OD-8, OD-15, OD-17, décidé par Q1.28 a ; en phase 2, OD-1, OD-3, OD-6, OD-14, *proposition IA* de l'orchestrateur, 2026-11-29) et § 10, n° 13 ; glossaire (« Fonctionnalité », « Intervention », « Incident technique ») | 1 | 2 à 3 fonctionnalités par jour, sans intervention hors incident technique : à confirmer après mesure |
| décideur, 2026-11-29, Q1.8 et Q1.9 | SH-4, SH-5, SH-11 ; contexte d'usage (SH-11) ; H-5 infirmée ; vision ; § 5 (obligations légales) | 1 | Des développeurs extérieurs installent les versions publiées. Aucune obligation légale de plus |
| décideur, 2026-11-29, Q1.17 et Q1.18 | SRC-3 ; C-9, C-13, C-14 ; C-17 ; profil (justification) | 1 | |
| décideur, 2026-11-29, Q1.21 et Q1.22 | périmètre 14 et 15 ; SH-2, SH-3 ; BO-8 ; glossaire (« Spécification », « Agent d'aide à la spécification », « Découpeur ») | 1 | Le guide, proportionné par sa phase et par son profil. Deux capacités distinctes, dont le lieu se décide en phase 6. Les options répondues sont celles que l'orchestrateur a présentées (`STATE.md` § 4, sous Q1.21 et Q1.22) |
| décideur, 2026-11-29, Q1.23 | périmètre 16 ; hors périmètre 16 ; SH-3 ; existant (swarm-forge) ; pistes de solution ; H-9 | 1 | Trois rôles gardés ; une porte là où une mesure vérifie. swarm-forge a été lu par le HQ le 2026-11-22, en session, sans noter le commit : à revérifier (H-9) |
| décideur, 2026-11-29, Q1.24 | BO-10 révisé ; périmètre 18 ; plus tard 4 | 1 | Une stack TypeScript sans Next.js, et une version épinglée qui change sans bloquer les autres slots |
| décideur, 2026-11-29, Q1.25 (le contrat de spec) | vision ; BO-11 ; périmètre 19 ; C-16 ; existant (le guide) ; diagramme de contexte ; glossaire (« Contrat de spec », « Critère d'acceptation ») | 1 | Défini dans le dépôt du guide avant la phase 2 (OD-25, R-14) |
| décideur, 2026-11-29, OD-18 et le gel strict | C-15 ; existant (`SPEC.md`, nunki construit sur `dev`) | 1 | `SPEC.md` supprimé à G12 après la migration des citations du code |
| SRC-1, en-tête (« Statut », « Périmètre ») | vision (« Ce que nunki n'est pas ») ; hors périmètre 1 | 1 | |
| SRC-1 § 1 | vision ; C-8, C-10 ; périmètre 3 ; hors périmètre 1 et 2 ; plus tard 4 ; BO-5 (abandonné) | 1 | « un seul geste […] la validation du push, et le merge » : contradiction n° 2, un écart de rédaction de l'existant (Q1.10, caduque) |
| SRC-1 § 2, tableau des rôles | SH-1, SH-2, SH-3 ; contexte d'usage ; périmètre 2 et 3 | 1 | |
| SRC-1 § 2, « Qui appelle qui » et l'en-tête de `MISSION.md` | périmètre 2 | 1 | `security: agent` contre la ligne `rigor` : contradiction n° 5 (Q1.13, renvoyée en OD-28, phase 2) |
| SRC-1 § 2, fuzz, invariants, mutants | C-5 ; SH-8 ; BO-7 ; Q1.22 (le principe d'indépendance des rôles) | 1 | |
| SRC-1 § 2, pipeline (« commit stage ») et règle « Le rapport d'un agent n'est jamais la vérité » | SH-3 ; R-13 | 1 | |
| SRC-1 § 2, « Le quatrième rôle reste une option » | plus tard 5 ; OD-21 | 1 | « régulièrement » et « reste haut » : [seuil à fixer] |
| SRC-1 § 3, introduction (« invariants ») | BO-4 | 1 | |
| SRC-1 § 3.1 | C-10 ; BO-4 ; périmètre 3 et 4 ; hors périmètre 3 ; Q1.22 (§ 3.1.7, pas de question bloquante) | 1 | |
| SRC-1 § 3.2 | C-6, C-9 ; SH-7 ; R-10 ; pistes de solution | 1 | Le mécanisme est gardé pour la phase 6 |
| SRC-1 § 3.3 | C-11 ; périmètre 1 ; hors périmètre 13 (numéro d’origine) | 1 | |
| SRC-1 § 3.4 | C-11 ; SH-11 ; hors périmètre 14 | 1 | |
| SRC-1 § 4.1 | SH-10 ; périmètre 2 ; Q1.22 (« Aucun agent ne tourne jamais en interactif ») ; pistes de solution ; glossaire | 1 | Tableau des montages contre « le HQ du projet », le HQ (Headquarters) étant le poste de commandement : contradiction n° 6 (Q1.14, renvoyée en OD-29, phase 9) |
| SRC-1 § 4.1 bis | pistes de solution | 1 | Pour la phase 6 |
| SRC-1 § 4.2, tableau des verbes et `nunki init` | périmètre 1, 7 et 10 ; pistes de solution ; glossaire | 1 | `watch` à deux ou trois états : contradiction n° 8. Q1.16 a) : la transposition lui donne trois états (tourne, fini, gelé), comme `Paused` dans le code |
| SRC-1 § 4.2, `nunki push` | C-6, C-7, C-18, C-19 ; périmètre 7 ; plus tard 2 ; glossaire (« Jeton du projet ») | 1 | Contradiction n° 3, l'existant contre une proposition (Q1.11, tranchée). Contradiction n° 6 (Q1.14, OD-29) |
| SRC-1 § 4.2, « Les slots sont construits par nunki » et « Le moteur de conteneurs est derrière une frontière » | vision (« Contrairement à ») ; plus tard 3 et 7 ; contexte d'usage | 1 | |
| SRC-1 § 4.2, « L'état de `nunki` est persisté » | périmètre 8 | 1 | |
| SRC-1 § 4.2, « Les versions sont celles du dépôt, pas celles du fragment » | BO-10 (révisé, atteint en partie) ; périmètre 18 ; existant | 1 | L'axe 5 est livré pour les trois stacks. Entrent dans la version cible (Q1.24) : TypeScript sans Next.js, et un slot qui n'est plus bloqué par la version d'un autre. Les outils de nunki épinglés par le fragment restent « une décision à part » |
| SRC-1 § 4.2, fragments de stack et stacks | périmètre 13 ; existant ; glossaire | 1 | |
| SRC-1 § 4.2 bis | C-12 ; périmètre 13 ; hors périmètre 6 ; contexte d'usage | 1 | |
| SRC-1 § 4.3, adaptateurs et mode sans interface | C-3, C-4 ; R-6, R-8 ; plus tard 1 ; SH-6 ; glossaire | 1 | Contradictions n° 7 et n° 9. Q1.15 a) : le code tranche, en phase 2. Q1.16 a) : six paramètres, dont le plafond d'attente du harnais à six heures. C-4 n'est pas revérifié |
| SRC-1 § 4.3, « L'abonnement, et rien d'autre » | C-1, C-2 ; hors périmètre 5 ; plus tard 8 | 1 | Contradiction n° 4 (Q1.12, tranchée : l'abonnement seul) |
| SRC-1 § 4.3, « `nunki` sait à qui il rend la main » et « Plusieurs comptes » | SH-4 ; H-5 (infirmée) ; périmètre 9 | 1 | |
| SRC-1 § 4.4, portes 1 à 8 | périmètre 5, 11 et 12 ; R-9, R-11 ; H-7 ; hors périmètre 4, 8, 11 et 12 ; plus tard 9 et 10 ; pistes de solution ; glossaire | 1 | Renvoi de la porte 8 à « la section 7 » : contradiction n° 10. Q1.16 a) : la transposition cite SRC-3 § 7 |
| SRC-1 § 4.5 | périmètre 6 et 7 ; H-7 ; BO-1 (indicateur des retours au codeur, repris de BO-3, abandonné) ; BO-4 ; SH-9 ; R-10 ; glossaire | 1 | La borne des volets est déjà OD-10 |
| SRC-1 § 5 | vision (« Contrairement à ») ; existant ; plus tard 6 | 1 | |
| SRC-1 § 6 | hors périmètre 7 | 1 | |
| SRC-1 § 7 | BO-1 (42 % d'attente, en contexte ; heures de travail, reprises de BO-6, abandonné) ; H-6, H-8 ; R-5, R-7 ; C-1, C-3 ; périmètre 9 | 1 | Une mesure par mission, et non par fonctionnalité : un contexte pour BO-1 (OD-20) |
| SRC-2 « Le sujet » | BO-1 (109 h et 77 %, en contexte : mesure rapportée et à revérifier) ; BO-2 (abandonné) ; propositions hors axes | 1 | Le projet rejoué est nommé « un autre projet du décideur ». Cette mesure n'est pas une décision |
| SRC-2 « En bref » 1 ; § 3 (la spec) | proposition pour l'axe 1 (périmètre 14) ; glossaire (« Critère d'acceptation », « Agent d'aide à la spécification ») | 1 | Le guide comme méthode a été confirmé par le décideur (Q1.21). L'outil BDD (Behavior-Driven Development) déclaré par le projet reste à revalider en phase 2 |
| SRC-2 « En bref » 2 et 7 ; § 3 (le découpeur) ; § 4.4 (le plan) | proposition pour l'axe 2 (périmètre 15) ; OD-24 ; glossaire (« Découpeur », « Plan ») | 1 | À revalider en phase 2 |
| SRC-2 « En bref » 3 ; § 3 (les règles des rôles) | proposition pour l'axe 3 (périmètre 16) | 1 | « Des règles, pas de nouveaux rôles » rejoint Q1.23. Les règles elles-mêmes sont à revalider en phase 2 |
| SRC-2 « En bref » 4 et 10 ; § 4.2 ; § 4.6 | proposition pour l'axe 4 (périmètre 17) ; glossaire (« Relecteur », « Porte d'acceptation », « Agent d'évaluation ») ; H-2 | 1 | À revalider en phase 2. « Relecteur » a deux sens : OD-22 |
| SRC-2 « En bref » 5, 6, 8, 9 et 11 ; § 4.1 ; § 4.3 ; § 4.5 ; § 4.7 | propositions hors axes (livraison, file de fusion, parallèle par plan, `notify`) ; BO-5 (abandonné) ; H-3, H-4 ; R-10 ; glossaire (« Livraison », « Arrêt et `notify` ») | 1 | À revalider en phase 2, avec OD-1 à OD-17. La cible de BO-1 est gardée, fusion par nunki comprise (Q1.28 a) : OD-5, OD-8, OD-15 et OD-17 sont à trancher avant toute fusion par nunki ; OD-1, OD-3, OD-6 et OD-14 en phase 2 restent une *proposition IA*. « En bref » 3 et 8 donnaient aussi les exclusions 9 et 10, abandonnées. Contradiction n° 1 : l'existant contre une proposition |
| SRC-2 « Nouveau dans ce brouillon » 8 | R-5 | 1 | Proposition |
| SRC-2 § 1, tableau des sections touchées | H-1 (infirmée) | 1 | |
| SRC-2 § 2 | — | 1 | « avec le jeton de l'humain » : contradiction n° 3, l'existant tient (Q1.11, tranchée) |
| SRC-2 § 5 | H-2, H-3, H-4 | 1 | À prouver par exécution si les propositions sont retenues |
| SRC-2 § 6 | BO-10 (missions `exact-versions` et `versions-hardening`, déjà faites) ; proposition pour l'axe 2 (§ 6, point 7) | 1 | Le journal des missions faites est un fait. L'ordre des missions proposées est une proposition pour la phase 12 |
| SRC-2 « État » | R-4 ; SH-10 | 1 | Seule l'exigence est reprise : l'intégrité du verdict est OD-17. Le détail reste au HQ privé (Q1.29 a, Q1.33 a) |
| SRC-3 § 2, § 6, § 7 et § 8 (`AGENTS.md` du dépôt, commit `f97749a`) | C-9, C-13, C-14 ; existant (fichiers du HQ, `AGENTS.md`) ; pistes de solution (frontières) | 1 | Déclarée le 2026-11-29 (Q1.17). Le refus d'être un générateur de projets (§ 1) recoupe SRC-1 en-tête |

<!-- spec-contract:matrix:begin 1.0 -->

*Généré par `scripts/check_design.py --write-matrix` à partir des liens écrits dans les éléments. Ne pas modifier à la main.*

### Cas d'utilisation

| Cas d'utilisation (UC) | Statut | Priorité | Objectifs (BO) | Règles (BR) | Critères (AC) | Interaction (IR) |
|---|---|---|---|---|---|---|

### Règles métier et exigences d'interaction

| Élément | Statut | Priorité | Cas d'utilisation (UC) | Exemples | Critères (AC) |
|---|---|---|---|---|---|

### Scénarios qualité

| Scénario (QS) | Statut | Priorité | Origine | Décisions (ADR) |
|---|---|---|---|---|

### Orphelins

| Élément | Lien manquant |
|---|---|

<!-- spec-contract:matrix:end -->
