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
Une ligne de SRC-2 ne donne que des **propositions**, revues en phase 2 (Q2.74 a).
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
| SRC-2 « En bref » 2 et 7 ; § 3 (le découpeur) ; § 4.4 (le plan) | proposition pour l'axe 2 (périmètre 15) ; OD-24 ; glossaire (« Découpeur », « Plan ») | 1 | Revue en phase 2 (Q2.74 a) |
| SRC-2 « En bref » 3 ; § 3 (les règles des rôles) | proposition pour l'axe 3 (périmètre 16) | 1 | « Des règles, pas de nouveaux rôles » rejoint Q1.23. Les règles elles-mêmes ont été revues en phase 2 (Q2.74 a) |
| SRC-2 « En bref » 4 et 10 ; § 4.2 ; § 4.6 | proposition pour l'axe 4 (périmètre 17) ; glossaire (« Relecteur », « Porte d'acceptation », « Agent d'évaluation ») ; H-2 | 1 | Revue en phase 2 (Q2.74 a). « Relecteur » a deux sens : OD-22 |
| SRC-2 « En bref » 5, 6, 8, 9 et 11 ; § 4.1 ; § 4.3 ; § 4.5 ; § 4.7 | propositions hors axes (livraison, file de fusion, parallèle par plan, `notify`) ; BO-5 (abandonné) ; H-3, H-4 ; R-10 ; glossaire (« Livraison », « Arrêt à notifier (et `notify`) ») | 1 | À revalider en phase 2, avec OD-1 à OD-17. La cible de BO-1 est gardée, fusion par nunki comprise (Q1.28 a) : OD-15 et OD-17 restent à trancher avant toute fusion par nunki ; OD-1, OD-3, OD-5, OD-6, OD-8 et OD-14 le sont (décideur, 2026-12-22). « En bref » 3 et 8 donnaient aussi les exclusions 9 et 10, abandonnées. Contradiction n° 1 : l'existant contre une proposition |
| SRC-2 « Nouveau dans ce brouillon » 8 | R-5 | 1 | Proposition |
| SRC-2 § 1, tableau des sections touchées | H-1 (infirmée) | 1 | |
| SRC-2 § 2 | — | 1 | « avec le jeton de l'humain » : contradiction n° 3, l'existant tient (Q1.11, tranchée) |
| SRC-2 § 5 | H-2, H-3, H-4 | 1 | À prouver par exécution si les propositions sont retenues |
| SRC-2 § 6 | BO-10 (missions `exact-versions` et `versions-hardening`, déjà faites) ; proposition pour l'axe 2 (§ 6, point 7) | 1 | Le journal des missions faites est un fait. L'ordre des missions proposées est une proposition pour la phase 12 |
| SRC-2 « État » | R-4 ; SH-10 | 1 | Seule l'exigence est reprise : l'intégrité du verdict est OD-17. Le détail reste au HQ privé (Q1.29 a, Q1.33 a) |
| SRC-3 § 2, § 6, § 7 et § 8 (`AGENTS.md` du dépôt, commit `f97749a`) | C-9, C-13, C-14 ; existant (fichiers du HQ, `AGENTS.md`) ; pistes de solution (frontières) | 1 | Déclarée le 2026-11-29 (Q1.17). Le refus d'être un générateur de projets (§ 1) recoupe SRC-1 en-tête |
| SRC-1 (`SPEC.md`, relu au commit `3e72b5f`), § 1 à § 4.5 et § 7 | UC-1, UC-2, UC-3, UC-5, UC-10, UC-11, UC-12, UC-14, UC-15, UC-17, UC-18, UC-19, UC-20, UC-21, UC-22, UC-24, UC-25, UC-26, UC-27, UC-28, UC-30 ; existant voisin de UC-16 | 2 | Le passage exact de chaque cas suit son bloc, dans `02-functional-requirements.md` § 4 : le contrat de spec n'a pas de champ Source pour un `UC-n` |
| SRC-2, « En bref », « Nouveau dans ce brouillon », § 3 à § 4.7 | *propositions* dans UC-5, UC-6, UC-7, UC-9, UC-13, UC-16, UC-18, UC-23, UC-29 | 2 | Des propositions, revues (Q2.74 a), chacune marquée dans la source de son cas (Q1.6) |
| `01-scoping.md` § 4, périmètre 14 à 20 | UC-4, UC-6, UC-7, UC-8, UC-9, UC-14 (périmètres 16, 17 et 19, en étapes et règles : Q2.2 a), UC-23 | 2 | Les axes et le contrat de spec ; priorités *Should* pour les axes (Q2.4 a) |
| décideur, 2026-12-15, Q2.1 à Q2.6 (inventaire des cas d'utilisation) | acteurs (`02-functional-requirements.md` § 2) ; inventaire et priorités ; UC-6 (Q2.3 a) ; UC-14 (Q2.1 a, Q2.2 a) ; glossaire (« Intervention ») (Q2.5 a) ; OD-30 ; H-10 | 2 | Le détail de chaque réponse est au § 4 de `STATE.md` |

<!-- spec-contract:matrix:begin 1.1 -->

*Généré par `scripts/check_design.py --write-matrix` à partir des liens écrits dans les éléments. Ne pas modifier à la main.*

### Cas d'utilisation

| Cas d'utilisation (UC) | Statut | Priorité | Objectifs (BO) | Règles (BR) | Critères (AC) | Interaction (IR) |
|---|---|---|---|---|---|---|
| UC-1 | Validé | Must | BO-1, BO-10 | BR-1, BR-2, BR-3, BR-4, BR-5, BR-6, BR-7, BR-8, BR-9, BR-10, BR-19, BR-42, BR-43, BR-44, BR-45, BR-46, BR-58, BR-214, BR-234, BR-289, BR-290 | AC-1, AC-2, AC-3, AC-4, AC-5, AC-6, AC-7, AC-8, AC-9, AC-10, AC-49, AC-50, AC-51, AC-52, AC-53, AC-434, AC-435, AC-528, AC-529, AC-530, AC-531, AC-532, AC-551, AC-552 | IR-1, IR-2, IR-3, IR-5, IR-6, IR-7, IR-8, IR-9, IR-24 |
| UC-2 | Validé | Must | BO-1 | BR-11, BR-12, BR-13, BR-14, BR-15, BR-16, BR-17, BR-18, BR-19, BR-47, BR-48, BR-49, BR-50, BR-53, BR-55, BR-57, BR-228 | AC-11, AC-12, AC-13, AC-14, AC-15, AC-16, AC-17, AC-18, AC-19, AC-20, AC-21, AC-54, AC-55, AC-56, AC-57, AC-60, AC-61, AC-62, AC-64, AC-68, AC-69, AC-72, AC-73, AC-432, AC-433 | IR-1, IR-2, IR-3, IR-4, IR-7, IR-8, IR-9 |
| UC-3 | Validé | Must | BO-10 | BR-17, BR-19, BR-20, BR-21, BR-22, BR-23, BR-24, BR-25, BR-26, BR-27, BR-28, BR-29, BR-30, BR-31, BR-223, BR-299, BR-300, BR-301, BR-302, BR-303 | AC-22, AC-23, AC-24, AC-25, AC-26, AC-27, AC-28, AC-29, AC-30, AC-31, AC-32, AC-33, AC-34, AC-35, AC-36, AC-394, AC-395, AC-396, AC-397, AC-398, AC-399, AC-555 | IR-1, IR-2, IR-3, IR-6, IR-7, IR-8 |
| UC-4 | Validé | Should | BO-10 | BR-230, BR-299, BR-301, BR-302 | AC-438, AC-439 | — |
| UC-5 | Validé | Should | BO-1 | BR-98, BR-231, BR-232, BR-233, BR-234, BR-289 | AC-440, AC-441, AC-442, AC-443, AC-444, AC-445, AC-446, AC-557 | IR-1, IR-9 |
| UC-6 | Validé | Should | BO-1, BO-4 | BR-208, BR-235, BR-236, BR-237, BR-238, BR-289, BR-344 | AC-447, AC-448, AC-449, AC-450, AC-451, AC-452 | IR-1, IR-3, IR-5, IR-6, IR-9, IR-11, IR-16, IR-24 |
| UC-7 | Validé | Should | BO-8, BO-11 | BR-239, BR-240 | AC-453, AC-454, AC-455 | IR-3, IR-5, IR-10 |
| UC-8 | Validé | Must | BO-11 | BR-59, BR-60, BR-61, BR-62, BR-83, BR-84, BR-85, BR-289, BR-313 | AC-74, AC-75, AC-76, AC-77, AC-78, AC-79, AC-80, AC-81, AC-82, AC-83, AC-84, AC-117, AC-118, AC-119, AC-120, AC-121, AC-564, AC-565 | IR-1, IR-2, IR-3, IR-6, IR-7, IR-8, IR-10 |
| UC-9 | Validé | Should | BO-1, BO-9 | BR-241, BR-242, BR-243, BR-244, BR-289, BR-313, BR-315, BR-326, BR-327 | AC-456, AC-457, AC-458, AC-459, AC-460, AC-612, AC-620, AC-621 | IR-1, IR-3, IR-5, IR-6, IR-11, IR-24, IR-25 |
| UC-10 | Validé | Must | BO-4 | BR-59, BR-63, BR-64, BR-65, BR-66, BR-67, BR-68, BR-69, BR-70, BR-71, BR-75, BR-84, BR-85, BR-86, BR-214, BR-223, BR-236, BR-238, BR-241, BR-265, BR-289, BR-291, BR-301, BR-313, BR-323, BR-325, BR-327, BR-329 | AC-85, AC-86, AC-87, AC-88, AC-89, AC-90, AC-91, AC-92, AC-93, AC-94, AC-95, AC-96, AC-97, AC-98, AC-99, AC-100, AC-122, AC-123, AC-190, AC-373, AC-399, AC-410, AC-426, AC-457, AC-517, AC-530, AC-533, AC-534, AC-564, AC-565, AC-574, AC-587, AC-596, AC-597, AC-621 | IR-1, IR-2, IR-3, IR-5, IR-7, IR-8, IR-9, IR-11, IR-24, IR-25, IR-27 |
| UC-11 | Validé | Should | BO-4 | BR-17, BR-139, BR-171, BR-236, BR-245, BR-246, BR-247, BR-248, BR-249, BR-250, BR-286, BR-289, BR-291, BR-313, BR-323 | AC-461, AC-462, AC-463, AC-464, AC-465, AC-466, AC-467, AC-468, AC-469, AC-513, AC-514, AC-573, AC-611, AC-633, AC-634, AC-676 | IR-1, IR-3, IR-8, IR-9, IR-11, IR-16, IR-24, IR-27 |
| UC-12 | Validé | Must | BO-4 | BR-72, BR-73, BR-74, BR-75, BR-76, BR-77, BR-78, BR-79, BR-80, BR-81, BR-82, BR-87, BR-88, BR-180, BR-181, BR-289 | AC-101, AC-102, AC-103, AC-104, AC-105, AC-106, AC-107, AC-108, AC-109, AC-110, AC-111, AC-112, AC-113, AC-114, AC-115, AC-116, AC-124, AC-125, AC-126, AC-519, AC-520 | IR-1, IR-3, IR-6, IR-7, IR-8, IR-9, IR-12, IR-14 |
| UC-13 | Abandonné | Should | BO-1 | BR-242, BR-244, BR-251, BR-252, BR-253, BR-254, BR-255, BR-284, BR-310, BR-315 | AC-470, AC-471, AC-472, AC-473, AC-474, AC-475, AC-476, AC-477, AC-507, AC-508, AC-516, AC-539, AC-559, AC-567, AC-592 | — |
| UC-14 | Validé | Must | BO-1, BO-7, BO-8 | BR-19, BR-67, BR-89, BR-90, BR-91, BR-92, BR-93, BR-94, BR-95, BR-96, BR-97, BR-98, BR-99, BR-100, BR-101, BR-102, BR-103, BR-104, BR-105, BR-106, BR-107, BR-108, BR-109, BR-110, BR-111, BR-112, BR-113, BR-114, BR-115, BR-116, BR-117, BR-118, BR-119, BR-179, BR-180, BR-181, BR-184, BR-199, BR-204, BR-206, BR-221, BR-223, BR-224, BR-225, BR-280, BR-281, BR-283, BR-294, BR-296, BR-297, BR-298, BR-299, BR-300, BR-301, BR-302, BR-303, BR-314, BR-316, BR-317, BR-318, BR-319, BR-320, BR-321, BR-322, BR-323, BR-324, BR-328, BR-329, BR-330, BR-331, BR-332, BR-333, BR-334, BR-335, BR-336, BR-339, BR-340, BR-341, BR-345, BR-346, BR-347, BR-348 | AC-31, AC-127, AC-128, AC-129, AC-130, AC-131, AC-132, AC-133, AC-134, AC-135, AC-136, AC-137, AC-138, AC-139, AC-140, AC-141, AC-142, AC-143, AC-144, AC-145, AC-146, AC-147, AC-148, AC-149, AC-150, AC-151, AC-152, AC-153, AC-154, AC-155, AC-156, AC-157, AC-158, AC-159, AC-160, AC-161, AC-162, AC-163, AC-190, AC-248, AC-259, AC-341, AC-342, AC-343, AC-344, AC-351, AC-362, AC-389, AC-394, AC-395, AC-398, AC-404, AC-405, AC-406, AC-407, AC-411, AC-412, AC-413, AC-414, AC-415, AC-418, AC-498, AC-503, AC-504, AC-505, AC-506, AC-509, AC-510, AC-518, AC-535, AC-546, AC-548, AC-549, AC-550, AC-557, AC-566, AC-569, AC-575, AC-576, AC-578, AC-579, AC-580, AC-581, AC-582, AC-583, AC-584, AC-585, AC-586, AC-588, AC-590, AC-591, AC-598, AC-599, AC-600, AC-602, AC-603, AC-604, AC-605, AC-606, AC-607, AC-613, AC-614, AC-615, AC-619, AC-622, AC-623, AC-624, AC-625, AC-626, AC-627, AC-628, AC-629, AC-630, AC-631, AC-632, AC-635, AC-636, AC-637, AC-638, AC-648, AC-651, AC-654, AC-663, AC-664, AC-668, AC-669, AC-670, AC-671, AC-672, AC-673, AC-675, AC-677, AC-679, AC-681, AC-682, AC-685, AC-686 | IR-1, IR-7, IR-8, IR-13, IR-14, IR-16, IR-19 |
| UC-15 | Validé | Must | BO-1, BO-4 | BR-120, BR-121, BR-122, BR-123, BR-124, BR-125, BR-126, BR-127, BR-218, BR-222, BR-226, BR-287, BR-294, BR-303, BR-307, BR-308, BR-309, BR-317, BR-320, BR-324, BR-325, BR-337 | AC-164, AC-165, AC-166, AC-167, AC-168, AC-169, AC-170, AC-171, AC-172, AC-173, AC-174, AC-175, AC-176, AC-374, AC-383, AC-391, AC-393, AC-419, AC-420, AC-421, AC-423, AC-520, AC-524, AC-535, AC-584, AC-589, AC-639 | IR-7, IR-8, IR-13, IR-16, IR-18, IR-19 |
| UC-16 | Validé | Must | BO-1 | BR-209, BR-210, BR-211, BR-212, BR-213, BR-214, BR-215, BR-216, BR-217, BR-218, BR-219, BR-220, BR-221, BR-222, BR-225, BR-294, BR-322 | AC-363, AC-364, AC-365, AC-366, AC-367, AC-368, AC-369, AC-370, AC-371, AC-372, AC-373, AC-374, AC-375, AC-376, AC-377, AC-378, AC-379, AC-380, AC-381, AC-382, AC-383, AC-384, AC-385, AC-386, AC-387, AC-388, AC-389, AC-390, AC-391, AC-392, AC-393, AC-411, AC-415, AC-422, AC-535 | IR-7, IR-14, IR-15 |
| UC-17 | Validé | Must | BO-4 | BR-119, BR-128, BR-129, BR-130, BR-131, BR-132, BR-133, BR-134, BR-135, BR-136, BR-226, BR-288 | AC-177, AC-178, AC-179, AC-180, AC-181, AC-182, AC-183, AC-184, AC-185, AC-186, AC-187, AC-188, AC-189, AC-191, AC-423, AC-424, AC-425, AC-526, AC-527, AC-570, AC-571 | IR-1, IR-7, IR-8, IR-9, IR-17, IR-18 |
| UC-18 | Validé | Must | BO-1, BO-4, BO-7 | BR-137, BR-138, BR-139, BR-140, BR-141, BR-142, BR-143, BR-144, BR-145, BR-146, BR-147, BR-148, BR-149, BR-171, BR-173, BR-174, BR-175, BR-176, BR-177, BR-178, BR-179, BR-180, BR-181, BR-182, BR-183, BR-184, BR-185, BR-186, BR-227, BR-236, BR-292, BR-304, BR-305, BR-306 | AC-192, AC-193, AC-194, AC-195, AC-196, AC-197, AC-198, AC-199, AC-200, AC-201, AC-202, AC-203, AC-204, AC-205, AC-206, AC-207, AC-208, AC-209, AC-210, AC-211, AC-212, AC-213, AC-214, AC-215, AC-216, AC-217, AC-268, AC-270, AC-271, AC-272, AC-273, AC-274, AC-275, AC-276, AC-277, AC-278, AC-279, AC-280, AC-281, AC-282, AC-283, AC-284, AC-285, AC-286, AC-287, AC-288, AC-297, AC-298, AC-299, AC-344, AC-345, AC-429, AC-515, AC-608, AC-609, AC-610, AC-641 | IR-1, IR-7, IR-8, IR-9, IR-11, IR-14, IR-16, IR-19, IR-20 |
| UC-19 | Validé | Must | BO-1, BO-4, BO-7 | BR-138, BR-139, BR-140, BR-150, BR-151, BR-152, BR-153, BR-154, BR-155, BR-156, BR-171, BR-174, BR-175, BR-176, BR-177, BR-178, BR-179, BR-180, BR-181, BR-187, BR-188, BR-189, BR-204, BR-224, BR-227, BR-236, BR-292, BR-304, BR-305, BR-306, BR-346, BR-347 | AC-196, AC-218, AC-219, AC-220, AC-221, AC-222, AC-223, AC-224, AC-225, AC-226, AC-227, AC-228, AC-229, AC-230, AC-231, AC-232, AC-233, AC-234, AC-268, AC-280, AC-282, AC-283, AC-286, AC-289, AC-290, AC-291, AC-292, AC-293, AC-294, AC-295, AC-296, AC-297, AC-298, AC-299, AC-341, AC-342, AC-346, AC-400, AC-401, AC-402, AC-403, AC-405, AC-416, AC-417, AC-418, AC-427, AC-428, AC-430, AC-431, AC-540, AC-554, AC-560, AC-561, AC-640, AC-644, AC-673, AC-674 | IR-1, IR-7, IR-8, IR-9, IR-11, IR-14, IR-16, IR-19, IR-20 |
| UC-20 | Validé | Should | BO-1 | BR-17, BR-95, BR-97, BR-99, BR-109, BR-139, BR-176, BR-180, BR-181, BR-248, BR-256, BR-257, BR-258, BR-259, BR-260, BR-283, BR-286, BR-294, BR-295, BR-296, BR-298, BR-319, BR-322, BR-333 | AC-478, AC-479, AC-480, AC-481, AC-482, AC-536, AC-537, AC-544, AC-549, AC-586, AC-601, AC-608, AC-610, AC-613, AC-641, AC-642 | IR-1, IR-3, IR-7, IR-8, IR-9, IR-14, IR-16, IR-20 |
| UC-21 | Validé | Should | BO-7 | BR-17, BR-139, BR-171, BR-261, BR-262, BR-263, BR-264, BR-285, BR-289, BR-308, BR-332 | AC-483, AC-484, AC-485, AC-486, AC-511, AC-525, AC-643 | IR-1, IR-7, IR-8, IR-9, IR-16 |
| UC-22 | Validé | Must | BO-4 | BR-149, BR-157, BR-158, BR-159, BR-160, BR-161, BR-162, BR-163, BR-164, BR-165, BR-166, BR-167, BR-168, BR-169, BR-170, BR-172, BR-202, BR-203, BR-229, BR-285, BR-287, BR-289, BR-292, BR-293, BR-307, BR-308, BR-338, BR-340, BR-341, BR-344, BR-346 | AC-235, AC-236, AC-237, AC-238, AC-239, AC-240, AC-241, AC-242, AC-243, AC-244, AC-245, AC-246, AC-247, AC-249, AC-250, AC-251, AC-252, AC-253, AC-254, AC-255, AC-256, AC-257, AC-258, AC-260, AC-261, AC-262, AC-263, AC-264, AC-265, AC-266, AC-267, AC-269, AC-408, AC-436, AC-437, AC-512, AC-521, AC-529, AC-541, AC-542, AC-543, AC-568, AC-593, AC-595, AC-666 | IR-1, IR-2, IR-3, IR-7, IR-8, IR-9, IR-21, IR-22 |
| UC-23 | Validé | Must | BO-1, BO-4 | BR-85, BR-149, BR-157, BR-158, BR-159, BR-160, BR-161, BR-162, BR-163, BR-164, BR-165, BR-167, BR-168, BR-169, BR-170, BR-172, BR-179, BR-180, BR-181, BR-190, BR-191, BR-192, BR-193, BR-194, BR-195, BR-196, BR-197, BR-198, BR-199, BR-200, BR-201, BR-202, BR-203, BR-204, BR-205, BR-206, BR-207, BR-208, BR-224, BR-227, BR-237, BR-238, BR-285, BR-292, BR-293, BR-304, BR-305, BR-308, BR-311, BR-332, BR-338, BR-339, BR-340, BR-341, BR-342, BR-343, BR-344, BR-345, BR-346, BR-348 | AC-300, AC-301, AC-302, AC-303, AC-304, AC-305, AC-306, AC-307, AC-308, AC-309, AC-310, AC-311, AC-312, AC-313, AC-314, AC-315, AC-316, AC-317, AC-318, AC-319, AC-320, AC-321, AC-322, AC-323, AC-324, AC-325, AC-326, AC-327, AC-328, AC-329, AC-330, AC-331, AC-332, AC-333, AC-334, AC-335, AC-336, AC-337, AC-338, AC-339, AC-340, AC-347, AC-348, AC-349, AC-350, AC-351, AC-352, AC-353, AC-354, AC-355, AC-356, AC-357, AC-358, AC-360, AC-361, AC-404, AC-406, AC-408, AC-430, AC-512, AC-524, AC-540, AC-547, AC-562, AC-568, AC-577, AC-593, AC-594, AC-616, AC-617, AC-618, AC-619, AC-645, AC-646, AC-647, AC-648, AC-649, AC-650, AC-652, AC-653, AC-655, AC-656, AC-657, AC-658, AC-659, AC-660, AC-662, AC-665, AC-666, AC-667, AC-668, AC-669, AC-670, AC-678, AC-680, AC-681, AC-682, AC-683, AC-684, AC-687, AC-688 | IR-7, IR-11, IR-13, IR-14, IR-16, IR-22 |
| UC-24 | Validé | Should | BO-1, BO-4 | BR-13, BR-17, BR-49, BR-50, BR-53, BR-55, BR-57, BR-124, BR-139, BR-197, BR-228, BR-265, BR-266, BR-267, BR-268, BR-269, BR-270, BR-287, BR-289, BR-295, BR-307, BR-309, BR-325, BR-343 | AC-487, AC-488, AC-489, AC-490, AC-491, AC-517, AC-521, AC-522, AC-523, AC-537, AC-538, AC-553, AC-589, AC-657, AC-658, AC-661 | IR-1, IR-3, IR-4, IR-7, IR-8, IR-9, IR-13, IR-16 |
| UC-25 | Validé | Must | BO-4, BO-7 | BR-17, BR-19, BR-29, BR-30, BR-32, BR-33, BR-34, BR-35, BR-36, BR-37, BR-38, BR-39, BR-40, BR-41, BR-51, BR-52, BR-53, BR-54, BR-56, BR-58, BR-208, BR-214, BR-233, BR-234, BR-300 | AC-37, AC-38, AC-39, AC-40, AC-41, AC-42, AC-43, AC-44, AC-45, AC-46, AC-47, AC-48, AC-58, AC-59, AC-63, AC-64, AC-65, AC-66, AC-67, AC-70, AC-71, AC-359, AC-360, AC-361, AC-409, AC-555, AC-556, AC-558 | IR-2, IR-3, IR-6, IR-7, IR-8, IR-23 |
| UC-26 | Validé | Should | BO-7 | BR-271, BR-272, BR-273, BR-277, BR-289 | AC-492, AC-493, AC-494 | IR-1, IR-2, IR-3, IR-7, IR-8, IR-9 |
| UC-27 | Validé | Should | BO-7 | BR-137, BR-144, BR-145, BR-173, BR-272, BR-274, BR-275, BR-276, BR-277 | AC-495, AC-496, AC-497 | IR-1, IR-3, IR-7, IR-8, IR-9, IR-20 |
| UC-28 | Validé | Should | BO-1, BO-4 | BR-180, BR-278, BR-279, BR-280, BR-281, BR-282, BR-289, BR-296, BR-311, BR-312 | AC-498, AC-499, AC-500, AC-501, AC-502, AC-544, AC-545, AC-546, AC-562, AC-563, AC-572 | IR-1, IR-7, IR-8, IR-9, IR-14, IR-26 |
| UC-29 | Validé | Won't | BO-1 | — | — | — |
| UC-30 | Validé | Won't | BO-7 | — | — | — |

### Règles métier et exigences d'interaction

| Élément | Statut | Priorité | Cas d'utilisation (UC) | Exemples | Critères (AC) |
|---|---|---|---|---|---|
| BR-1 | Validé | Must | UC-1 | BR-1.E1, BR-1.E2, BR-1.E3, BR-1.E4, BR-1.E5, BR-1.E6 | AC-1, AC-49, AC-434, AC-435 |
| BR-2 | Validé | Must | UC-1 | BR-2.E1, BR-2.E2, BR-2.E3 | AC-1 |
| BR-3 | Validé | Must | UC-1 | BR-3.E1, BR-3.E2, BR-3.E3 | AC-2, AC-3 |
| BR-4 | Validé | Must | UC-1 | BR-4.E1, BR-4.E2 | AC-4 |
| BR-5 | Validé | Must | UC-1 | BR-5.E1, BR-5.E2, BR-5.E3 | AC-5 |
| BR-6 | Validé | Must | UC-1 | BR-6.E1, BR-6.E2 | AC-6 |
| BR-7 | Validé | Must | UC-1 | BR-7.E1, BR-7.E2, BR-7.E3 | AC-6 |
| BR-8 | Validé | Must | UC-1 | BR-8.E1, BR-8.E2 | AC-7 |
| BR-9 | Validé | Must | UC-1 | BR-9.E1, BR-9.E2, BR-9.E3 | AC-10 |
| BR-10 | Validé | Must | UC-1 | BR-10.E1, BR-10.E2 | AC-9 |
| BR-11 | Validé | Must | UC-2 | BR-11.E1, BR-11.E2 | AC-11 |
| BR-12 | Abandonné | Must | UC-2 | BR-12.E1, BR-12.E2, BR-12.E3, BR-12.E4 | — |
| BR-13 | Validé | Must | UC-2, UC-24 | BR-13.E1, BR-13.E2, BR-13.E3, BR-13.E4 | AC-14, AC-15, AC-432 |
| BR-14 | Abandonné | Must | UC-2 | BR-14.E1, BR-14.E2, BR-14.E3 | AC-16 |
| BR-15 | Abandonné | Must | UC-2 | BR-15.E1, BR-15.E2, BR-15.E3, BR-15.E4 | AC-17 |
| BR-16 | Abandonné | Must | UC-2 | BR-16.E1, BR-16.E2, BR-16.E3, BR-16.E4 | AC-18 |
| BR-17 | Validé | Must | UC-2, UC-3, UC-11, UC-20, UC-21, UC-24, UC-25 | BR-17.E1, BR-17.E2, BR-17.E3, BR-17.E4, BR-17.E5, BR-17.E6 | AC-20, AC-35, AC-45, AC-130, AC-262 |
| BR-18 | Validé | Should | UC-2 | BR-18.E1, BR-18.E2 | AC-21 |
| BR-19 | Validé | Must | UC-1, UC-2, UC-3, UC-14, UC-25 | BR-19.E1, BR-19.E2, BR-19.E3, BR-19.E4, BR-19.E5 | AC-8, AC-19, AC-36, AC-47, AC-61, AC-100, AC-131, AC-168, AC-186, AC-503 |
| BR-20 | Validé | Must | UC-3 | BR-20.E1, BR-20.E2, BR-20.E3 | AC-22 |
| BR-21 | Validé | Must | UC-3 | BR-21.E1, BR-21.E2, BR-21.E3 | AC-23 |
| BR-22 | Validé | Must | UC-3 | BR-22.E1, BR-22.E2, BR-22.E3, BR-22.E4, BR-22.E5 | AC-26 |
| BR-23 | Validé | Must | UC-3 | BR-23.E1, BR-23.E2, BR-23.E3, BR-23.E4, BR-23.E5, BR-23.E6 | AC-26, AC-27, AC-28, AC-398 |
| BR-24 | Validé | Must | UC-3 | BR-24.E1, BR-24.E2, BR-24.E3 | AC-31, AC-32 |
| BR-25 | Validé | Must | UC-3 | BR-25.E1, BR-25.E2, BR-25.E3, BR-25.E4 | AC-34, AC-397 |
| BR-26 | Validé | Must | UC-3 | BR-26.E1, BR-26.E2 | AC-24 |
| BR-27 | Validé | Should | UC-3 | BR-27.E1, BR-27.E2, BR-27.E3, BR-27.E4 | AC-25 |
| BR-28 | Validé | Must | UC-3 | BR-28.E1, BR-28.E2 | AC-29 |
| BR-29 | Validé | Must | UC-3, UC-25 | BR-29.E1, BR-29.E2, BR-29.E3 | AC-33 |
| BR-30 | Validé | Must | UC-3, UC-25 | BR-30.E1, BR-30.E2, BR-30.E3, BR-30.E4, BR-30.E5 | AC-47, AC-555, AC-556 |
| BR-31 | Validé | Must | UC-3 | BR-31.E1, BR-31.E2 | AC-30 |
| BR-32 | Validé | Must | UC-25 | BR-32.E1, BR-32.E2, BR-32.E3, BR-32.E4, BR-32.E5 | AC-37, AC-41 |
| BR-33 | Validé | Must | UC-25 | BR-33.E1, BR-33.E2, BR-33.E3 | AC-39, AC-40 |
| BR-34 | Validé | Must | UC-25 | BR-34.E1, BR-34.E2, BR-34.E3, BR-34.E4, BR-34.E5 | AC-38, AC-42, AC-46, AC-47, AC-58, AC-360 |
| BR-35 | Validé | Must | UC-25 | BR-35.E1, BR-35.E2, BR-35.E3, BR-35.E4, BR-35.E5 | AC-48, AC-359, AC-555 |
| BR-36 | Validé | Must | UC-25 | BR-36.E1, BR-36.E2, BR-36.E3, BR-36.E4, BR-36.E5 | AC-38 |
| BR-37 | Validé | Must | UC-25 | BR-37.E1, BR-37.E2, BR-37.E3, BR-37.E4 | AC-43, AC-67 |
| BR-38 | Validé | Must | UC-25 | BR-38.E1, BR-38.E2, BR-38.E3, BR-38.E4 | AC-37, AC-44 |
| BR-39 | Validé | Must | UC-25 | BR-39.E1, BR-39.E2 | AC-558 |
| BR-40 | Validé | Must | UC-25 | BR-40.E1, BR-40.E2, BR-40.E3 | AC-45 |
| BR-41 | Validé | Should | UC-25 | BR-41.E1, BR-41.E2, BR-41.E3 | — |
| BR-42 | Validé | Must | UC-1 | BR-42.E1, BR-42.E2, BR-42.E3 | AC-52 |
| BR-43 | Validé | Should | UC-1 | BR-43.E1, BR-43.E2 | AC-51 |
| BR-44 | Validé | Must | UC-1 | BR-44.E1, BR-44.E2, BR-44.E3, BR-44.E4, BR-44.E5 | AC-49, AC-50, AC-434 |
| BR-45 | Validé | Must | UC-1 | BR-45.E1, BR-45.E2, BR-45.E3, BR-45.E4 | AC-5 |
| BR-46 | Validé | Must | UC-1 | BR-46.E1, BR-46.E2, BR-46.E3 | AC-53 |
| BR-47 | Validé | Must | UC-2 | BR-47.E1, BR-47.E2, BR-47.E3, BR-47.E4 | AC-11, AC-13, AC-54, AC-60 |
| BR-48 | Validé | Must | UC-2 | BR-48.E1, BR-48.E2, BR-48.E3 | AC-55 |
| BR-49 | Validé | Should | UC-2, UC-24 | BR-49.E1, BR-49.E2, BR-49.E3, BR-49.E4 | AC-19, AC-56, AC-62, AC-72 |
| BR-50 | Validé | Must | UC-2, UC-24 | BR-50.E1, BR-50.E2, BR-50.E3, BR-50.E4 | AC-57, AC-69 |
| BR-51 | Validé | Must | UC-25 | BR-51.E1, BR-51.E2, BR-51.E3, BR-51.E4, BR-51.E5, BR-51.E6 | AC-46, AC-47, AC-58, AC-59, AC-64 |
| BR-52 | Validé | Must | UC-25 | BR-52.E1, BR-52.E2, BR-52.E3 | AC-63 |
| BR-53 | Validé | Should | UC-2, UC-24, UC-25 | BR-53.E1, BR-53.E2 | AC-64 |
| BR-54 | Validé | Must | UC-25 | BR-54.E1, BR-54.E2, BR-54.E3 | AC-65, AC-66 |
| BR-55 | Validé | Must | UC-2, UC-24 | BR-55.E1, BR-55.E2, BR-55.E3 | AC-68, AC-73 |
| BR-56 | Validé | Should | UC-25 | BR-56.E1, BR-56.E2, BR-56.E3, BR-56.E4 | AC-66, AC-67, AC-70 |
| BR-57 | Validé | Must | UC-2, UC-24 | BR-57.E1, BR-57.E2, BR-57.E3, BR-57.E4 | AC-72, AC-73, AC-433 |
| BR-58 | Validé | Should | UC-1, UC-25 | BR-58.E1, BR-58.E2, BR-58.E3, BR-58.E4 | AC-71 |
| BR-59 | Validé | Must | UC-8, UC-10 | BR-59.E1, BR-59.E2, BR-59.E3, BR-59.E4, BR-59.E5 | AC-74, AC-75, AC-76, AC-77, AC-117 |
| BR-60 | Validé | Must | UC-8 | BR-60.E1, BR-60.E2, BR-60.E3 | AC-78, AC-79 |
| BR-61 | Validé | Must | UC-8 | BR-61.E1, BR-61.E2, BR-61.E3 | AC-80, AC-81 |
| BR-62 | Validé | Must | UC-8 | BR-62.E1, BR-62.E2, BR-62.E3 | AC-82, AC-83, AC-84, AC-154 |
| BR-63 | Validé | Must | UC-10 | BR-63.E1, BR-63.E2, BR-63.E3, BR-63.E4 | AC-85, AC-86 |
| BR-64 | Validé | Should | UC-10 | BR-64.E1, BR-64.E2, BR-64.E3 | AC-87, AC-88 |
| BR-65 | Validé | Must | UC-10 | BR-65.E1, BR-65.E2, BR-65.E3 | AC-89 |
| BR-66 | Validé | Must | UC-10 | BR-66.E1, BR-66.E2, BR-66.E3, BR-66.E4, BR-66.E5 | AC-90, AC-91, AC-338, AC-574 |
| BR-67 | Validé | Must | UC-10, UC-14 | BR-67.E1, BR-67.E2, BR-67.E3, BR-67.E4 | AC-92, AC-596, AC-597 |
| BR-68 | Validé | Must | UC-10 | BR-68.E1, BR-68.E2, BR-68.E3, BR-68.E4 | AC-93, AC-94, AC-426 |
| BR-69 | Validé | Must | UC-10 | BR-69.E1, BR-69.E2, BR-69.E3 | AC-95, AC-96 |
| BR-70 | Validé | Must | UC-10 | BR-70.E1, BR-70.E2, BR-70.E3 | AC-97, AC-98 |
| BR-71 | Validé | Must | UC-10 | BR-71.E1, BR-71.E2, BR-71.E3 | AC-93, AC-99, AC-426 |
| BR-72 | Validé | Must | UC-12 | BR-72.E1, BR-72.E2, BR-72.E3 | AC-101, AC-102 |
| BR-73 | Validé | Must | UC-12 | BR-73.E1, BR-73.E2 | AC-103 |
| BR-74 | Validé | Must | UC-12 | BR-74.E1, BR-74.E2, BR-74.E3 | AC-105, AC-106 |
| BR-75 | Validé | Must | UC-10, UC-12 | BR-75.E1, BR-75.E2, BR-75.E3, BR-75.E4, BR-75.E5, BR-75.E6 | AC-107, AC-108, AC-109, AC-116, AC-520 |
| BR-76 | Validé | Should | UC-12 | BR-76.E1, BR-76.E2 | AC-110, AC-111 |
| BR-77 | Validé | Should | UC-12 | BR-77.E1, BR-77.E2, BR-77.E3 | AC-105, AC-519 |
| BR-78 | Validé | Must | UC-12 | BR-78.E1, BR-78.E2 | AC-112 |
| BR-79 | Validé | Must | UC-12 | BR-79.E1, BR-79.E2 | AC-113 |
| BR-80 | Validé | Should | UC-12 | BR-80.E1, BR-80.E2 | AC-114 |
| BR-81 | Validé | Should | UC-12 | BR-81.E1, BR-81.E2 | AC-115 |
| BR-82 | Validé | Should | UC-12 | BR-82.E1, BR-82.E2 | AC-104 |
| BR-83 | Validé | Must | UC-8 | BR-83.E1, BR-83.E2, BR-83.E3 | AC-118, AC-119 |
| BR-84 | Validé | Must | UC-8, UC-10 | BR-84.E1, BR-84.E2, BR-84.E3 | AC-120, AC-155 |
| BR-85 | Validé | Must | UC-8, UC-10, UC-23 | BR-85.E1, BR-85.E2 | AC-121, AC-155, AC-263, AC-303 |
| BR-86 | Validé | Must | UC-10 | BR-86.E1, BR-86.E2, BR-86.E3 | AC-122, AC-123, AC-399 |
| BR-87 | Validé | Should | UC-12 | BR-87.E1, BR-87.E2, BR-87.E3 | AC-124 |
| BR-88 | Validé | Must | UC-12 | BR-88.E1, BR-88.E2, BR-88.E3 | AC-125, AC-126 |
| BR-89 | Validé | Must | UC-14 | BR-89.E1, BR-89.E2, BR-89.E3 | AC-128, AC-129, AC-234, AC-339, AC-407, AC-622, AC-625 |
| BR-90 | Validé | Must | UC-14 | BR-90.E1, BR-90.E2, BR-90.E3 | AC-127 |
| BR-91 | Validé | Must | UC-14 | BR-91.E1, BR-91.E2, BR-91.E3, BR-91.E4, BR-91.E5, BR-91.E6 | AC-132, AC-351, AC-651, AC-663, AC-675 |
| BR-92 | Validé | Should | UC-14 | BR-92.E1, BR-92.E2, BR-92.E3 | AC-148, AC-627, AC-632 |
| BR-93 | Validé | Must | UC-14 | BR-93.E1, BR-93.E2, BR-93.E3 | AC-153 |
| BR-94 | Validé | Must | UC-14 | BR-94.E1, BR-94.E2, BR-94.E3 | AC-133, AC-578, AC-602, AC-675 |
| BR-95 | Validé | Must | UC-14, UC-20 | BR-95.E1, BR-95.E2, BR-95.E3, BR-95.E4 | AC-134, AC-154, AC-162, AC-216, AC-217, AC-582, AC-598, AC-600 |
| BR-96 | Validé | Must | UC-14 | BR-96.E1, BR-96.E2, BR-96.E3 | AC-135, AC-136, AC-283 |
| BR-97 | Validé | Must | UC-14, UC-20 | BR-97.E1, BR-97.E2, BR-97.E3 | AC-137 |
| BR-98 | Validé | Must | UC-5, UC-14 | BR-98.E1, BR-98.E2, BR-98.E3 | AC-138 |
| BR-99 | Validé | Must | UC-14, UC-20 | BR-99.E1, BR-99.E2, BR-99.E3, BR-99.E4, BR-99.E5 | AC-139, AC-578, AC-579, AC-586, AC-607, AC-608, AC-617, AC-619, AC-641 |
| BR-100 | Validé | Should | UC-14 | BR-100.E1, BR-100.E2, BR-100.E3 | AC-140 |
| BR-101 | Validé | Should | UC-14 | BR-101.E1, BR-101.E2, BR-101.E3 | AC-591 |
| BR-102 | Validé | Must | UC-14 | BR-102.E1, BR-102.E2, BR-102.E3 | AC-141, AC-550 |
| BR-103 | Validé | Must | UC-14 | BR-103.E1, BR-103.E2 | AC-142 |
| BR-104 | Validé | Must | UC-14 | BR-104.E1, BR-104.E2, BR-104.E3 | AC-143 |
| BR-105 | Validé | Must | UC-14 | BR-105.E1, BR-105.E2, BR-105.E3, BR-105.E4, BR-105.E5 | AC-144, AC-145, AC-654, AC-679 |
| BR-106 | Validé | Must | UC-14 | BR-106.E1, BR-106.E2 | AC-146, AC-329 |
| BR-107 | Validé | Must | UC-14 | BR-107.E1, BR-107.E2, BR-107.E3, BR-107.E4, BR-107.E5 | AC-147, AC-150, AC-239, AC-343, AC-569, AC-590 |
| BR-108 | Validé | Must | UC-14 | BR-108.E1, BR-108.E2 | AC-148, AC-163, AC-576 |
| BR-109 | Validé | Must | UC-14, UC-20 | BR-109.E1, BR-109.E2, BR-109.E3, BR-109.E4, BR-109.E5 | AC-149, AC-406, AC-566, AC-605 |
| BR-110 | Remplacé par | Must | UC-14 | BR-110.E1, BR-110.E2, BR-110.E3 | AC-150, AC-404 |
| BR-111 | Validé | Must | UC-14 | BR-111.E1, BR-111.E2 | AC-127, AC-151, AC-161 |
| BR-112 | Validé | Must | UC-14 | BR-112.E1, BR-112.E2, BR-112.E3, BR-112.E4, BR-112.E5, BR-112.E6 | AC-127, AC-152, AC-161, AC-344, AC-362, AC-607 |
| BR-113 | Validé | Should | UC-14 | BR-113.E1, BR-113.E2, BR-113.E3 | — |
| BR-114 | Validé | Must | UC-14 | BR-114.E1, BR-114.E2, BR-114.E3, BR-114.E4, BR-114.E5 | AC-127, AC-154, AC-155, AC-627, AC-686 |
| BR-115 | Validé | Must | UC-14 | BR-115.E1, BR-115.E2, BR-115.E3, BR-115.E4 | AC-575, AC-576, AC-615, AC-632 |
| BR-116 | Validé | Must | UC-14 | BR-116.E1, BR-116.E2, BR-116.E3, BR-116.E4, BR-116.E5, BR-116.E6 | AC-156, AC-157, AC-505, AC-506, AC-631 |
| BR-117 | Validé | Must | UC-14 | BR-117.E1, BR-117.E2, BR-117.E3, BR-117.E4 | AC-158, AC-190 |
| BR-118 | Validé | Must | UC-14 | BR-118.E1, BR-118.E2, BR-118.E3, BR-118.E4, BR-118.E5, BR-118.E6, BR-118.E7 | AC-159, AC-411, AC-413, AC-509, AC-510 |
| BR-119 | Validé | Must | UC-14, UC-17 | BR-119.E1, BR-119.E2, BR-119.E3 | AC-160, AC-189 |
| BR-120 | Validé | Must | UC-15 | BR-120.E1, BR-120.E2, BR-120.E3 | AC-164 |
| BR-121 | Validé | Must | UC-15 | BR-121.E1, BR-121.E2, BR-121.E3 | AC-165, AC-520 |
| BR-122 | Validé | Must | UC-15 | BR-122.E1, BR-122.E2, BR-122.E3 | AC-166, AC-588 |
| BR-123 | Validé | Must | UC-15 | BR-123.E1, BR-123.E2, BR-123.E3 | AC-167, AC-168, AC-264, AC-331 |
| BR-124 | Validé | Must | UC-15, UC-24 | BR-124.E1, BR-124.E2, BR-124.E3, BR-124.E4, BR-124.E5, BR-124.E6, BR-124.E7 | AC-170, AC-171, AC-172, AC-173, AC-419, AC-420, AC-421 |
| BR-125 | Validé | Must | UC-15 | BR-125.E1, BR-125.E2 | AC-174 |
| BR-126 | Validé | Must | UC-15 | BR-126.E1, BR-126.E2 | AC-175 |
| BR-127 | Validé | Should | UC-15 | BR-127.E1, BR-127.E2 | AC-176 |
| BR-128 | Validé | Must | UC-17 | BR-128.E1, BR-128.E2, BR-128.E3 | AC-183 |
| BR-129 | Validé | Must | UC-17 | BR-129.E1, BR-129.E2, BR-129.E3, BR-129.E4 | AC-177, AC-178, AC-423 |
| BR-130 | Validé | Must | UC-17 | BR-130.E1, BR-130.E2 | AC-179 |
| BR-131 | Validé | Must | UC-17 | BR-131.E1, BR-131.E2, BR-131.E3 | AC-180, AC-181, AC-186 |
| BR-132 | Validé | Must | UC-17 | BR-132.E1, BR-132.E2 | AC-182 |
| BR-133 | Validé | Should | UC-17 | BR-133.E1, BR-133.E2 | AC-180 |
| BR-134 | Validé | Must | UC-17 | BR-134.E1, BR-134.E2, BR-134.E3 | AC-169, AC-183 |
| BR-135 | Validé | Must | UC-17 | BR-135.E1, BR-135.E2, BR-135.E3 | AC-184, AC-185, AC-186, AC-191, AC-570, AC-571 |
| BR-136 | Validé | Must | UC-17 | BR-136.E1, BR-136.E2, BR-136.E3 | AC-180, AC-187, AC-188, AC-191, AC-570 |
| BR-137 | Remplacé par | Must | UC-18, UC-27 | BR-137.E1, BR-137.E2, BR-137.E3 | — |
| BR-138 | Validé | Must | UC-18, UC-19 | BR-138.E1, BR-138.E2, BR-138.E3, BR-138.E4 | AC-194, AC-195, AC-218, AC-220 |
| BR-139 | Validé | Must | UC-11, UC-18, UC-19, UC-20, UC-21, UC-24 | BR-139.E1, BR-139.E2, BR-139.E3 | AC-196 |
| BR-140 | Validé | Must | UC-18, UC-19 | BR-140.E1, BR-140.E2, BR-140.E3, BR-140.E4 | AC-197, AC-198, AC-233, AC-262, AC-265, AC-314 |
| BR-141 | Validé | Must | UC-18 | BR-141.E1, BR-141.E2, BR-141.E3, BR-141.E4, BR-141.E5 | AC-199, AC-200, AC-201, AC-202, AC-273, AC-279 |
| BR-142 | Validé | Must | UC-18 | BR-142.E1, BR-142.E2, BR-142.E3 | AC-203, AC-204, AC-205 |
| BR-143 | Validé | Should | UC-18 | BR-143.E1, BR-143.E2, BR-143.E3 | AC-206 |
| BR-144 | Validé | Should | UC-18, UC-27 | BR-144.E1, BR-144.E2, BR-144.E3 | AC-192, AC-207 |
| BR-145 | Validé | Should | UC-18, UC-27 | BR-145.E1, BR-145.E2 | AC-208, AC-515 |
| BR-146 | Validé | Must | UC-18 | BR-146.E1, BR-146.E2, BR-146.E3 | AC-209, AC-210, AC-211 |
| BR-147 | Validé | Should | UC-18 | BR-147.E1, BR-147.E2, BR-147.E3 | AC-212 |
| BR-148 | Validé | Should | UC-18 | BR-148.E1, BR-148.E2, BR-148.E3, BR-148.E4, BR-148.E5 | AC-213, AC-214, AC-287, AC-288, AC-608, AC-609, AC-610 |
| BR-149 | Validé | Must | UC-18, UC-22, UC-23 | BR-149.E1, BR-149.E2, BR-149.E3 | AC-215, AC-242, AC-278, AC-335 |
| BR-150 | Validé | Must | UC-19 | BR-150.E1, BR-150.E2, BR-150.E3 | AC-218, AC-219, AC-560 |
| BR-151 | Validé | Must | UC-19 | BR-151.E1, BR-151.E2, BR-151.E3, BR-151.E4 | AC-221, AC-222, AC-223, AC-554 |
| BR-152 | Validé | Must | UC-19 | BR-152.E1, BR-152.E2 | AC-224 |
| BR-153 | Validé | Should | UC-19 | BR-153.E1, BR-153.E2, BR-153.E3, BR-153.E4 | AC-225, AC-226, AC-640 |
| BR-154 | Validé | Must | UC-19 | BR-154.E1, BR-154.E2, BR-154.E3, BR-154.E4, BR-154.E5 | AC-227, AC-228, AC-293 |
| BR-155 | Validé | Must | UC-19 | BR-155.E1, BR-155.E2, BR-155.E3, BR-155.E4, BR-155.E5 | AC-229, AC-230, AC-294, AC-295, AC-346 |
| BR-156 | Validé | Must | UC-19 | BR-156.E1, BR-156.E2 | AC-231 |
| BR-157 | Validé | Must | UC-22, UC-23 | BR-157.E1, BR-157.E2, BR-157.E3, BR-157.E4 | AC-235, AC-236 |
| BR-158 | Validé | Must | UC-22, UC-23 | BR-158.E1, BR-158.E2, BR-158.E3, BR-158.E4, BR-158.E5 | AC-237, AC-238, AC-239, AC-305, AC-568, AC-595 |
| BR-159 | Validé | Must | UC-22, UC-23 | BR-159.E1, BR-159.E2, BR-159.E3, BR-159.E4 | AC-240, AC-241, AC-306 |
| BR-160 | Validé | Must | UC-22, UC-23 | BR-160.E1, BR-160.E2, BR-160.E3 | AC-243 |
| BR-161 | Validé | Must | UC-22, UC-23 | BR-161.E1, BR-161.E2, BR-161.E3, BR-161.E4 | AC-244, AC-245 |
| BR-162 | Validé | Must | UC-22, UC-23 | BR-162.E1, BR-162.E2, BR-162.E3 | AC-235, AC-246, AC-266 |
| BR-163 | Validé | Must | UC-22, UC-23 | BR-163.E1, BR-163.E2 | AC-247 |
| BR-164 | Validé | Should | UC-22, UC-23 | BR-164.E1, BR-164.E2, BR-164.E3 | AC-248, AC-249, AC-307 |
| BR-165 | Validé | Must | UC-22, UC-23 | BR-165.E1, BR-165.E2, BR-165.E3, BR-165.E4 | AC-250, AC-251, AC-252, AC-253, AC-267, AC-316, AC-332, AC-333, AC-334, AC-336, AC-541 |
| BR-166 | Remplacé par | Should | UC-22 | BR-166.E1, BR-166.E2 | AC-254 |
| BR-167 | Validé | Must | UC-22, UC-23 | BR-167.E1, BR-167.E2, BR-167.E3, BR-167.E4, BR-167.E5 | AC-239, AC-255, AC-256, AC-408, AC-593 |
| BR-168 | Validé | Must | UC-22, UC-23 | BR-168.E1, BR-168.E2, BR-168.E3, BR-168.E4, BR-168.E5 | AC-257, AC-258, AC-259, AC-327, AC-354, AC-408, AC-593, AC-594, AC-616, AC-630, AC-647, AC-671 |
| BR-169 | Validé | Must | UC-22, UC-23 | BR-169.E1, BR-169.E2, BR-169.E3 | AC-260, AC-330 |
| BR-170 | Validé | Should | UC-22, UC-23 | BR-170.E1, BR-170.E2 | AC-261, AC-353, AC-650, AC-652 |
| BR-171 | Validé | Should | UC-11, UC-18, UC-19, UC-21 | BR-171.E1, BR-171.E2, BR-171.E3 | AC-268, AC-285, AC-515 |
| BR-172 | Validé | Must | UC-22, UC-23 | BR-172.E1, BR-172.E2 | AC-269 |
| BR-173 | Validé | Must | UC-18, UC-27 | BR-173.E1, BR-173.E2, BR-173.E3, BR-173.E4 | AC-192, AC-193, AC-194, AC-271, AC-272 |
| BR-174 | Validé | Must | UC-18, UC-19 | BR-174.E1, BR-174.E2, BR-174.E3 | AC-271, AC-272, AC-273, AC-585, AC-604, AC-609 |
| BR-175 | Validé | Must | UC-18, UC-19 | BR-175.E1, BR-175.E2 | AC-284 |
| BR-176 | Validé | Must | UC-18, UC-19, UC-20 | BR-176.E1, BR-176.E2, BR-176.E3, BR-176.E4 | AC-280, AC-281, AC-282, AC-283, AC-295, AC-355, AC-402, AC-416, AC-417 |
| BR-177 | Validé | Must | UC-18, UC-19 | BR-177.E1, BR-177.E2, BR-177.E3 | AC-271, AC-277, AC-291, AC-427 |
| BR-178 | Validé | Must | UC-18, UC-19 | BR-178.E1, BR-178.E2, BR-178.E3 | AC-285, AC-286, AC-356 |
| BR-179 | Validé | Must | UC-14, UC-18, UC-19, UC-23 | BR-179.E1, BR-179.E2, BR-179.E3 | AC-270, AC-272 |
| BR-180 | Validé | Must | UC-12, UC-14, UC-18, UC-19, UC-20, UC-23, UC-28 | BR-180.E1, BR-180.E2, BR-180.E3, BR-180.E4 | AC-108, AC-134, AC-136, AC-137, AC-139, AC-149, AC-153, AC-158, AC-275, AC-276, AC-282, AC-288, AC-292, AC-296, AC-299, AC-345, AC-348, AC-350, AC-394, AC-398, AC-400, AC-415, AC-504, AC-518, AC-557, AC-561, AC-562, AC-566, AC-567, AC-583, AC-592, AC-600, AC-606, AC-628, AC-637, AC-660, AC-683 |
| BR-181 | Validé | Must | UC-12, UC-14, UC-18, UC-19, UC-20, UC-23 | BR-181.E1, BR-181.E2, BR-181.E3, BR-181.E4 | AC-137, AC-282, AC-292, AC-297, AC-298, AC-299, AC-308, AC-322, AC-334, AC-504 |
| BR-182 | Validé | Must | UC-18 | BR-182.E1, BR-182.E2, BR-182.E3, BR-182.E4 | AC-276, AC-277, AC-344, AC-345, AC-429 |
| BR-183 | Validé | Must | UC-18 | BR-183.E1, BR-183.E2, BR-183.E3 | AC-274 |
| BR-184 | Validé | Should | UC-14, UC-18 | BR-184.E1, BR-184.E2, BR-184.E3 | AC-162, AC-216, AC-217, AC-270 |
| BR-185 | Validé | Must | UC-18 | BR-185.E1, BR-185.E2, BR-185.E3 | AC-242, AC-278, AC-279, AC-335, AC-641 |
| BR-186 | Validé | Should | UC-18 | BR-186.E1, BR-186.E2 | AC-275 |
| BR-187 | Validé | Must | UC-19 | BR-187.E1, BR-187.E2, BR-187.E3, BR-187.E4, BR-187.E5 | AC-219, AC-291, AC-292, AC-400, AC-401, AC-560, AC-561 |
| BR-188 | Validé | Must | UC-19 | BR-188.E1, BR-188.E2, BR-188.E3, BR-188.E4, BR-188.E5, BR-188.E6 | AC-163, AC-289, AC-290, AC-296, AC-405, AC-554, AC-640, AC-675 |
| BR-189 | Validé | Must | UC-19 | BR-189.E1, BR-189.E2, BR-189.E3, BR-189.E4, BR-189.E5, BR-189.E6, BR-189.E7, BR-189.E8 | AC-290, AC-291, AC-293, AC-294, AC-295, AC-400, AC-401, AC-402, AC-403, AC-408, AC-416, AC-417, AC-418, AC-560, AC-561 |
| BR-190 | Validé | Must | UC-23 | BR-190.E1, BR-190.E2, BR-190.E3, BR-190.E4, BR-190.E5 | AC-300, AC-301, AC-302, AC-303, AC-304, AC-338, AC-358, AC-364, AC-365 |
| BR-191 | Validé | Must | UC-23 | BR-191.E1, BR-191.E2, BR-191.E3 | AC-300, AC-305, AC-338 |
| BR-192 | Validé | Must | UC-23 | BR-192.E1, BR-192.E2, BR-192.E3 | AC-306, AC-307, AC-308, AC-331, AC-332, AC-354, AC-617, AC-649, AC-667 |
| BR-193 | Validé | Must | UC-23 | BR-193.E1, BR-193.E2, BR-193.E3, BR-193.E4 | AC-300, AC-309, AC-310, AC-311, AC-347, AC-683 |
| BR-194 | Validé | Must | UC-23 | BR-194.E1, BR-194.E2, BR-194.E3, BR-194.E4, BR-194.E5 | AC-300, AC-312, AC-347, AC-348, AC-660 |
| BR-195 | Validé | Must | UC-23 | BR-195.E1, BR-195.E2, BR-195.E3 | AC-313, AC-314, AC-340, AC-430, AC-547, AC-656 |
| BR-196 | Validé | Must | UC-23 | BR-196.E1, BR-196.E2, BR-196.E3, BR-196.E4 | AC-315, AC-316, AC-317, AC-318, AC-319, AC-337, AC-339, AC-340, AC-366, AC-655 |
| BR-197 | Validé | Must | UC-23, UC-24 | BR-197.E1, BR-197.E2, BR-197.E3, BR-197.E4 | AC-300, AC-315, AC-317, AC-337, AC-661 |
| BR-198 | Validé | Must | UC-23 | BR-198.E1, BR-198.E2, BR-198.E3 | AC-320, AC-357 |
| BR-199 | Validé | Must | UC-14, UC-23 | BR-199.E1, BR-199.E2, BR-199.E3, BR-199.E4, BR-199.E5 | AC-319, AC-321, AC-322, AC-333, AC-336, AC-648, AC-670, AC-677, AC-688 |
| BR-200 | Validé | Should | UC-23 | BR-200.E1, BR-200.E2, BR-200.E3, BR-200.E4 | AC-323, AC-324, AC-349, AC-524, AC-577, AC-683 |
| BR-201 | Validé | Must | UC-23 | BR-201.E1, BR-201.E2 | AC-325 |
| BR-202 | Validé | Must | UC-22, UC-23 | BR-202.E1, BR-202.E2, BR-202.E3, BR-202.E4 | AC-326, AC-327, AC-594 |
| BR-203 | Validé | Should | UC-22, UC-23 | BR-203.E1, BR-203.E2 | AC-328, AC-512 |
| BR-204 | Validé | Must | UC-14, UC-19, UC-23 | BR-204.E1, BR-204.E3, BR-204.E4, BR-204.E6, BR-204.E8 | AC-230, AC-232, AC-290, AC-294, AC-341, AC-342, AC-343, AC-346, AC-403, AC-404, AC-405, AC-406, AC-407, AC-418, AC-568, AC-569, AC-590, AC-595, AC-640 |
| BR-205 | Validé | Must | UC-23 | BR-205.E1, BR-205.E2, BR-205.E3, BR-205.E4 | AC-347, AC-348, AC-349, AC-350, AC-357, AC-678 |
| BR-206 | Validé | Must | UC-14, UC-23 | BR-206.E1, BR-206.E2, BR-206.E3 | AC-330, AC-351, AC-352, AC-404, AC-678 |
| BR-207 | Remplacé par | Must | UC-23 | BR-207.E1, BR-207.E2, BR-207.E3, BR-207.E4, BR-207.E5, BR-207.E6 | AC-353, AC-354, AC-355, AC-356, AC-616, AC-618, AC-619 |
| BR-208 | Validé | Must | UC-6, UC-23, UC-25 | BR-208.E1, BR-208.E2, BR-208.E3, BR-208.E4 | AC-358, AC-359, AC-360, AC-361 |
| BR-209 | Validé | Must | UC-16 | BR-209.E1, BR-209.E2, BR-209.E3 | AC-363, AC-364, AC-365, AC-366, AC-367, AC-378, AC-390, AC-415 |
| BR-210 | Validé | Should | UC-16 | BR-210.E1, BR-210.E2, BR-210.E3 | AC-368, AC-369 |
| BR-211 | Validé | Must | UC-16 | BR-211.E1, BR-211.E2, BR-211.E3 | AC-363, AC-376, AC-422 |
| BR-212 | Validé | Must | UC-16 | BR-212.E1, BR-212.E2, BR-212.E3 | AC-370, AC-371, AC-393 |
| BR-213 | Validé | Must | UC-16 | BR-213.E1, BR-213.E2 | AC-363, AC-372 |
| BR-214 | Validé | Must | UC-1, UC-10, UC-16, UC-25 | BR-214.E1, BR-214.E2, BR-214.E3 | AC-373, AC-374, AC-384, AC-409, AC-410, AC-528 |
| BR-215 | Validé | Must | UC-16 | BR-215.E1, BR-215.E2, BR-215.E3 | AC-375, AC-376, AC-377, AC-378, AC-392 |
| BR-216 | Validé | Must | UC-16 | BR-216.E1, BR-216.E2, BR-216.E3 | AC-379, AC-380, AC-381, AC-385, AC-508 |
| BR-217 | Validé | Must | UC-16 | BR-217.E1, BR-217.E2, BR-217.E3, BR-217.E4 | AC-372, AC-374, AC-377, AC-382, AC-383, AC-384 |
| BR-218 | Validé | Must | UC-15, UC-16 | BR-218.E1, BR-218.E2 | AC-363, AC-374, AC-383, AC-393 |
| BR-219 | Validé | Must | UC-16 | BR-219.E1, BR-219.E2, BR-219.E3 | AC-383, AC-385, AC-386, AC-387, AC-422 |
| BR-220 | Validé | Should | UC-16 | BR-220.E1, BR-220.E2 | AC-388 |
| BR-221 | Validé | Must | UC-14, UC-16 | BR-221.E1, BR-221.E2 | AC-382, AC-389, AC-390 |
| BR-222 | Validé | Must | UC-15, UC-16 | BR-222.E1, BR-222.E2 | AC-391, AC-412, AC-414 |
| BR-223 | Validé | Must | UC-3, UC-10, UC-14 | BR-223.E1, BR-223.E6 | AC-31, AC-32, AC-33 |
| BR-224 | Remplacé par | Must | UC-14, UC-19, UC-23 | BR-224.E1, BR-224.E2, BR-224.E3, BR-224.E4, BR-224.E5 | — |
| BR-225 | Validé | Must | UC-14, UC-16 | BR-225.E1, BR-225.E2, BR-225.E3, BR-225.E4, BR-225.E5, BR-225.E6 | AC-392, AC-411, AC-412, AC-413, AC-414, AC-415, AC-510, AC-518 |
| BR-226 | Validé | Must | UC-15, UC-17 | BR-226.E1, BR-226.E2, BR-226.E3 | AC-424, AC-425 |
| BR-227 | Validé | Must | UC-18, UC-19, UC-23 | BR-227.E1, BR-227.E2, BR-227.E7 | AC-428, AC-429, AC-540 |
| BR-228 | Validé | Must | UC-2, UC-24 | BR-228.E1, BR-228.E2, BR-228.E3, BR-228.E4 | AC-432, AC-433 |
| BR-229 | Validé | Must | UC-22 | BR-229.E1, BR-229.E2, BR-229.E3 | AC-436, AC-437 |
| BR-230 | Validé | Should | UC-4 | BR-230.E1, BR-230.E2, BR-230.E3 | AC-438, AC-439 |
| BR-231 | Validé | Should | UC-5 | BR-231.E1, BR-231.E2, BR-231.E3, BR-231.E4 | AC-440, AC-441, AC-557 |
| BR-232 | Validé | Should | UC-5 | BR-232.E1, BR-232.E2, BR-232.E3 | AC-442, AC-443 |
| BR-233 | Validé | Should | UC-5, UC-25 | BR-233.E1, BR-233.E2, BR-233.E3 | AC-444, AC-445 |
| BR-234 | Validé | Must | UC-1, UC-5, UC-25 | BR-234.E1, BR-234.E2, BR-234.E3, BR-234.E4 | AC-446, AC-528 |
| BR-235 | Validé | Must | UC-6 | BR-235.E1, BR-235.E2, BR-235.E3 | AC-447, AC-514 |
| BR-236 | Validé | Must | UC-6, UC-10, UC-11, UC-18, UC-19 | BR-236.E1, BR-236.E2, BR-236.E3 | AC-448 |
| BR-237 | Validé | Must | UC-6, UC-23 | BR-237.E1, BR-237.E2, BR-237.E3 | AC-449, AC-450 |
| BR-238 | Validé | Must | UC-6, UC-10, UC-23 | BR-238.E1, BR-238.E2, BR-238.E3 | AC-451, AC-452 |
| BR-239 | Validé | Must | UC-7 | BR-239.E1, BR-239.E2, BR-239.E3 | AC-453, AC-454, AC-564 |
| BR-240 | Validé | Should | UC-7 | BR-240.E1, BR-240.E2, BR-240.E3 | AC-455 |
| BR-241 | Validé | Must | UC-9, UC-10 | BR-241.E1, BR-241.E2, BR-241.E3 | AC-457 |
| BR-242 | Abandonné | Should | UC-9, UC-13 | BR-242.E1, BR-242.E2, BR-242.E3 | AC-458 |
| BR-243 | Abandonné | Should | UC-9 | BR-243.E1, BR-243.E2, BR-243.E3 | AC-459, AC-612 |
| BR-244 | Remplacé par | Must | UC-9, UC-13 | BR-244.E1, BR-244.E2, BR-244.E3 | AC-456, AC-460 |
| BR-245 | Validé | Must | UC-11 | BR-245.E1, BR-245.E2, BR-245.E3 | AC-461, AC-462, AC-463, AC-513 |
| BR-246 | Validé | Must | UC-11 | BR-246.E1, BR-246.E2, BR-246.E3 | AC-464 |
| BR-247 | Validé | Must | UC-11 | BR-247.E1, BR-247.E2, BR-247.E3, BR-247.E4 | AC-465, AC-633, AC-676 |
| BR-248 | Validé | Must | UC-11, UC-20 | BR-248.E1, BR-248.E2, BR-248.E3 | AC-462, AC-466 |
| BR-249 | Validé | Must | UC-11 | BR-249.E1, BR-249.E2, BR-249.E3, BR-249.E4, BR-249.E5 | AC-467, AC-634 |
| BR-250 | Validé | Must | UC-11 | BR-250.E1, BR-250.E2, BR-250.E3 | AC-468, AC-469, AC-611 |
| BR-251 | Abandonné | Must | UC-13 | BR-251.E1, BR-251.E2, BR-251.E3, BR-251.E4 | AC-470, AC-471, AC-472 |
| BR-252 | Abandonné | Should | UC-13 | BR-252.E1, BR-252.E2, BR-252.E3, BR-252.E4 | AC-473, AC-516 |
| BR-253 | Abandonné | Should | UC-13 | BR-253.E1, BR-253.E2, BR-253.E3 | AC-474 |
| BR-254 | Abandonné | Should | UC-13 | BR-254.E1, BR-254.E2, BR-254.E3 | AC-470, AC-475, AC-539 |
| BR-255 | Abandonné | Must | UC-13 | BR-255.E1, BR-255.E2, BR-255.E3 | AC-476, AC-477 |
| BR-256 | Validé | Must | UC-20 | BR-256.E1, BR-256.E2 | AC-478, AC-480 |
| BR-257 | Validé | Should | UC-20 | BR-257.E1, BR-257.E2, BR-257.E3 | AC-481, AC-536, AC-544, AC-549, AC-601 |
| BR-258 | Validé | Must | UC-20 | BR-258.E1, BR-258.E2, BR-258.E3, BR-258.E4 | AC-478, AC-479, AC-642 |
| BR-259 | Validé | Must | UC-20 | BR-259.E1, BR-259.E2, BR-259.E3 | AC-478, AC-479 |
| BR-260 | Validé | Must | UC-20 | BR-260.E1, BR-260.E2 | AC-482 |
| BR-261 | Validé | Must | UC-21 | BR-261.E1, BR-261.E2 | AC-483 |
| BR-262 | Validé | Should | UC-21 | BR-262.E1, BR-262.E2 | AC-484 |
| BR-263 | Validé | Must | UC-21 | BR-263.E1, BR-263.E2, BR-263.E3, BR-263.E4 | AC-485, AC-643 |
| BR-264 | Validé | Must | UC-21 | BR-264.E1, BR-264.E2, BR-264.E3 | AC-485, AC-486, AC-511, AC-525 |
| BR-265 | Validé | Must | UC-10, UC-24 | BR-265.E1, BR-265.E2, BR-265.E3 | AC-490, AC-517, AC-537, AC-553 |
| BR-266 | Validé | Must | UC-24 | BR-266.E1, BR-266.E2, BR-266.E3 | AC-489, AC-537 |
| BR-267 | Validé | Should | UC-24 | BR-267.E1, BR-267.E2 | AC-489 |
| BR-268 | Validé | Should | UC-24 | BR-268.E1, BR-268.E2, BR-268.E3 | AC-487, AC-488, AC-521 |
| BR-269 | Validé | Must | UC-24 | BR-269.E1, BR-269.E2 | AC-488, AC-491 |
| BR-270 | Validé | Must | UC-24 | BR-270.E1, BR-270.E2 | AC-487 |
| BR-271 | Validé | Should | UC-26 | BR-271.E1, BR-271.E2 | AC-492 |
| BR-272 | Validé | Must | UC-26, UC-27 | BR-272.E1, BR-272.E2 | AC-492, AC-493 |
| BR-273 | Validé | Should | UC-26 | BR-273.E1, BR-273.E2 | AC-494 |
| BR-274 | Validé | Must | UC-27 | BR-274.E1, BR-274.E2 | AC-495 |
| BR-275 | Validé | Should | UC-27 | BR-275.E1 | — |
| BR-276 | Validé | Should | UC-27 | BR-276.E1, BR-276.E2 | AC-496 |
| BR-277 | Validé | Must | UC-26, UC-27 | BR-277.E1, BR-277.E2 | AC-497 |
| BR-278 | Validé | Must | UC-28 | BR-278.E1, BR-278.E2, BR-278.E3 | AC-499, AC-500, AC-572 |
| BR-279 | Validé | Must | UC-28 | BR-279.E1, BR-279.E2, BR-279.E3 | AC-499, AC-572 |
| BR-280 | Validé | Must | UC-14, UC-28 | BR-280.E1, BR-280.E2, BR-280.E3 | AC-498 |
| BR-281 | Validé | Should | UC-14, UC-28 | BR-281.E1, BR-281.E2 | AC-501 |
| BR-282 | Validé | Must | UC-28 | BR-282.E1, BR-282.E2 | AC-502 |
| BR-283 | Validé | Must | UC-14, UC-20 | BR-283.E1, BR-283.E2, BR-283.E3 | AC-503, AC-504 |
| BR-284 | Abandonné | Should | UC-13 | BR-284.E1, BR-284.E2, BR-284.E3 | AC-507, AC-508 |
| BR-285 | Validé | Must | UC-21, UC-22, UC-23 | BR-285.E1, BR-285.E2, BR-285.E3 | AC-318, AC-511, AC-512, AC-659 |
| BR-286 | Validé | Must | UC-11, UC-20 | BR-286.E1, BR-286.E2, BR-286.E3, BR-286.E4, BR-286.E5 | AC-513, AC-514, AC-573, AC-676 |
| BR-287 | Validé | Must | UC-15, UC-22, UC-24 | BR-287.E1, BR-287.E5, BR-287.E6 | AC-521 |
| BR-288 | Validé | Must | UC-17 | BR-288.E1, BR-288.E2, BR-288.E3, BR-288.E4 | AC-526, AC-527, AC-570, AC-571 |
| BR-289 | Validé | Must | UC-1, UC-5, UC-6, UC-8, UC-9, UC-10, UC-11, UC-12, UC-21, UC-22, UC-24, UC-26, UC-28 | BR-289.E1, BR-289.E2, BR-289.E3, BR-289.E4 | AC-529, AC-530, AC-545, AC-552, AC-553 |
| BR-290 | Validé | Must | UC-1 | BR-290.E1, BR-290.E2, BR-290.E3, BR-290.E4, BR-290.E5 | AC-531, AC-532, AC-551, AC-552 |
| BR-291 | Validé | Must | UC-10, UC-11 | BR-291.E1, BR-291.E2, BR-291.E3 | AC-533, AC-534 |
| BR-292 | Validé | Must | UC-18, UC-19, UC-22, UC-23 | BR-292.E1, BR-292.E2, BR-292.E3, BR-292.E4 | AC-251, AC-540, AC-541, AC-547, AC-682 |
| BR-293 | Validé | Must | UC-22, UC-23 | BR-293.E1, BR-293.E2, BR-293.E3, BR-293.E4 | AC-542, AC-543 |
| BR-294 | Validé | Must | UC-14, UC-15, UC-16, UC-20 | BR-294.E1, BR-294.E2, BR-294.E3 | AC-535, AC-536 |
| BR-295 | Validé | Must | UC-20, UC-24 | BR-295.E1, BR-295.E2, BR-295.E3 | AC-537, AC-538, AC-539 |
| BR-296 | Validé | Must | UC-14, UC-20, UC-28 | BR-296.E1, BR-296.E2, BR-296.E3 | AC-544, AC-545, AC-546 |
| BR-297 | Validé | Must | UC-14 | BR-297.E1, BR-297.E2, BR-297.E3 | AC-548, AC-550, AC-654, AC-679 |
| BR-298 | Validé | Must | UC-14, UC-20 | BR-298.E1, BR-298.E2, BR-298.E3 | AC-549 |
| BR-299 | Validé | Must | UC-3, UC-4, UC-14 | BR-299.E1, BR-299.E2, BR-299.E3 | AC-32, AC-396 |
| BR-300 | Validé | Must | UC-3, UC-14, UC-25 | BR-300.E1, BR-300.E2, BR-300.E3 | AC-397 |
| BR-301 | Validé | Must | UC-3, UC-4, UC-10, UC-14 | BR-301.E1, BR-301.E2, BR-301.E3 | AC-394, AC-399, AC-439 |
| BR-302 | Validé | Must | UC-3, UC-4, UC-14 | BR-302.E1, BR-302.E2 | AC-395 |
| BR-303 | Validé | Should | UC-3, UC-14, UC-15 | BR-303.E1, BR-303.E2 | AC-32 |
| BR-304 | Validé | Must | UC-18, UC-19, UC-23 | BR-304.E1, BR-304.E2, BR-304.E3, BR-304.E4, BR-304.E5, BR-304.E6 | AC-429, AC-674 |
| BR-305 | Validé | Must | UC-18, UC-19, UC-23 | BR-305.E1, BR-305.E2, BR-305.E3, BR-305.E4 | AC-428, AC-430, AC-644 |
| BR-306 | Validé | Must | UC-18, UC-19 | BR-306.E1, BR-306.E2, BR-306.E3 | AC-431 |
| BR-307 | Validé | Must | UC-15, UC-22, UC-24 | BR-307.E1, BR-307.E2 | AC-521, AC-523, AC-661 |
| BR-308 | Validé | Should | UC-15, UC-21, UC-22, UC-23 | BR-308.E1, BR-308.E2 | AC-524 |
| BR-309 | Validé | Must | UC-15, UC-24 | BR-309.E1, BR-309.E2 | AC-522 |
| BR-310 | Abandonné | Should | UC-13 | BR-310.E1, BR-310.E2, BR-310.E3 | AC-559 |
| BR-311 | Validé | Should | UC-23, UC-28 | BR-311.E1, BR-311.E2, BR-311.E3 | AC-562, AC-577 |
| BR-312 | Validé | Should | UC-28 | BR-312.E1, BR-312.E2 | AC-563 |
| BR-313 | Validé | Must | UC-8, UC-9, UC-10, UC-11 | BR-313.E1, BR-313.E2, BR-313.E3, BR-313.E4 | AC-564, AC-565, AC-611, AC-612 |
| BR-314 | Validé | Should | UC-14 | BR-314.E1, BR-314.E2, BR-314.E3 | AC-575, AC-604, AC-605, AC-606 |
| BR-315 | Abandonné | Should | UC-9, UC-13 | BR-315.E1, BR-315.E2, BR-315.E3, BR-315.E4 | AC-567, AC-592 |
| BR-316 | Validé | Must | UC-14 | BR-316.E1, BR-316.E2 | AC-579, AC-603 |
| BR-317 | Validé | Must | UC-14, UC-15 | BR-317.E1, BR-317.E2, BR-317.E3, BR-317.E4, BR-317.E5 | AC-580, AC-581, AC-599, AC-614, AC-615, AC-635 |
| BR-318 | Validé | Must | UC-14 | BR-318.E1, BR-318.E2, BR-318.E3 | AC-580, AC-582, AC-598, AC-599, AC-600 |
| BR-319 | Validé | Should | UC-14, UC-20 | BR-319.E1, BR-319.E2, BR-319.E3 | AC-583, AC-601, AC-636, AC-637 |
| BR-320 | Validé | Must | UC-14, UC-15 | BR-320.E1, BR-320.E2, BR-320.E3 | AC-584 |
| BR-321 | Validé | Should | UC-14 | BR-321.E1, BR-321.E2, BR-321.E3, BR-321.E4, BR-321.E5, BR-321.E6 | AC-585, AC-602, AC-603, AC-638, AC-682, AC-685 |
| BR-322 | Validé | Should | UC-14, UC-16, UC-20 | BR-322.E1, BR-322.E2, BR-322.E3 | AC-586, AC-613 |
| BR-323 | Validé | Must | UC-10, UC-11, UC-14 | BR-323.E1, BR-323.E2, BR-323.E3 | AC-161, AC-587 |
| BR-324 | Validé | Must | UC-14, UC-15 | BR-324.E1, BR-324.E2, BR-324.E3 | AC-588, AC-614 |
| BR-325 | Validé | Should | UC-10, UC-15, UC-24 | BR-325.E1, BR-325.E2 | AC-589 |
| BR-326 | Validé | Should | UC-9 | BR-326.E1, BR-326.E2 | AC-620 |
| BR-327 | Validé | Should | UC-9, UC-10 | BR-327.E1, BR-327.E2 | AC-621 |
| BR-328 | Validé | Must | UC-14 | BR-328.E1, BR-328.E2, BR-328.E3 | AC-147, AC-622, AC-668 |
| BR-329 | Validé | Must | UC-10, UC-14 | BR-329.E1, BR-329.E2, BR-329.E3 | AC-623, AC-634 |
| BR-330 | Validé | Must | UC-14 | BR-330.E1, BR-330.E2, BR-330.E3 | AC-102, AC-525, AC-624, AC-625, AC-677 |
| BR-331 | Validé | Must | UC-14 | BR-331.E1, BR-331.E2, BR-331.E3 | AC-626, AC-681 |
| BR-332 | Validé | Must | UC-14, UC-21, UC-23 | BR-332.E1, BR-332.E2, BR-332.E3, BR-332.E4, BR-332.E5 | AC-323, AC-330, AC-349, AC-351, AC-525, AC-627, AC-630, AC-638, AC-644, AC-669, AC-678, AC-682, AC-686 |
| BR-333 | Validé | Must | UC-14, UC-20 | BR-333.E1, BR-333.E2, BR-333.E3 | AC-324, AC-352, AC-628, AC-642, AC-643, AC-682, AC-687 |
| BR-334 | Validé | Must | UC-14 | BR-334.E1, BR-334.E2, BR-334.E3 | AC-161, AC-163, AC-629 |
| BR-335 | Validé | Must | UC-14 | BR-335.E1, BR-335.E2, BR-335.E3 | AC-630, AC-662, AC-673 |
| BR-336 | Validé | Must | UC-14 | BR-336.E1, BR-336.E2, BR-336.E3 | AC-631 |
| BR-337 | Validé | Should | UC-15 | BR-337.E1, BR-337.E2 | AC-639 |
| BR-338 | Validé | Must | UC-22, UC-23 | BR-338.E1, BR-338.E2, BR-338.E3, BR-338.E4, BR-338.E5 | AC-235, AC-300, AC-644, AC-645, AC-646, AC-647, AC-662 |
| BR-339 | Validé | Must | UC-14, UC-23 | BR-339.E1, BR-339.E2, BR-339.E3, BR-339.E4, BR-339.E5 | AC-648, AC-649, AC-656, AC-667, AC-668, AC-670, AC-680, AC-682, AC-688 |
| BR-340 | Validé | Must | UC-14, UC-22, UC-23 | BR-340.E1, BR-340.E2, BR-340.E3, BR-340.E4 | AC-248, AC-259, AC-650, AC-651, AC-653, AC-663, AC-664 |
| BR-341 | Validé | Must | UC-14, UC-22, UC-23 | BR-341.E1, BR-341.E2, BR-341.E3, BR-341.E4, BR-341.E5 | AC-307, AC-652, AC-653, AC-654, AC-672, AC-679 |
| BR-342 | Validé | Must | UC-23 | BR-342.E1, BR-342.E2, BR-342.E3 | AC-300, AC-655, AC-656, AC-666 |
| BR-343 | Validé | Should | UC-23, UC-24 | BR-343.E1, BR-343.E2, BR-343.E3 | AC-657, AC-658 |
| BR-344 | Validé | Could | UC-6, UC-22, UC-23 | BR-344.E1, BR-344.E2, BR-344.E3, BR-344.E4 | AC-665, AC-666, AC-667 |
| BR-345 | Validé | Should | UC-14, UC-23 | BR-345.E1, BR-345.E2, BR-345.E3, BR-345.E4, BR-345.E5, BR-345.E6 | AC-669, AC-680, AC-681, AC-684 |
| BR-346 | Validé | Must | UC-14, UC-19, UC-22, UC-23 | BR-346.E1, BR-346.E2, BR-346.E3, BR-346.E4, BR-346.E5 | AC-671, AC-672, AC-679 |
| BR-347 | Validé | Must | UC-14, UC-19 | BR-347.E1, BR-347.E2, BR-347.E3, BR-347.E4 | AC-232, AC-673, AC-674 |
| BR-348 | Validé | Should | UC-14, UC-23 | BR-348.E1, BR-348.E2, BR-348.E3, BR-348.E4 | AC-682, AC-683, AC-684, AC-687 |
| IR-1 | Validé | Should | UC-1, UC-2, UC-3, UC-5, UC-6, UC-8, UC-9, UC-10, UC-11, UC-12, UC-14, UC-17, UC-18, UC-19, UC-20, UC-21, UC-22, UC-24, UC-26, UC-27, UC-28 | IR-1.E1, IR-1.E2, IR-1.E3 | — |
| IR-2 | Validé | Should | UC-1, UC-2, UC-3, UC-8, UC-10, UC-22, UC-25, UC-26 | IR-2.E1, IR-2.E2, IR-2.E3 | — |
| IR-3 | Validé | Should | UC-1, UC-2, UC-3, UC-6, UC-7, UC-8, UC-9, UC-10, UC-11, UC-12, UC-20, UC-22, UC-24, UC-25, UC-26, UC-27 | IR-3.E1, IR-3.E2, IR-3.E3 | — |
| IR-4 | Validé | Must | UC-2, UC-24 | IR-4.E1, IR-4.E2, IR-4.E3 | — |
| IR-5 | Validé | Should | UC-1, UC-6, UC-7, UC-9, UC-10 | IR-5.E1, IR-5.E2, IR-5.E3 | — |
| IR-6 | Validé | Should | UC-1, UC-3, UC-6, UC-8, UC-9, UC-12, UC-25 | IR-6.E1, IR-6.E2, IR-6.E3 | — |
| IR-7 | Validé | Must | UC-1, UC-2, UC-3, UC-8, UC-10, UC-12, UC-14, UC-15, UC-16, UC-17, UC-18, UC-19, UC-20, UC-21, UC-22, UC-23, UC-24, UC-25, UC-26, UC-27, UC-28 | IR-7.E1, IR-7.E2, IR-7.E3 | — |
| IR-8 | Validé | Must | UC-1, UC-2, UC-3, UC-8, UC-10, UC-11, UC-12, UC-14, UC-15, UC-17, UC-18, UC-19, UC-20, UC-21, UC-22, UC-24, UC-25, UC-26, UC-27, UC-28 | IR-8.E1, IR-8.E2, IR-8.E3 | — |
| IR-9 | Validé | Should | UC-1, UC-2, UC-5, UC-6, UC-10, UC-11, UC-12, UC-17, UC-18, UC-19, UC-20, UC-21, UC-22, UC-24, UC-26, UC-27, UC-28 | IR-9.E1, IR-9.E2, IR-9.E3 | — |
| IR-10 | Validé | Should | UC-7, UC-8 | IR-10.E1, IR-10.E2, IR-10.E3 | — |
| IR-11 | Validé | Must | UC-6, UC-9, UC-10, UC-11, UC-18, UC-19, UC-23 | IR-11.E1, IR-11.E2, IR-11.E3 | — |
| IR-12 | Validé | Must | UC-12 | IR-12.E1, IR-12.E2, IR-12.E3 | — |
| IR-13 | Validé | Must | UC-14, UC-15, UC-23, UC-24 | IR-13.E1, IR-13.E2, IR-13.E3 | — |
| IR-14 | Validé | Must | UC-12, UC-14, UC-16, UC-18, UC-19, UC-20, UC-23, UC-28 | IR-14.E1, IR-14.E2, IR-14.E3 | — |
| IR-15 | Validé | Must | UC-16 | IR-15.E1, IR-15.E2, IR-15.E3 | — |
| IR-16 | Validé | Must | UC-6, UC-11, UC-14, UC-15, UC-18, UC-19, UC-20, UC-21, UC-23, UC-24 | IR-16.E1, IR-16.E2, IR-16.E3 | — |
| IR-17 | Validé | Must | UC-17 | IR-17.E1, IR-17.E2, IR-17.E3 | — |
| IR-18 | Validé | Should | UC-15, UC-17 | IR-18.E1, IR-18.E2, IR-18.E3 | — |
| IR-19 | Validé | Must | UC-14, UC-15, UC-18, UC-19 | IR-19.E1, IR-19.E2, IR-19.E3 | — |
| IR-20 | Validé | Must | UC-18, UC-19, UC-20, UC-27 | IR-20.E1, IR-20.E2, IR-20.E3 | — |
| IR-21 | Validé | Must | UC-22 | IR-21.E1, IR-21.E2, IR-21.E3 | — |
| IR-22 | Validé | Must | UC-22, UC-23 | IR-22.E1, IR-22.E2, IR-22.E3 | — |
| IR-23 | Validé | Must | UC-25 | IR-23.E1, IR-23.E2, IR-23.E3 | — |
| IR-24 | Validé | Should | UC-1, UC-6, UC-9, UC-10, UC-11 | IR-24.E1, IR-24.E2, IR-24.E3 | — |
| IR-25 | Validé | Should | UC-9, UC-10 | IR-25.E1, IR-25.E2, IR-25.E3 | — |
| IR-26 | Validé | Must | UC-28 | IR-26.E1, IR-26.E2 | — |
| IR-27 | Validé | Should | UC-10, UC-11 | IR-27.E1, IR-27.E2 | — |

### Scénarios qualité

| Scénario (QS) | Statut | Priorité | Origine | Décisions (ADR) |
|---|---|---|---|---|

### Orphelins

| Élément | Lien manquant |
|---|---|

<!-- spec-contract:matrix:end -->
