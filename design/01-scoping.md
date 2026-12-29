# 01 — Cadrage — nunki

| Statut | Version | Date | Gate |
|---|---|---|---|
| Révisé | 1.2 | 2026-12-28 | G1 : validée le 2026-11-29, révisée le même jour après la relecture de sa pull request (Q1.33 à Q1.37), revalidée le 2026-11-30. Révisé pendant la phase 2, sur les réponses du décideur |

**Sigles et préfixes**, développés une fois pour tout le document : SRC (Source), SH (Stakeholder, partie prenante), BO (Business Objective, objectif métier), C (Constraint, contrainte), H (Hypothesis, hypothèse), R (Risk, risque), OD (Open Decision, décision ouverte), UC (Use Case, cas d'utilisation), AC (Acceptance Criterion, critère d'acceptation), ADR (Architecture Decision Record), IA (intelligence artificielle), HQ (Headquarters, le poste de commandement), API (Application Programming Interface), CI (Continuous Integration, intégration continue), BDD (Behavior-Driven Development), WSL (Windows Subsystem for Linux), uid (user identifier, l'identifiant numérique d'un utilisateur).

> **Ce que décrit `design/`** : le nunki **amélioré**, et non une copie des
> sources (décideur, 2026-11-28, réponse à Q1.6 reformulée). Ces apports y
> concourent :
>
> - **L'existant** est SRC-1 (SRC, Source) : `SPEC.md`, lu au commit
>   `f97749a`. Il dit ce que fait nunki tel qu'il est construit sur `dev` au
>   commit `f97749a`, et non la version 0.2.0 publiée le 2026-11-04 : 53
>   commits la suivent (orchestrateur, 2026-11-29), et les versions exactes,
>   le jeton du projet et `max_work_hours` sont encore sous « [Unreleased] »
>   dans `CHANGELOG.md`. Chaque élément de
>   l'existant est **gardé par défaut**, puisque le décideur est satisfait du
>   résultat du travail de nunki. Chaque élément peut néanmoins changer à
>   n'importe quelle gate.
> - **Les améliorations** viennent des cinq axes que le décideur a énoncés le
>   2026-11-22. Ils sont cités mot pour mot au § 1.
> - **SRC-2**, la discussion du HQ (Headquarters : le poste de commandement)
>   « livraison autonome », **n'est pas une source de vérité**. Le décideur
>   l'a dit : « La mettre comme source de vérité est dangereux ». C'est la
>   première réponse du HQ aux axes 1 à 4, datée du 2026-11-23. Chacune de
>   ses décisions entre ici comme *proposition*, à revalider une par une en
>   phase 2. OD-1 à OD-17 restent ouvertes.
> - **SRC-3** est l'`AGENTS.md` du dépôt, lu au commit `f97749a` : les règles
>   du dépôt (langues, git, preuve, tests, dépendances, ce que nunki ne fait
>   jamais).
> - **Les réponses du décideur du 2026-11-29** aux questions du cadrage
>   (Q1.7 à Q1.25, `STATE.md` § 4) sont reportées ici.
> - **La relecture critique du 2026-11-29** est traitée. Le décideur a
>   répondu le même jour à toutes les questions de G1, Q1.26 à Q1.32.
> - **La relecture de la pull request de G1**, le 2026-11-29, est traitée
>   aussi : le décideur a répondu le même jour à Q1.33 à Q1.37.
>
> Ce que les sources ne disent pas est marqué *proposition IA (intelligence
> artificielle)*, porté comme hypothèse (`H-n`), ou marqué **[seuil à
> fixer]** avec sa décision ouverte (OD, Open Decision). Les questions au
> décideur sont dans `STATE.md` § 4.

## 1. Vision

> **Pour** des développeurs qui confient à des agents de code par IA le
> travail sur leurs dépôts, neufs ou existants, et pour la session
> d'assistant qui seconde chacun d'eux au HQ, **qui** veulent livrer chaque
> fonctionnalité vite, sans avoir à intervenir, avec moins de code à relire,
> et jugée contre une spécification écrite en amont, **nunki** est un
> orchestrateur de missions par IA. Avec lui, la spécification est écrite
> selon le guide de conception et **validée** mécaniquement ; elle est
> découpée en petites tâches, que des agents aux rôles distincts et isolés
> exécutent ; puis le code produit est évalué face à cette spécification,
> avant que la main ne soit rendue.
> **Contrairement à** nunki tel qu'il est construit aujourd'hui, dont le
> résultat satisfait mais dont les missions sont trop longues, et aux outils
> qui isolent un agent sans garantir qu'il ne peut pas pousser, le nunki
> amélioré garde les garanties de l'existant sur les agents : aucune restriction n'y
> repose sur le harnais, et aucun agent n'y pousse, n'y fusionne ni n'y
> accepte un risque. Il y ajoute l'amont et l'aval de la mission.

**Approuvée par le décideur le 2026-11-29 (Q1.26 a), puis amendée par lui le
même jour (Q1.34 a)** : « garde les garanties de l'existant sur les agents »
remplace « garde toutes les garanties de l'existant », puisque la fusion
humaine en était une et que la cible la remplace (périmètre 20). Le texte
amendé est approuvé avec la revalidation de G1, le 2026-11-30. C'est le texte de l'orchestrateur après la
relecture critique. Sources :
- décideur, 2026-11-22 : les cinq axes, ci-dessous ;
- décideur, 2026-11-29 : Q1.7 (la fonctionnalité), Q1.8 (les développeurs
  extérieurs), Q1.21 (le guide), Q1.25 (le contrat de spec) ;
- SRC-1 § 1 ; § 3.2 (« Une restriction ne repose jamais sur le harnais ») ;
  § 5 (les outils existants).

**Les cinq axes du décideur**, cités mot pour mot (décideur, 2026-11-22) :

> « Je suis satisfait avec nunki du résultat du travail, mais son point
> faible est le temps d'une mission. Il manque aussi un principe de base,
> celui de faire évaluer le travail livré avec les spec écrites en amont. Il
> faut aussi avoir un agent pré traitement pour analyser une mission pour la
> découper en petites tâches. C'est un des points les plus importants qui
> fait qu'une mission est trop longue et qu'elle génère trop de lignes de
> code en sortie. Et enfin un point technique, lorsqu'on doit monter des
> conteneurs rust, python, typescript, etc. la version des conteneurs doit
> être fixée en fonction du projet et non de nunki. »
>
> « 1) Un agent qui aide la rédaction des spec. Uncle Bob fait référence à
> "spécification en Gherkin (scénarios « étant donné… quand… alors… ») et le
> plan de recette", alors que moi j'aurais tendance à travailler avec
> ai-driven-software-design, un guide de conception qu'on a créé ensemble. À
> évaluer lequel correspond le mieux pour nous. 2) Un agent pré-traitement
> qui va découper les missions pour avoir des petites tâches. Il doit se
> baser sur le travail de l'agent de rédaction des spec. À toi de me dire si
> cet agent doit être le même que l'agent de rédaction. 3) Pour les agents
> techniques de codage actuels, il faudrait les améliorer au besoin en
> s'inspirant de swarm-forge. 4) Un agent post-traitement qui va évaluer le
> code produit face aux spec. Il va agir comme reviewer technique et qualité.
> 5) Les améliorations de versions de langage pour les conteneurs. »

**Le contrat de spec**, en ses mots (décideur, 2026-11-29, Q1.25) :

> « il faut que ce que je bâtis avec le guide de conception crée une
> structure que nunki peut exploiter »
>
> « Il faut un cadre déterministe que nunki doit pouvoir valider car une
> étape importante c'est qu'on puisse tester et valider la spec. »

**Ce que nunki n'est pas** : un générateur de projets. Il ne crée pas de
dépôt, ne choisit pas de structure, ne pose pas de squelette applicatif.
Amorcer un dépôt vide est une mission parmi d'autres, cadrée par un humain
(SRC-1 en-tête et § 1).

**Problème actuel**

- *Qui le subit* : le décideur, propriétaire des dépôts, et les développeurs
  extérieurs qui installent les versions publiées (décideur, 2026-11-29,
  Q1.8 ; H-5 infirmée).
- *Ce qui ne va pas* : « son point faible est le temps d'une mission ». Une
  mission est trop longue et « génère trop de lignes de code en sortie »,
  faute d'être découpée en petites tâches. Et le travail livré n'est pas
  évalué face à une spécification écrite en amont (décideur, 2026-11-22).
- *Ce que l'on mesure* :
  - sur une mission d'un autre projet du décideur, rejouée : 109 h à
    l'horloge, dont 77 % d'attente de l'humain ou de ses arbitrages. C'est
    une mesure que rapporte SRC-2 (« Le sujet »), à revérifier (OD-20) ;
  - sur sept missions d'un même projet, l'attente humaine faisait 42 % de
    l'horloge (SRC-1 § 7) ;
  - 10 missions sur 50 dépassaient trois retours au codeur (SRC-1 § 4.5).

  L'attente de l'humain pèse donc aussi dans la durée, à côté de la taille
  des missions (H-8). Ces mesures portent sur des missions. BO-1 se mesure
  désormais par fonctionnalité (Q1.7) : elles restent un contexte, pas une
  valeur de départ.
- *Ce qui est déjà réglé* : un installeur qui copiait des fichiers dans le
  dépôt cible a été abandonné. « Chaque règle de propriété était un endroit
  où détruire du travail en silence » (SRC-1 § 1). Et aucun des outils qui
  isolent un agent ne garantit que l'agent ne peut pas atteindre le dépôt
  principal (SRC-1 § 5).

## 2. Parties prenantes (`SH-n`)

| Id | Partie prenante | Couche (produit, système, organisation, environnement) | Intérêt | Influence | Représentant | Statut |
|---|---|---|---|---|---|---|
| SH-1 | Le décideur : propriétaire du projet nunki et des dépôts qu'il orchestre | produit (utilisateur direct) et organisation (il finance, décide et valide) | Des missions plus courtes, qui produisent moins de code, et dont le résultat est jugé contre sa spécification. Il ne veut perdre ni le contrôle ni la qualité du résultat actuel (décideur, 2026-11-22 ; SRC-1 § 2) | Haute | le décideur | Validé |
| SH-2 | La session HQ : l'assistant IA interactif qui supervise pour le décideur | produit (utilisateur direct : un assistant IA, qui n'est pas un agent au sens du glossaire, puisque nunki ne le lance pas) | Savoir à tout moment où en est une mission et quel geste vient ensuite, sans dépendre de son propre contexte, qui se perd. Elle lance, regarde et intervient, mais n'orchestre pas (SRC-1 § 4.2 « Pourquoi un seul verbe », § 4.3). Où tournent l'aide à la spécification et le découpage, dans la session HQ ou dans un agent que nunki lance, se décide en phase 6 (Q1.22) | Moyenne : elle exécute, et ne fait pas ce qui revient à l'humain | le décideur, qui la conduit | Validé |
| SH-3 | Les agents. *Révisé le 2026-12-23* : dans la version cible, l'agent codeur, l'agent code reviewer, l'agent QA et l'agent security (décideur, 2026-12-22, Q2.87, Q2.89), et l'agent arbitre, qui donne son avis, sur appel, sur ce qui reste à trancher en cours de mission (décideur, 2026-12-21, Q2.34 ; 2026-12-22, Q2.93 e) ; l'aide à la spécification et le découpage, deux capacités distinctes (Q1.22 ; axes 1 et 2). Dans l'existant : codeur, intégrateur, agent sécurité (SRC-1 § 2) ; l'intégrateur disparaît, et l'agent code reviewer tient la place de l'agent d'évaluation (axe 4). L'aide à la spécification et le découpage ne sont des agents, au sens du glossaire, que si nunki les lance : leur lieu se décide en phase 6 (Q1.22) | produit (exécutants pilotés par nunki ou par le HQ) | Un cadre clair, et un contrat explicite. Pas de porte qui exige ce que rien n'énonce, car elle « note l'agent sur un secret » (SRC-1 § 2, ligne « commit stage ») | Basse | le décideur, qui porte leurs besoins : ce sont des exécutants logiciels | Validé |
| SH-4 | Les autres humains d'un projet orchestré : l'arbitre désigné d'une mission, le relecteur humain d'une pull request. L'existant les prévoit (SRC-1 § 4.3). Le décideur n'en nomme pas sur ses propres projets (Q1.8, réponse c) ; ils peuvent exister sur ceux des développeurs extérieurs (SH-11) | produit et organisation | Recevoir, à leur nom, les décisions qui leur reviennent : « un arbitrage pour l'un n'est pas un arbitrage pour l'autre » (SRC-1 § 4.3, « `nunki` sait à qui il rend la main ») | Moyenne (*proposition IA* : un arbitre tranche les questions d'une mission) | à identifier, sur les projets de SH-11 | Validé |
| SH-5 | Les projets orchestrés : les dépôts existants du décideur, dont nunki lui-même, et ceux des développeurs extérieurs (SH-11) | système métier | Que rien de nunki n'entre dans leur dépôt hors de ce que l'initialisation y dépose, et qu'aucun travail n'y soit détruit en silence (SRC-1 § 1, § 3.3, § 3.4). Que la version de leur chaîne d'outils soit la leur (axe 5) | Moyenne | le décideur | Validé |
| SH-6 | Les éditeurs de harnais : aujourd'hui celui de Claude Code ; demain OpenCode, Codex ou un autre (SRC-1 § 1) | environnement (fournisseurs) | Leurs conditions d'abonnement et le comportement de leur outil s'imposent au projet (C-2 à C-4) | Haute : un changement de leur outil peut arrêter les missions (R-6) | sans objet | Validé |
| SH-7 | La forge du projet (GitHub) et sa CI (Continuous Integration, intégration continue) | environnement (fournisseurs) | Ne recevoir que des pushes et des pull requests conformes à ses protections. Sa protection de branche tient l'une des restrictions (SRC-1 § 3.2) | Haute | sans objet | Validé |
| SH-8 | Les fournisseurs tiers qu'une mission intègre : API (Application Programming Interface) réelles, paliers de test | environnement (partenaires) | Le respect de leurs conditions d'utilisation : pas de fuzz contre eux (SRC-1 § 2). Un palier de test partagé entre deux missions (SRC-1 § 7) | Moyenne | sans objet | Validé |
| SH-9 | Les lecteurs des pull requests publiées, puisqu'un dépôt se publie | environnement (public) | Lire des pull requests exactes, qui ne les exposent pas au détail d'une faille non corrigée (SRC-1 § 4.5, « Un constat accepté n'est pas un constat corrigé, et la pull request est publiée » ; Q1.29) | Basse | à identifier | Validé |
| SH-10 | Les acteurs hostiles : une dépendance qui injecte un prompt, du code malveillant qui entre dans une mission | environnement (opposants) | Intérêt opposé : faire sortir un agent de son périmètre, ou faire passer un rouge pour un vert (SRC-1 § 4.1 « un prompt injecté par une dépendance » ; SRC-2 « État », à revérifier) | Moyenne (*proposition IA*) | sans objet ; traités en phase 9 | Validé |
| SH-11 | Les développeurs extérieurs qui installent les versions publiées de nunki sur leurs propres dépôts (décideur, 2026-11-29, Q1.8 c) | produit (utilisateurs directs) | Un socle « commun à des gens qui travaillent différemment » (SRC-1 § 3.4). Une installation et une ergonomie qui ne supposent ni le HQ du décideur ni ses projets : ils ont leur propre session HQ (*proposition IA*) | Moyenne (*proposition IA* : leurs retours pèsent sur les versions publiées) | à identifier : aucun n'est nommé | Validé |

### Contexte d'usage (esquisse)

Les utilisateurs finaux sont **des développeurs, le décideur (SH-1) et les
développeurs extérieurs (SH-11), et l'assistant IA qui agit pour chacun d'eux
(SH-2)**, et, sur un projet, les humains qu'il désigne (SH-4). Tous passent
par la ligne de commande, par la forge et par des fichiers. Il n'y a pas d'écran : SRC-1 § 4.2 note que la vue d'ensemble
graphique est « absente de nunki au départ ». **La phase 5 se réduira donc à
l'ergonomie de la ligne de commande** : les verbes et leurs sorties, les codes
de sortie, le geste suivant que chaque verbe nomme, et les fichiers de
mission et de spécification que lisent les humains et les agents.
L'aide à la spécification (axe 1) se fait en dialogue avec l'humain, ce qui
est un usage interactif. Le découpage (axe 2) produit des lots que le
décideur valide avec le cadre. Ce sont deux capacités distinctes, dont le lieu se décide
en phase 6 (Q1.22).

| Groupe d'utilisateurs (SH) | Caractéristiques | Objectifs | Tâches principales | Environnement d'usage |
|---|---|---|---|---|
| SH-1 | Développeur qui maîtrise ses stacks et la ligne de commande | Livrer 2 à 3 fonctionnalités par jour, jugées contre sa spécification, sans intervenir hors incident technique (cible expérimentale, décideur, 2026-11-29, Q1.7) | Dans l'existant : cadrer une mission, arbitrer ce qui sort du cadre, accepter un risque avec sa raison, valider le push et fusionner (SRC-1 § 2). Dans la version cible : rédiger la spécification avec l'aide (axe 1), valider le découpage (axe 2), choisir ce qu'il relit, après la fusion ou par échantillon, puisque relire avant la fusion serait une intervention (BO-9 ; Q1.27 a). Fréquence des interventions : à mesurer par fonctionnalité (OD-20), visée nulle hors incident technique (OD-26) | Sa machine, sous macOS ou sous Linux dans WSL (Windows Subsystem for Linux), et un terminal (SRC-1 § 4.2 bis). Souvent absent : les nuits et les week-ends pèsent dans l'attente mesurée (SRC-1 § 7). Il est interrompu, et répond quand il revient |
| SH-2 | Assistant IA dans une session interactive, sur la machine du décideur ou, au choix du décideur, dans un environnement interactif isolé (SRC-1 § 2). Il perd son contexte, et peut mourir pendant une mission qui dure des heures (SRC-1 § 4.2) | Tenir les missions sans avoir à se souvenir lui-même de leur état | Lancer la vérification, regarder, intervenir (consigne, gel, arrêt, frein d'urgence), transcrire les constats, relire le code et rejouer les preuves, pousser sur l'ordre de l'humain. En continu pendant une mission (SRC-1 § 2, § 4.3, § 4.5) | Ce que nunki dit dans ses propres sorties : son aide, et le geste suivant que chaque verbe nomme (SRC-1 § 4.3, « Il y a deux harnais dans ce flux ») |
| SH-11 | Développeurs qui installent une version publiée sur leurs propres dépôts, avec leur propre abonnement et leur propre jeton de forge (C-1, C-19). Leur aisance et leur nombre ne sont pas connus (*proposition IA* à mesurer) | Ceux de SH-1, sur leurs projets (*proposition IA*) | Installer nunki, initialiser leur dépôt, puis les tâches de SH-1 (SRC-1 § 4.2 `nunki init`) | Leur machine, sous macOS ou sous Linux dans WSL (C-12), avec leur propre session HQ. Sans accès aux fichiers du HQ du décideur : tout ce qu'il leur faut est dans les sorties et la documentation de nunki (*proposition IA*) |
| SH-4 | Humains qu'un projet désigne : l'arbitre d'une mission, le relecteur humain d'une pull request (SRC-1 § 4.3). Leur nombre n'est pas connu (*proposition IA*) | Trancher ce qui leur revient, à leur nom, sans suivre la mission au jour le jour (*proposition IA*) | Lire une remise qui leur est adressée et y répondre (une décision attendue, un risque à accepter) ; relire une pull request sur la forge (SRC-1 § 4.3, § 4.5) | Leur machine et la forge du projet. L'arbitre d'une mission a accès au HQ, et le cadrage le vérifie (*révisé le 2026-12-22*, décideur, Q2.53 a) ; le relecteur d'une pull request peut ne jamais l'ouvrir (*proposition IA*) |

## 3. Objectifs métier (`BO-n`)

**BO-1 est l'objectif de tête** : c'est le point faible que nomme le
décideur. Les objectifs (BO, Business Objective) qui décrivaient une garantie
à garder restent (BO-4, BO-7). Les autres sont fusionnés et passent au statut
*Abandonné*, avec leur ligne et leur identifiant. Une cible ou une échéance
manquante renvoie à OD-19, et une valeur de départ à mesurer à OD-20.

**Une fonctionnalité est un `UC-n`** (cas d'utilisation, Use Case, au sens du
guide). C'est l'unité de BO-1 et de BO-9 (décideur, 2026-11-29, Q1.7). Le
décideur demande de **mesurer d'abord**. Il fixe une **cible
expérimentale** : 2 à 3 fonctionnalités par jour, sans intervention du
décideur, sauf un incident technique (« manque d'espace disque, docker down,
plus de crédit IA, etc. »). OD-26 la confirme après la mesure.

**Conséquence de cette cible.** Dans l'existant, plusieurs gestes de
l'humain sont dus à chaque fonctionnalité : valider le push et fusionner
sur la forge (SRC-1 § 2, § 3.1.1), accepter un risque au-dessus de `LOW`
(SRC-1 § 4.5), trancher une équivalence (SRC-1 § 4.4). Ils compteraient
comme des interventions. Relire le code avant la fusion en est une aussi
(décideur, 2026-11-29, Q1.27 a).

- **La cible est gardée, et la fusion par nunki en fait partie** (décideur,
  2026-11-29, Q1.28 a ; périmètre 20). OD-15 (échéance : phase 6) et OD-17
  (phase 9) restent à trancher avant toute fusion par nunki. OD-5 et OD-8
  le sont depuis le 2026-12-22 (Q2.43 a, Q2.47 a), comme la manière de
  fusionner (UC-23).
- OD-1, OD-3, OD-6 et OD-14 sont tranchées le 2026-12-22 (Q2.34 à
  Q2.50).
- Le décideur reste le point de contrôle par des règles qu'il pose
  d'avance (C-10 ; décideur, 2026-11-29, Q1.31 a, Q1.34 a et Q1.35 a) : la
  spécification validée, le découpage validé, la livraison jusqu'à la
  fusion déclarée pour le projet, et une politique de risque déclarée, qui
  couvre les constats au-dessus de `LOW` et les survivants acceptés tels
  quels (OD-27). Une équivalence n'en demande plus (décideur, 2026-12-22,
  Q2.40 a). Un cas que ces règles ne couvrent pas est un problème majeur,
  et une intervention (Q2.37 a). Aucun agent ne
  pousse, ne fusionne ni n'accepte un risque : nunki n'est pas un agent.

| Id | Objectif | Indicateur | Valeur de départ | Cible | Échéance | Source | Statut |
|---|---|---|---|---|---|---|---|
| BO-1 | **Réduire le délai d'une fonctionnalité.** *Révisé le 2026-11-28*, de la part d'attente à la durée d'une mission ; il reprend BO-2, BO-3 et BO-6. *Révisé le 2026-11-29*, de la mission à la fonctionnalité (Q1.7) | 1) Délai d'une fonctionnalité, de sa spécification validée à sa fusion. 2) Nombre d'interventions du décideur par fonctionnalité, hors incident technique. 3) Attente cumulée par fonctionnalité. 4) Débit : fonctionnalités fusionnées par jour, comptées sur les `UC-n` tels que G2 les valide ; un `UC-n` scindé après G2 ne gonfle pas le compte (Q1.27 a). Ce que compte « par jour », et comment se compte une évolution faite par la phase 13 du guide, qui n'a pas de G2 : OD-26. Pour en voir les causes : 5) les heures de travail de l'outil (repris de BO-6) ; 6) la part des missions au-delà de la borne des retours au codeur (repris de BO-3). D'où part le délai si le découpage se valide après la spécification : OD-26 | [seuil à fixer] : à mesurer par fonctionnalité (OD-20). Pour le contexte, par mission : 109 h dont 77 % d'attente sur une mission rejouée (mesure rapportée par SRC-2, à revérifier) ; 42 % d'attente sur sept missions (SRC-1 § 7) ; 10 missions sur 50 au-delà de trois retours au codeur (SRC-1 § 4.5) | Expérimentale : 2 à 3 fonctionnalités par jour, et 0 intervention du décideur hors incident technique, fusion par nunki comprise (OD-26 ; Q1.28 a). Un cas que les règles déclarées ne couvrent pas compte pour une intervention (C-10 ; OD-27 ; Q1.35 a, Q2.40 a). Délai d'une fonctionnalité : [seuil à fixer] (OD-26 ; Q1.27 a) | [seuil à fixer] : après la mesure (OD-26) ; aucune échéance imposée (Q1.18) | décideur, 2026-11-22 (« son point faible est le temps d'une mission ») ; décideur, 2026-11-29 (Q1.7) ; SRC-1 § 4.5, § 7 ; SRC-2 « Le sujet » | Validé |
| BO-2 | *Abandonné le 2026-11-28*. Fusionné dans BO-1, pour la part d'attente. Il reposait sur la livraison automatique de SRC-2, qui n'est plus qu'une proposition | — | — | — | — | SRC-2 « Le sujet » ; décideur, 2026-11-28 (Q1.6) | Abandonné |
| BO-3 | *Abandonné le 2026-11-28*. Fusionné dans BO-1, pour l'indicateur des retours au codeur | — | — | — | — | SRC-1 § 4.5 | Abandonné |
| BO-4 | Que l'autonomie ne coûte aucune perte de contrôle : c'est une garantie de l'existant, à garder | Nombre de pushes, de fusions ou d'acceptations de risque qui ne viennent ni d'une décision humaine, ni d'une règle que l'humain a déclarée d'avance. Aujourd'hui, la seule règle de ce type est la levée par nunki des constats `LOW` et `INFO` ; la phase 2 peut en ajouter (§ 3, « Conséquence de cette cible ») | [seuil à fixer] : non mesurée (OD-20) | 0 : les restrictions « se lisent comme des invariants : si l'un tombe, le système n'est plus sûr » | En permanence (invariant) | SRC-1 § 3, § 3.1, § 4.5 | Validé |
| BO-5 | *Abandonné le 2026-11-28*. Le parallèle est une capacité de l'existant (SRC-1 § 1), gardée par défaut. Le parallèle par plan est une proposition de SRC-2, pour la phase 2 | — | — | — | — | SRC-1 § 1 ; SRC-2 « En bref » 9 | Abandonné |
| BO-6 | *Abandonné le 2026-11-28*. Fusionné dans BO-1, pour les heures de travail. La consommation reste bornée par l'existant (SRC-1 § 7) | — | — | — | — | SRC-1 § 7 | Abandonné |
| BO-7 | Que ce que nunki livre en vert tienne, sans « vert creux » : c'est une garantie de l'existant, à garder (formulation de l'orchestrateur, approuvée à G1 : Q1.36 a) | Défauts trouvés après la fusion dans le code qu'une mission a livré avec ses portes vertes | [seuil à fixer] : non mesurée (OD-20) | [seuil à fixer] (OD-19) | [seuil à fixer] (OD-19) | SRC-1 § 2 (« le vert creux que ce projet refuse » ; « une preuve incapable d'échouer ne prouve rien ») | Validé |
| BO-8 | Que le travail livré soit conforme à la spécification écrite en amont (axes 1 et 4). *Révisé le 2026-11-29*, après la relecture critique : l'indicateur mesure un effet, et non plus la présence de l'évaluation | Écarts à la spécification trouvés après la fusion, par fonctionnalité (`UC-n`) : un comportement absent, faux ou en trop au regard de ses critères (indicateur de l'orchestrateur, approuvé à G1 : Q1.36 a) | [seuil à fixer] : à mesurer (OD-20). L'évaluation face à la spécification manque à l'existant : « Il manque aussi un principe de base, celui de faire évaluer le travail livré avec les spec écrites en amont » | [seuil à fixer] (OD-19) | [seuil à fixer] (OD-19) | décideur, 2026-11-22 ; relecture critique, 2026-11-29 | Validé |
| BO-9 | Des missions découpées en petites tâches, qui produisent moins de code (axe 2). *Révisé le 2026-11-29* : « trop de lignes » vaut pour deux raisons, ce que le décideur relit et la taille de chaque mission (Q1.7). *Révisé le 2026-12-23* : une mission est un ticket entier, et la petite tâche est un lot, avec sa pull request (décideur, 2026-12-22, Q2.91, et 2026-12-23, Q2.94 a) | 1) Lignes que le décideur choisit de relire par fonctionnalité, après la fusion ou par échantillon : relire avant la fusion serait une intervention (Q1.27 a). 2) Taille de chaque lot, en lignes changées, là où elle se comptait par mission (*proposition IA*, 2026-12-23, d'après Q2.94 a) | [seuil à fixer] : à mesurer sur les missions archivées (OD-20). Le décideur : une mission « génère trop de lignes de code en sortie » | [seuil à fixer] : mesurer d'abord (OD-19) | [seuil à fixer] (OD-19) ; aucune échéance imposée (Q1.18) | décideur, 2026-11-22 ; décideur, 2026-11-29 (Q1.7) | Validé |
| BO-10 | Que la version de la chaîne d'outils d'un environnement d'agent soit celle que le projet épingle, et non celle de nunki (axe 5). *Révisé le 2026-11-29* : il n'est atteint qu'en partie (Q1.24), et sur `dev` seulement. *Révisé le 2026-12-27* (décideur, Q2.101 a) : nunki reconstruit seul l'environnement (Q2.48 a), donc l'indicateur 2 compte les missions arrêtées, et non plus les slots bloqués | 1) Part des stacks dont les versions requises sont lues dans le dépôt du projet, un lancement étant refusé sans version exacte. 2) Nombre de missions arrêtées par un problème d'environnement | 1) Atteint sur `dev` au commit `f97749a` pour les trois stacks : Rust, Python, Next.js (SRC-1 § 4.2 : « Les versions sont celles du dépôt, pas celles du fragment »). Ce n'est pas encore dans une version publiée (`CHANGELOG.md`, « [Unreleased] »). Pas de stack TypeScript sans Next.js. 2) À mesurer (OD-20). Dans l'existant, un slot dont la branche épingle autrement est refusé à son lancement suivant (SRC-1 § 4.2) | 1) Les trois stacks, plus une stack TypeScript sans Next.js. 2) 0 (décideur, 2026-12-27, Q2.101 a) : une branche change sa version épinglée sans arrêter aucune mission du projet (décideur, 2026-11-29, Q1.24 b et c) | [seuil à fixer] (OD-19) ; aucune échéance imposée (Q1.18) | décideur, 2026-11-22 (axe 5) ; décideur, 2026-11-29 (Q1.24) ; SRC-1 § 4.2 ; missions `exact-versions` et `versions-hardening` (journal de SRC-2 § 6) | Validé |
| BO-11 | Qu'aucune mission ne parte sur une spécification invalide : c'est l'effet attendu du contrat de spec (décideur, 2026-11-29, Q1.25). *Révisé le 2026-11-29*, après la relecture critique : l'indicateur mesure un effet | 1) Missions refusées avant leur lancement parce que leur spécification ne passe pas le validateur. 2) Retours au codeur et abandons dont la cause est la spécification, découverte en cours de mission (indicateur de l'orchestrateur, approuvé à G1 : Q1.36 a) | [seuil à fixer] : à mesurer (OD-20). Le contrat manque à l'existant : « Il faut un cadre déterministe que nunki doit pouvoir valider » | [seuil à fixer] (OD-19) | [seuil à fixer] (OD-19). Le contrat lui-même est défini avant la phase 2 (OD-25) | décideur, 2026-11-29 (Q1.25) ; OD-25 ; relecture critique, 2026-11-29 | Validé |

## 4. Périmètre

**Dans le périmètre**

*A. L'existant, gardé par défaut* (SRC-1, nunki tel que construit sur
`dev` au commit `f97749a` ; décideur,
2026-11-28). Chacun de ces points peut changer à une gate.

1. Rendre orchestrable un dépôt **existant**. Rien n'y est écrit hors des
   fichiers d'amorce absents, et aucun manifeste de propriété n'est tenu
   (SRC-1 § 1, § 3.3, § 4.2 `nunki init`).
2. Cadrer une mission et faire valider son cadre par l'humain, puis le
   figer : sa forme (intégration, sécurité), son niveau d'exigence, ses lots,
   ses bornes et son arbitre (SRC-1 § 2, § 4.1, § 4.3).
3. Faire exécuter la mission par trois agents aux rôles distincts : codeur,
   intégrateur, agent sécurité. Ils travaillent seuls, longtemps et en parallèle, sans jamais
   poser de question bloquante, chacun isolé dans un lieu de travail propre à
   sa mission (SRC-1 § 1, § 2, § 3.1.7). *Révisé le 2026-12-23* : dans la
   version cible, codeur, code reviewer, QA et security, et l'agent arbitre
   sur appel (décideur, 2026-12-22, Q2.87, Q2.89, Q2.93 e) ; les missions vont
   côte à côte, les lots d'une mission l'un après l'autre (Q2.91).
4. Tenir les restrictions de SRC-1 § 3.1 sans aucune coopération du harnais
   (SRC-1 § 3.2).
5. Juger chaque mission par des portes de vérification déterministes. Parmi
   elles : la mesure des tests par mutation et la sécurité mécanique (SRC-1
   § 4.4).
6. Itérer de façon automatique et bornée : renvoyer l'échec au codeur,
   rejouer les rôles suivants, rendre la main à l'humain à la borne (SRC-1
   § 2, § 4.5).
7. Donner à l'humain ses gestes : valider, arbitrer, geler, arrêter, tuer,
   abandonner, accepter un risque avec sa raison, renvoyer au codeur,
   reprendre. Pousser et ouvrir la pull request se font sur son ordre (SRC-1
   § 4.2, § 4.3, § 4.5), ou par la livraison qu'il a déclarée d'avance,
   fusion comprise (périmètre 20 ; Q2.36 a).
8. Survivre à la perte de la session HQ, à la veille de la machine et aux
   pannes du harnais, puis reprendre seul (SRC-1 § 4.2 « L'état de `nunki`
   est persisté », § 4.3).
9. Mesurer et borner la consommation : les fenêtres de l'abonnement, les
   limites de chaque mission (jetons, essais et volets, heures de travail),
   plusieurs comptes (SRC-1 § 4.3, § 7 ; *révisé le 2026-12-22*, décideur,
   Q2.70 : les trois limites sont toujours là, et le nombre de runs n'en est
   plus une).
10. Dire l'état d'un dépôt, de ses lieux de travail et de leurs garde-fous,
    y compris ce qui n'a pas pu être vérifié (SRC-1 § 4.2 `nunki check`).
11. Suivre la dette de mutation d'un projet hors mission, et la solder par
    des missions de durcissement (SRC-1 § 4.4, porte 7).
12. Garder au niveau du projet les décisions humaines qui valent au-delà
    d'une mission : les équivalences de mutants, les faux positifs de
    secrets, les dépendances à conserver (SRC-1 § 4.4, portes 7 et 8).
13. Trois stacks pour les projets orchestrés : Rust, Python, Next.js (SRC-1
    § 4.2, « Les trois premières stacks »). Deux plateformes : macOS, et
    Linux sous WSL (SRC-1 § 4.2 bis).

*B. Les améliorations de la version cible* (décideur, 2026-11-22 ; points
19 et 20 : décideur, 2026-11-29). Les
propositions de SRC-2 citées ont été revues en phase 2 (Q2.74 a).

14. **Axe 1** : aider à rédiger, en amont, la spécification d'une
    fonctionnalité et ses critères, en dialogue avec l'humain.
    - La méthode est le guide `ai-driven-software-design`, proportionné à
      la mission par ses deux leviers : sa phase (les phases 1 à 12 pour un
      projet neuf, la phase 13 pour une évolution) et son profil
      (Prototype, Produit ou Critique, principes § 10 du guide). Les
      critères `AC-n` sont en Gherkin anglais. L'option répondue était
      « a) Le guide, proportionné : phases 1 à 12 pour un projet neuf, phase
      13 pour une évolution » (décideur, 2026-11-29, Q1.21) ; le levier du
      profil vient du guide lui-même. Un projet existant sans
      `design/` commence par la transposition (OD-16, Q2.73 a).
    - Proposition gardée (Q2.74 a) : un outil BDD (Behavior-Driven
      Development) que le projet déclare (SRC-2 « En bref » 1 et 3, § 3).
15. **Axe 2** : découper une mission en petites tâches, à partir de la
    spécification.
    - L'aide à la rédaction et le découpage sont **deux capacités
      distinctes**. Le décideur valide le découpage avec le cadre. Où
      tourne chacune, dans la session HQ ou dans un agent que nunki lance,
      se décide en phase 6 (décideur, 2026-11-29, Q1.22).
    - Une mission est un ticket entier, et une « petite tâche » est un lot
      de cette mission, avec sa branche et sa pull request, posées sur
      celles du lot précédent (décideur, 2026-12-22, Q2.91, et 2026-12-23,
      Q2.94 a, qui remplace OD-24 a).
    - Propositions : un élément de backlog INVEST (Independent, Negotiable,
      Valuable, Estimable, Small, Testable) par mission ; ses critères pour
      lots ; une liste DoR (Definition of Ready) ; un plan que l'humain valide
      en une fois (SRC-2 « En bref » 2 et 7, § 3, § 4.4). Le plan de
      plusieurs missions est mis de côté (Q2.94 a).
16. **Axe 3** : améliorer les agents techniques actuels en s'inspirant de
    swarm-forge.
    - Les rôles techniques sont améliorés, et l'intégrateur disparaît : le
      codeur fait le raccordement et les tests d'intégration, et un agent
      QA joue les tests fonctionnels (décideur, 2026-12-22, Q2.87, qui
      revoit Q1.23 : « les trois rôles actuels sont gardés »). Ce que
      swarm-forge confie à un rôle, nunki le confie à une porte partout où
      une mesure peut le vérifier : par exemple, le score CRAP (Change Risk
      Anti-Patterns) et les doublons, plutôt qu'un rôle de nettoyage
      (décideur, 2026-11-29, Q1.23). Les seuils de ces portes sont à fixer
      en phases 2 et 3. Celui de swarm-forge n'est pas repris d'office.
    - Pour mémoire, swarm-forge enchaîne six rôles sous une constitution
      commune : un spécificateur (Gherkin et plan de recette), un codeur en
      TDD (Test-Driven Development) strict, un nettoyeur, un architecte (le
      sens des dépendances), un durcisseur (qui tue les mutants), et une
      assurance qualité qui ne passe que par l'interface. Il mesure la
      qualité par des outils : mutation, score CRAP au plus 6, doublons. Le
      HQ (l'orchestrateur) a lu le dépôt le 2026-11-22, en session, sans en
      noter le commit. La description est à revérifier sur le dépôt avant la
      phase 2 (H-9).
    - Propositions gardées (Q2.74 a) : le codeur écrit d'abord le test, tiré du critère du lot
      et citant son `AC-n` ; rien hors du critère ; des règles de conception
      courtes ; des tests système qui citent leurs `AC-n` (SRC-2 « En bref »
      3, § 3).
17. **Axe 4** : évaluer le code produit face à la spécification, en
    relecteur technique et qualité, après les agents techniques.
    - L'agent code reviewer le fait à chaque lot, et l'agent QA sur la
      fonctionnalité finie (décideur, 2026-12-22, Q2.89, Q2.92).
    - Propositions gardées (Q2.74 a) : une porte d'acceptation jouée par nunki ; un relecteur
      bloquant qui rend `CONFORMS` ou `DEVIATIONS` ; le jugement des
      propositions d'équivalence (SRC-2 « En bref » 4 et 10, § 4.2, § 4.6).
18. **Axe 5** : les versions des chaînes d'outils, fixées par le projet et
    non par nunki. C'est **livré en partie** dans l'existant, pour les trois
    stacks (SRC-1 § 4.2, « Les versions sont celles du dépôt, pas celles du
    fragment »). Restent dans la version cible (décideur, 2026-11-29, Q1.24
    b et c ; BO-10) :
    - une stack TypeScript sans Next.js ;
    - qu'une branche puisse changer sa version épinglée sans bloquer les
      autres slots du projet.
19. **Le contrat de spec** (décideur, 2026-11-29, Q1.25 ; OD-25 ; BO-11) :
    nunki lit et valide mécaniquement une spécification écrite avec le
    guide, et exécute ses critères.
    - Le format est déterministe : identifiants stables, statuts, liens,
      critères `AC-n` en Gherkin exécutables, et un validateur.
    - Il est défini dans le dépôt du guide avant la phase 2, et nunki en est
      le premier consommateur (C-16).
20. **Livrer jusqu'à la fusion**, sans geste du décideur, sous des règles
    qu'il pose d'avance (C-10 ; décideur, 2026-11-29, Q1.28 a, Q1.31 a et
    Q1.34 a ; BO-1).
    - OD-15 et OD-17 restent à trancher avant toute fusion par nunki
      (Q1.28 a) ; OD-5 et OD-8 le sont (décideur, 2026-12-22, Q2.43 a et
      Q2.47 a).
    - La manière de livrer est écrite dans UC-23 (Q2.36 a, Q2.43 à Q2.47).

*C. Propositions de SRC-2 hors des cinq axes, à trancher en phase 2.* Elles
ne sont ni dedans ni dehors tant que la phase 2 ne les a pas tranchées.
SRC-2 les relie à la durée d'une mission, par les 77 % d'attente (BO-1).
Livrer jusqu'à la fusion est dans le périmètre (point 20) : seule la
manière de le faire reste ici, comme proposition. La phase 2 aura aussi à
trancher OD-1, OD-3, OD-6 et OD-14 : c'est fait le 2026-12-22 (§ 3).

- La manière de livrer : jusqu'au niveau que le projet déclare (aucun,
  push, pull request ou fusion), avec une file de fusion. Les points ouverts
  sont OD-1 à OD-8, OD-14, OD-15 et OD-17 (SRC-2 « En bref » 5 et 6, § 4.3,
  § 4.5).
- Le parallèle par plan : une mission par lieu de travail, sur des modules
  différents (SRC-2 « En bref » 9). Mis de côté : plusieurs missions vont
  côte à côte, chacune lancée par le décideur (décideur, 2026-12-23, Q2.94 a).
- Notifier le décideur à chaque arrêt : retenu, c'est UC-16, *Must*
  (décideur, 2026-12-22, Q2.42 a). À chaque arrêt qui attend quelqu'un : OD-2, close (Q2.73 a)
  (SRC-2 « En bref » 11, § 4.7).
- Ce que SRC-2 écarte avec ces points : choisir l'outil BDD du projet,
  imposer un canal de notification, enchaîner une mission dépendante sans
  attendre la fusion (SRC-2 « En bref » 3 et 8, § 4.7).

**Hors périmètre** (exclusions explicites). Les numéros sont ceux du premier
brouillon, gardés stables. Les points 9, 10 et 15 étaient des positions de
SRC-2 : ils sont *Abandonnés* comme exclusions et passent dans la liste C, à
trancher en phase 2.

1. Générer un projet : créer un dépôt, choisir une stack ou une structure,
   poser un squelette applicatif (SRC-1 en-tête et § 1).
2. Un installeur qui copie des fichiers dans le dépôt cible et tient un
   manifeste de propriété : approche abandonnée (SRC-1 § 1 ; § 4.2, « Les
   fragments suivent nunki »).
3. Laisser un agent pousser, fusionner, accepter un risque ou atteindre la
   forge (SRC-1 § 3.1).
4. Qu'un agent rebase la branche d'une mission. Si la base a avancé,
   `nunki push` pousse la branche telle quelle, et la pull request porte le
   conflit, que résout celui qui fusionne (SRC-1 § 4.4, porte 2). *Révisé
   le 2026-12-22* (décideur, Q2.43 a) : dans une livraison par nunki, la
   forge met la branche à jour sans rebase, et sur un conflit le codeur
   intègre la base, dans un lot de correction (Q2.91).
5. Connecter les agents par une clé d'API : l'abonnement seulement (SRC-1
   § 4.3, « L'abonnement, et rien d'autre » ; Q1.12, tranchée).
6. Windows natif (SRC-1 § 4.2 bis).
7. L'observabilité, « volontairement hors du socle » (SRC-1 § 6).
8. Un ordonnanceur de campagnes de mutation : « `nunki` n'a aucun
   ordonnanceur » (SRC-1 § 4.4, porte 7).
9. *Abandonné le 2026-11-28* : « Choisir l'outil BDD du projet ; imposer un
   canal de notification ». C'était une position de SRC-2 (« En bref » 3,
   § 4.7), devenue une proposition de la liste C.
10. *Abandonné le 2026-11-28* : « Enchaîner une mission dépendante sans
    attendre la fusion de celle dont elle dépend ». Position de SRC-2
    (« En bref » 8), passée dans la liste C.
11. Un seuil de sévérité, un délai de grâce ou une date d'expiration sur les
    avis de sécurité : voies écartées (SRC-1 § 4.4, porte 8).
12. Un verbe qui lancerait sur l'hôte la mise à jour d'une base d'avis :
    « écarté pour l'instant » (SRC-1 § 4.4, porte 8).
13. Écrire dans les réglages d'un harnais ; commiter dans un dépôt orchestré
    (SRC-1 § 3.3).
14. Un commit automatique, un rituel de session obligatoire, une porte propre
    à un type de projet (SRC-1 § 3.4).
15. *Abandonné le 2026-11-28* : « Faire des procédures du HQ (l'agent de
    rédaction de la spec, le découpeur) du code de nunki ». Position de
    SRC-2 (§ 6, point 7). Le lieu de ces capacités se décide en phase 6
    (Q1.22).
16. Un nouveau rôle d'agent pour ce qu'une mesure peut vérifier, comme le
    nettoyage ou les doublons : nunki en fait une porte (décideur,
    2026-11-29, Q1.23).

**Plus tard**

1. Un second adaptateur de harnais, « celui qui prouvera que la frontière
   tient » (SRC-1 § 4.3).
2. D'autres forges, comme GitLab : « un fichier à écrire, pas un remaniement »
   (SRC-1 § 4.2, `nunki push`).
3. Un second moteur d'exécution, « cible seconde » (SRC-1 § 4.2, « Le moteur
   de conteneurs est derrière une frontière »).
4. D'autres stacks, et donc l'axe 5 pour d'autres langages : le « etc. » du
   décideur, et Go ou Solidity cités par SRC-1 § 1 et § 4.4, porte 8. La
   stack TypeScript sans Next.js, elle, est entrée dans la version cible
   (Q1.24).
5. Un quatrième rôle, adversaire dédié aux tests, à ouvrir sur un critère
   mesurable (SRC-1 § 2). Le critère est [seuil à fixer] (OD-21).
6. Une isolation plus forte pour le seul rôle qui attaque (SRC-1 § 4.2 ;
   § 5, ligne « bac à sable »).
7. Une vue d'ensemble graphique (SRC-1 § 4.2, « Les slots sont construits par
   nunki »).
8. Une clé d'API pour plusieurs lieux de travail qui saturent la fenêtre, ou
   pour un projet d'équipe : « une décision à reprendre » (SRC-1 § 4.3).
9. Le budget de temps des campagnes, et leur échantillonnage, pour les stacks
   Python et Next.js (SRC-1 § 4.4, « La stack Rust d'abord »).
10. La mesure par nom des survivants de la stack Python (SRC-1 § 4.4,
    « Limites, écrites »).

### Diagramme de contexte métier

Les éléments marqués `(cible)` viennent des axes du décideur. Ceux marqués
`(proposition)` viennent de SRC-2 ; elles ont été revues en phase 2 (Q2.74 a).

```mermaid
flowchart LR
    D(["Décideur (SH-1)"])
    HQ(["Session HQ (SH-2)"])
    AH(["Autres humains : arbitre, relecteur de pull request (SH-4)"])
    SP["Aide à la spécification (cible, axe 1 ; son lieu se décide en phase 6)"]
    DC["Découpage d'une mission en lots (cible, axe 2 ; son lieu se décide en phase 6)"]
    MO["Moteur de conteneurs (existant : Docker)"]
    GU["Guide de conception : contrat de spec (cible, OD-25)"]
    N["nunki"]
    HA["Harnais et abonnement de son éditeur (SH-6)"]
    AG["Agents : codeur, code reviewer, QA, security ; arbitre sur appel (cible) (SH-3)"]
    DP["Dépôt orchestré (SH-5)"]
    F["Forge et CI du projet (SH-7)"]
    FT["Services d'une mission : fournisseurs tiers en palier de test (SH-8)"]
    RP["Registres de paquets et bases d'avis de sécurité"]
    NO["Canal de notification du décideur"]
    LP(["Lecteurs des pull requests (SH-9)"])
    HO(["Acteurs hostiles (SH-10)"])
    AU(["Développeurs extérieurs qui installent nunki (SH-11)"])

    D -->|"rédige la spécification avec"| SP
    GU -->|"méthode et format"| SP
    SP -->|"spécification et critères, au format du contrat"| DP
    GU -->|"format et validateur"| N
    N -->|"valide la spécification, exécute ses critères"| DP
    D -->|"cadre, valide, arbitre, accepte un risque"| N
    D -->|"fusionne la pull request (existant)"| F
    N -.->|"fusionne (cible, Q1.28 a ; manière : UC-23)"| F
    DP -->|"spécification validée"| DC
    D -->|"valide le découpage"| DC
    DC -->|"lots d'une mission"| N
    N -->|"lève et arrête les environnements isolés"| MO
    MO -->|"héberge"| AG
    D -->|"donne ses ordres"| HQ
    HQ -->|"lance, regarde, intervient"| N
    N -->|"rend la main, nomme le geste suivant"| HQ
    N -->|"remet une décision à son nom"| AH
    N -->|"lance un run par lot"| HA
    HA --> AG
    AG -->|"commits, journal, verdict, avis"| N
    N <-->|"lit la base, rapatrie les commits jugés"| DP
    N -->|"pousse et ouvre les pull requests, sur l'ordre de l'humain, donné ou déclaré d'avance"| F
    F -->|"protections, checks de CI"| N
    AG -->|"tests fonctionnels de l'agent QA"| FT
    AG -->|"dépendances déclarées"| RP
    N -.->|"notifie chaque arrêt"| NO
    F --> LP
    AU -->|"installent, cadrent leurs missions"| N
    HO -.->|"injection par une dépendance"| RP
    HO -.->|"code malveillant dans une mission"| DP
```

## 5. Contraintes (`C-n`)

**Externe** : imposée par un tiers, que personne ici ne négocie. **Choisie
par le décideur** : une limite qu'il s'impose ; l'équipe ne la négocie pas,
mais lui peut la changer à une gate (décideur, 2026-11-28). *Révisé le
2026-11-29*, après la relecture critique : C-6 et C-7 sont scindées, et
leur part choisie devient C-18 et C-19.

| Id | Contrainte | Type (budget, délai, légal, technique, organisation) | Source | Négociable ? | Statut |
|---|---|---|---|---|---|
| C-1 | Les agents de code se connectent par l'**abonnement** de l'humain, jamais par une clé d'API. Leur consommation est prise sur les fenêtres de cet abonnement, que la session HQ partage | budget | SRC-1 § 4.3 « L'abonnement, et rien d'autre » ; § 7 ; Q1.12, tranchée (voir le journal de `STATE.md`). Choisie par le décideur | Par le décideur seul : « c'est une décision à reprendre, pas une case à cocher » (SRC-1 § 4.3) ; voir « Plus tard » 8 | Validé |
| C-2 | Un abonnement est borné à la fois sur cinq heures et sur la semaine | technique (fournisseur) | SRC-1 § 4.3 « La consommation de l'abonnement se mesure par ses deux fenêtres » | Non (externe) | Validé |
| C-3 | La connexion sans interface du harnais demande un geste humain, avec un navigateur, une fois par an. Le jeton obtenu est partagé par tous les lieux de travail | technique (fournisseur) | SRC-1 § 4.3, § 7 | Non (externe) | Validé |
| C-4 | En mode sans interface, quand le classifieur du harnais refuse 3 fois de suite ou 20 fois au total, le run se termine | technique (fournisseur) | SRC-1 § 4.3, qui cite la documentation de l'éditeur. Non revérifié pour ce cadrage | Non (externe) | Validé |
| C-5 | Les conditions d'utilisation des fournisseurs tiers interdisent en général de fuzzer leurs API réelles | légal (contractuel) | SRC-1 § 2 (« jamais contre un fournisseur tiers réel ») | Non (externe) | Validé |
| C-6 | Sur un dépôt privé de l'offre gratuite de GitHub, la protection de branche ne peut être ni posée ni lue. *Révisé le 2026-11-29* : le choix de GitHub passe en C-18 | technique (fournisseur) | SRC-1 § 3.2 | Non (externe) | Validé |
| C-7 | Un jeton de forge à portée fine ne vaut que pour les dépôts qu'il nomme. *Révisé le 2026-11-29* : le choix d'un jeton par projet, seul credential, passe en C-19 | technique (fournisseur) | SRC-1 § 4.2 `nunki push` | Non (externe) | Validé |
| C-8 | Agnosticité : rien de ce qui fait la méthode ne dépend d'un harnais. Une stack ne change que des fragments déclarés, jamais le cœur | organisation | SRC-1 § 1, § 3.2. Choisie par le décideur | Par le décideur seul | Validé |
| C-9 | Toute restriction tient sans coopération du harnais. Un garde-fou propre à un harnais n'est qu'un confort | organisation | SRC-1 § 3.2 ; SRC-3 § 8. Choisie par le décideur | Par le décideur seul | Validé |
| C-10 | Le décideur reste le point de contrôle, par des règles qu'il pose d'avance : la spécification validée, le découpage validé, la livraison jusqu'à la fusion, déclarée pour le projet, et une politique de risque déclarée, qui couvre les constats au-dessus de `LOW`, jusqu'à un niveau de gravité, et les survivants acceptés tels quels, dans une limite. Une équivalence n'en demande pas : nunki l'écrit sur l'avis de l'agent arbitre. Un délai de campagne à relever et des services au rendu non approuvé demandent aussi une décision du décideur, prise d'avance ; pour lever un problème majeur, l'arbitre humain peut aussi relever ce délai (BR-286). Un cas que ces règles ne couvrent pas est un problème majeur : il revient à l'arbitre humain, qui est le décideur sauf si le cadre nomme quelqu'un d'autre, et compte pour une intervention. La politique de risque, la livraison déclarée, l'approbation des services et l'ordre de pousser restent au décideur. Aucun agent ne pousse, ne fusionne, n'accepte un risque ni n'atteint la forge. L'avis d'un agent arbitre n'est pas une décision : nunki décide d'après lui, par ces règles. *Révisée le 2026-11-29* (Q1.31 a, Q1.34 a, Q1.35 a). *Précisée le 2026-12-22* (décideur, Q2.34, Q2.35 a, Q2.37 a) : le décideur n'intervient qu'au cadrage, puis sur un problème majeur avant la fusion. *Révisée le 2026-12-22* (décideur, Q2.38 a, Q2.40 a) : une équivalence ne demande plus de règle déclarée. *Précisée le 2026-12-22* (décideur, Q2.63 a) : à qui revient un problème majeur | organisation | SRC-1 § 1, § 3.1 ; décideur, 2026-11-29 (Q1.31 a, Q1.34 a, Q1.35 a). Choisie par le décideur | Par le décideur seul | Validé |
| C-11 | Dans un dépôt orchestré, nunki n'écrit que ce que l'initialisation y dépose quand c'est absent. Les seules autres écritures sont les branches de la mission, une par lot et celle de la fonctionnalité, qu'il y rapatrie du slot pour les pousser. Il n'écrit dans un fichier existant du dépôt qu'avec l'accord du décideur, donné au moment même, et il dit ce qu'il a changé. Il ne supprime aucun fichier qu'il n'a pas créé, et ne tient aucun manifeste de propriété. *Révisée le 2026-12-17* (décideur, Q2.10 a, Q2.12 a) : la règle « jamais dans un fichier existant » était trop stricte ; l'accord du décideur garde les deux protections, rien ne change sans qu'il le voie, et aucun manifeste. *Révisée de nouveau le 2026-12-21* (décideur, Q2.33 b) : la branche de la mission est nommée comme seule exception, plutôt que de lire C-11 comme limitée aux fichiers, ce qui laisserait écrire toute autre référence. *Révisée de nouveau le 2026-12-27* (décideur, Q2.98 a) : « les branches de la mission », au pluriel, puisque chaque lot a la sienne ; la garantie est la même | organisation | SRC-1 § 3.3, § 3.4. Choisie par le décideur | Par le décideur seul | Validé |
| C-12 | Plateformes : macOS, et Linux sous WSL. Windows natif n'est pas une cible | technique | SRC-1 § 4.2 bis. Choisie par le décideur | Par le décideur seul | Validé |
| C-13 | Licence Apache-2.0. Les dépendances viennent du registre public de l'écosystème, sous licence permissive, et aucune n'est tirée d'un dépôt git. En CI, seules les actions de GitHub servent | légal et technique | SRC-3 § 6 et § 7. Choisie par le décideur | Par le décideur seul | Validé |
| C-14 | Langues : les livrables de conception sont en français, et `design/` est publié en français dans le dépôt, par exception ; ses identifiants, ses noms destinés au code et ses critères en Gherkin restent en anglais. Le reste de ce qui atteint la forge est en anglais : le code, la documentation, les commits, les pull requests. `SPEC.md` et les fichiers du HQ sont en français | organisation | SRC-3 § 2 ; décideur, 2026-11-26. L'exception de langue pour `design/` entre au § 2 de SRC-3 dans la pull request de G1 (décideur, 2026-11-29). Choisie par le décideur | Par le décideur seul | Validé |
| C-15 | **Gel strict jusqu'à G12** : aucune mission ne change le comportement que décrit `SPEC.md`, hormis les petites corrections et une correction de sécurité que le décideur approuve (Q1.32 c). À G12, une mission migre vers les identifiants de `design/` les citations `SPEC 4.x` du code, puis `SPEC.md` est supprimé ; l'historique git le garde | délai | décideur, 2026-11-28 (Q1.2) ; décideur, 2026-11-29 (le gel strict ; OD-18, tranchée ; l'exception de sécurité, Q1.32 c). Choisie par le décideur | Par le décideur seul | Validé |
| C-16 | Le format de la spécification, c'est-à-dire le contrat de spec, est défini dans le dépôt du guide de conception, et non dans celui de nunki. nunki en est le premier consommateur, et s'y conforme | technique et organisation | décideur, 2026-11-29 (Q1.25 ; OD-25). Choisie par le décideur | Par le décideur seul | Validé |
| C-17 | Aucun budget au-delà de l'abonnement (C-1), aucune échéance imposée, une équipe d'un humain et de ses agents | budget, délai, organisation | décideur, 2026-11-29 (Q1.18). Choisie par le décideur | Par le décideur seul | Validé |
| C-18 | La forge des projets est GitHub, la seule que l'existant implémente | technique | SRC-1 § 4.2 `nunki push` (« GitHub est le seul implémenté »). Choisie par le décideur | Par le décideur seul ; voir « Plus tard » 2 | Validé |
| C-19 | Un jeton de forge par projet, et c'est le seul credential de forge qui serve : jamais un credential personnel de l'humain | organisation | SRC-1 § 4.2 `nunki push` ; Q1.11, tranchée (voir le journal de `STATE.md`). Choisie par le décideur | Par le décideur seul | Validé |
| C-20 | Les agents tournent dans des conteneurs, et le travail d'une mission est dans git. Les exigences peuvent donc nommer un conteneur, le moteur de conteneurs, une branche ou un commit. Le choix du moteur reste à l'architecture | technique | SRC-1 § 1, § 4.1, § 4.2 ; décideur, 2026-12-22 (Q2.73 a). Choisie par le décideur | Par le décideur seul | Validé |

**Obligations légales** : la question a été posée (Q1.9). Il n'y en a
aucune de plus que C-5, C-13 et les conditions des fournisseurs (C-2 à C-7)
(décideur, 2026-11-29). Les données que nunki garde (identité, journaux du
HQ, jetons, identifiants de test, spécifications) n'appellent donc pas
d'obligation particulière. Leur protection reste un sujet de la phase 9.

Le langage et le moteur d'exécution actuels sont des choix de l'existant,
gardés par défaut et réexaminables en phase 7 : ce ne sont pas des
contraintes (décideur, 2026-11-28 ; Q1.19, caduque).

## 6. Existant

nunki tel qu'il est construit sur `dev` au commit `f97749a`, que SRC-1
décrit, est **l'existant**. La dernière version publiée est la 0.2.0
(2026-11-04) ; plusieurs éléments de l'existant ne sont encore que sur
`dev` (`CHANGELOG.md`, « [Unreleased] »). Chacun de ses
éléments est gardé par défaut et peut changer à une gate (décideur,
2026-11-28).

| Élément existant | Nature (système, données, processus manuel, tableur) | Relation au projet (remplacé, intégré, conservé) | Données à reprendre ? |
|---|---|---|---|
| nunki tel que construit sur `dev` au commit `f97749a` : le binaire, écrit en Rust (environ 49 000 lignes sous `src/`), et ses tests : unitaires, d'intégration, et tests vivants lancés à la main | système | Conservé et amélioré : c'est la base de la version cible | Le code reste en place. 651 lignes sous `src/` citent une section de `SPEC` (mesuré au commit `f97749a` par `git grep -n -E 'SPEC [0-9]' f97749a -- src`, dont on compte les lignes) : une mission les migre vers les identifiants de `design/` à G12 (OD-18, tranchée) |
| `SPEC.md` (SRC-1) : la description de l'existant | document | Remplacé par `design/`. Il est gelé strictement jusqu'à G12 (C-15), puis supprimé une fois les citations du code migrées ; l'historique git le garde (OD-18, tranchée) | Transposé, phase après phase |
| L'axe 5, livré en partie sur `dev`, pas encore dans une version publiée : les versions de la chaîne d'outils lues dans le dépôt du projet, pour les trois stacks (missions `exact-versions` et `versions-hardening`, journal de SRC-2 § 6) | système | Conservé et complété : BO-10, révisé | Non |
| La discussion « livraison autonome » du HQ (SRC-2) | document | Une réserve de propositions pour les axes 1 à 4, revues en phase 2 (Q2.74 a), et non une source de vérité | Ses propositions sont reprises une par une |
| Les homes des projets orchestrés : configuration, état des missions, registres (équivalences, dette de mutation, exceptions de secrets, dépendances à conserver), comptes, consommation | données | Conservés. SRC-1 traite souvent le cas d'« un état écrit par un `nunki` plus ancien » (§ 4.4, § 4.5) | Oui, lus tels quels par la version cible, sans migration (H-7) |
| Les fragments de stack livrés (Rust, Python, Next.js), et ceux qu'un projet a retouchés | données (scripts et fichiers plats du projet) | Conservés, selon la règle « les fragments suivent nunki » (SRC-1 § 4.2) | Oui, ils restent au projet |
| Les fichiers du HQ du décideur : journal, tableau de bord, discussions, petites corrections | processus manuel | Conservés, hors du dépôt (SRC-3 § 2) | Non |
| Les missions archivées et leurs mesures : 50 missions (SRC-1 § 4.5), 662 runs archivés d'un projet (SRC-1 § 7) | données | Conservées. Elles donnent les valeurs de départ des objectifs | À relire pour mesurer BO-1, BO-4, BO-7 et BO-9 (OD-20) |
| `AGENTS.md` (SRC-3) et `CLAUDE.md`, qui en est un lien | document | Conservés. La pull request de G1 y ajoute la note de transition au § 1, l'exception de langue pour `design/` au § 2 et `design/` au § 9, au texte validé par le décideur le 2026-11-29 (Q1.30 a, Q1.37 a ; R-1) | Non |
| La CI du dépôt : tests sur macOS et sur Linux, scan des images, publication des versions | système | Conservée | Non |
| Le guide de conception `ai-driven-software-design` | méthode | Intégré. C'est la méthode de cette conception et celle de l'axe 1 (Q1.21, tranchée). Son dépôt définira le contrat de spec que nunki valide (OD-25, C-16) | Non |
| La spécification en Gherkin et le plan de recette qu'évoque Robert C. Martin | méthode tierce | Non retenue comme méthode à part : le guide en porte les deux artefacts (Q1.21, tranchée). Non lue pour ce cadrage | Non |
| swarm-forge, dépôt public de Robert C. Martin sur la coordination d'agents de code | système tiers | Une inspiration pour l'axe 3, et non une source. nunki garde ses trois rôles, et confie à des portes ce qu'une mesure vérifie (Q1.23, tranchée ; point 16 du périmètre). Lu par le HQ (l'orchestrateur) le 2026-11-22, en session, sans noter le commit ; description à revérifier avant la phase 2 (H-9) | Non |
| Les outils comparés : Vibe Kanban, claude-squad, Conductor et Container Use, écartés ; `AGENTS.md`, `SKILL.md` et MCP (Model Context Protocol), pris | systèmes tiers | Écartés ou pris, selon le verdict de SRC-1 § 5 | Non |

## 7. Hypothèses et risques initiaux

Ils sont consignés dans les registres de `STATE.md`.

- **Hypothèses** : H-1 à H-9.
  - H-1 (SRC-2 dans le périmètre, qui l'emporte sur SRC-1) est *Infirmée*
    (décideur, 2026-11-28).
  - H-2 à H-4 sont ce que SRC-2 § 5 demande de prouver par exécution, si ses
    propositions sont retenues en phase 2.
  - H-5 (le décideur, seul humain) est *Infirmée* (décideur, 2026-11-29,
    Q1.8). H-6 porte sur la durée d'un cycle complet. H-7 porte sur la
    lecture des données existantes.
  - H-8 dit que la taille des missions est une cause principale de leur
    durée.
  - H-9 : la description de swarm-forge est à revérifier sur le dépôt.
- **Risques** : R-1 à R-3, ouverts à l'initialisation, puis R-4 à R-15 :
  - R-4 : l'intégrité du verdict ;
  - R-5 : la saturation de l'abonnement ;
  - R-6 : un changement de l'outil du harnais ;
  - R-7 : la révocation du jeton du harnais ;
  - R-8 : l'agnosticité au harnais non prouvée ;
  - R-9 : la fragilité des outils tiers des portes ;
  - R-10 : la relecture humaine qui disparaîtrait avec une livraison
    automatique ;
  - R-11 : une dette qui ne se résorbe pas seule ;
  - R-12 : des étapes ajoutées en amont et en aval qui allongent la mission
    au lieu de la raccourcir ;
  - R-13 : un agent qui juge (code reviewer, QA) et rendrait un vert creux ;
  - R-14 : la phase 2 qui attend le contrat de spec du guide (OD-25) ;
  - R-15 : la spécification d'un projet orchestré, qu'un agent réécrirait.

## 8. Profil du projet

**Profil retenu** : Produit (décideur, 2026-11-26).

**Justification** : nunki a de vrais utilisateurs, sur des projets réels :
le décideur, sa session HQ (50 missions mesurées, SRC-1 § 4.5), et les
développeurs extérieurs qui installent ses versions publiées (Q1.8). Il a
une durée de vie de plusieurs années : la version 0.2.0 est publiée, et des
versions suivent. L'équipe est petite : un humain et ses agents, sans budget
au-delà de l'abonnement ni échéance imposée (C-17).

Pour mémoire, quatre traits tirent vers *Critique* :

- nunki détient des secrets : le jeton de la forge, celui de l'abonnement,
  les identifiants de test ;
- il tient les garde-fous qui rendent l'autonomie acceptable ;
- une faille pourrait pousser ou fusionner du code non jugé ;
- une faille pourrait aussi faire fuir un secret.

Le profil *Produit* joue déjà la phase 9 (sécurité) en entier. Le décideur a
tranché, et la question n'est pas rouverte.

## 9. Pistes de solution exprimées

Voici l'index des solutions qu'expriment les sources, sans valeur de décision
(règle d'or 11). Le détail reste dans la source, et chaque piste est gardée
pour la phase indiquée. Celles de SRC-1 décrivent l'existant ; celles de
SRC-2 sont des propositions.

- **Phase 6, isolement et périmètre** (existant) :
  - Le lieu de travail d'une mission est un « slot » : un clone local sans
    liens durs, dont l'`origin` est inatteignable, avec des volumes nommés et
    trois profils de conteneur successifs (SRC-1 § 3.2 ; § 4.2, « Slots et
    branches »).
  - Un miroir git, écrit par l'hôte seul. Aucun git n'est lancé dans l'arbre
    du slot (SRC-1 § 3.2 ; § 4.2).
  - Les conteneurs d'agent n'ont aucune capacité et tournent sous l'uid de
    l'hôte. Un pare-feu en sidecar possède l'espace réseau, avec un résolveur
    de noms filtrant, aucune plage privée ouverte et une liste blanche par
    rôle (SRC-1 § 4.1 bis).
  - Le dossier de mission vit au HQ, hors de l'arbre, monté fichier par
    fichier selon le rôle. Son en-tête est figé à la validation (SRC-1 § 4.1).
  - Les services du projet sont relus dans un modèle fermé, puis approuvés
    par leur empreinte (SRC-1 § 3.2 ; § 4.2, règle 1).
- **Phase 6, flux et état** (existant) :
  - Une machine à états unique, `verify`, dont l'état est persisté et
    verrouillé. Chaque mission a un moniteur détaché. La reprise re-dérive
    l'état avant de décider (SRC-1 § 4.2, § 4.3).
  - Les portes 1 à 8 ont leurs mécaniques. Pour la mutation : une campagne,
    puis une contre-épreuve (SRC-1 § 4.4).
  - Le flux, les volets, les tours de sécurité, les levées (SRC-1 § 4.5).
    *Révisé le 2026-12-23* : dans la version cible, chaque lot a son contrôle
    de sécurité, et il n'y a plus de tours (décideur, 2026-12-22, Q2.91,
    Q2.92).
- **Phases 6 et 7, frontières et technologies** (existant) :
  - Les frontières sont des traits : `Harness`, `Spawner`, `Engine`, `Forge`.
    Le premier adaptateur de harnais est Claude Code (SRC-1 § 4.3 ;
    SRC-3 § 6).
  - Un binaire unique écrit en Rust ; Compose, généré à chaque lancement ;
    Docker d'abord (SRC-1 § 4.2, § 4.2 bis).
  - Les versions lues par `versions.txt` et inscrites sur l'image (axe 5,
    SRC-1 § 4.2).
  - Les outils des portes, et les outils écartés (SRC-1 § 4.2, § 4.4, § 5).
- **Phase 9** (existant) :
  - Le push se fait avec le jeton du projet seul, par un git isolé de la
    configuration de l'humain (SRC-1 § 4.2, `nunki push`).
  - Les exceptions de secrets vivent au HQ. La base d'avis est remplie sur
    l'hôte et montée en lecture seule (SRC-1 § 4.4, porte 8).
- **Phases 6 et 8, contrat de spec** (décideur, 2026-11-29) : le format
  déterministe des livrables du guide et son validateur, définis dans le
  dépôt du guide, que nunki lit (OD-25).
- **Phases 2 et 3, axe 3** (décideur, 2026-11-29, Q1.23) : des portes de
  mesure plutôt que des rôles, par exemple le score CRAP et les doublons ;
  leurs seuils sont à fixer.
- **Phases 2 et 6, axes 1 à 4** (propositions de SRC-2, revues en phase 2, Q2.74 a) :
  - l'agent de rédaction et le découpeur, comme procédures du HQ (SRC-2 § 3,
    § 6 point 7). Leur lieu se décide en phase 6 (Q1.22) ;
  - le plan, avec ses verbes `nunki plan …` et un processus de suivi (SRC-2
    § 4.4), mis de côté (Q2.94 a) ;
  - la porte 9, qui lit un rapport Cucumber produit par un fragment
    `acceptance.sh` (SRC-2 § 4.2) ;
  - le relecteur, appelé par `review: agent` (SRC-2 § 4.2, § 4.6), devenu
    l'agent code reviewer (Q2.89).
- **Phase 6, hors axes** (propositions de SRC-2, revues en phase 2, Q2.74 a) : les niveaux
  `delivery.up_to`, la file de fusion par la mise à jour de branche de la
  forge, et `notify` (SRC-2 § 4.3, § 4.5, § 4.7).
- **Phase 2, inspiration** : swarm-forge, pour les règles des rôles et les
  portes de mesure de l'axe 3. À cloner en lecture seule, à un commit noté,
  avant la phase 2 (principes § 16.1.4 ; H-9).
- **Phase 5, ergonomie de la ligne de commande** (existant) : les verbes et
  leur geste suivant nommé ; la ligne et les codes de sortie de
  `mission wait` ; l'étape d'une mission en un mot dans `mission list`
  (SRC-1 § 4.2, § 4.5).

## 10. Contradictions et écarts relevés dans les sources

Chaque contradiction ci-dessous cite ses deux passages (principes § 16.2.6).
Depuis la décision du 2026-11-28, une divergence entre SRC-1 et SRC-2 n'est
plus une contradiction entre deux autorités. C'est **l'existant contre une
proposition** : l'existant tient par défaut, et la proposition est revalidée
en phase 2, sans question en phase 1. Les écarts déjà ouverts ne sont pas
repris ici : OD-10 (la borne des volets), OD-13 (le lieu de la porte 8),
OD-16 (la phase 13).

| N° | Passage A | Passage B | Traitement |
|---|---|---|---|
| 1 | SRC-1 § 3.1.1 : « Le push n'a lieu qu'après validation humaine, et le merge est humain. » | SRC-2 § 4.1 : « C'est `nunki`, sur l'hôte, qui le fait, jusqu'au niveau que le projet déclare (`delivery.up_to`) » | L'existant contre une proposition : phase 2 (Q1.6, tranchée) |
| 2 | SRC-1 § 1 : « un seul geste humain non délégable, la validation du push, et le merge » | SRC-1 § 4.2, « Pourquoi un seul verbe » : « `verify` ne pousse jamais, ne merge jamais, n'accepte aucun risque : ces trois gestes sont à l'humain ». Et SRC-1 § 4.5 : « La levée par `nunki` des seuls `LOW` et `INFO` » | Un écart de rédaction de l'existant. Les gestes de l'humain sont ceux de § 4.2 et § 4.5, et la phrase de § 1 est corrigée dans la transposition. La délégation de la livraison est une proposition de SRC-2, pour la phase 2 (Q1.10, caduque) |
| 3 | SRC-2 § 2 : « C'est `nunki`, sur l'hôte, qui pousse et fusionne, avec le jeton de l'humain, qui n'est jamais monté. » | SRC-1 § 4.2, `nunki push` : « le jeton du projet, et lui seul […] Les credentials personnels de l'humain ne servent jamais, pas même au `git push` » | L'existant tient : le jeton du projet seul (Q1.11, tranchée) |
| 4 | SRC-1 § 4.3, tableau des harnais : « `--bare` […] l'adaptateur passe alors les règles par `--append-system-prompt-file` et n'utilise que la clé d'API » | SRC-1 § 4.3, « L'abonnement, et rien d'autre » : « pas de `--bare` […] l'option d'une clé d'API n'existe pas dans `nunki` » | L'abonnement seul ; la phrase du tableau est retirée dans la transposition (Q1.12, tranchée) |
| 5 | SRC-1 § 2 : « `security: agent` s'impose dès que la mission a des services, une surface exposée […] » | SRC-1 § 2, ligne `rigor` : « Un `prototype` est la forme **code seul** par construction : `mission new`, le démarrage et le recadrage refusent des services ou l'agent sécurité à côté de lui » | Q1.13, renvoyée en OD-28, close le 2026-12-22 (Q2.73 a) : l'obligation l'emporte |
| 6 | SRC-1 § 4.1, tableau des montages, ligne « interactif (HQ) » : « tout `~/.nunki/<projet>/` » | SRC-1 § 4.1, « le HQ du projet » : « Jamais monté dans un conteneur, hormis le dossier de chaque mission ». Et SRC-1 § 4.2, `nunki push` : « Aucun conteneur ne monte le home du projet ni ce fichier » | Q1.14, renvoyée en OD-29 pour la phase 9 |
| 7 | SRC-1 § 4.3, « Les causes du harnais restent à part » : « la fin d'un run du codeur n'est pas encore relue par `nunki` » | SRC-1 § 4.3, « Un run par lot » : « `nunki verify` relit le run du codeur dans cet ordre ». Et SRC-1 § 7 : « le premier run du codeur compris » | Q1.15 a), par défaut : en phase 2, l'orchestrateur relit `verify` et rapporte ce que fait le code, puis la phrase fausse est corrigée dans la transposition |
| 8 | SRC-1 § 4.2, tableau des verbes : « `watch` rend deux états (tourne, fini) plus un troisième que l'humain provoque (gelé) » | SRC-1 § 4.3 : « `watch` a **deux** états, tourne et fini » | Q1.16 a), par défaut : `watch` a trois états (tourne, fini, gelé) |
| 9 | SRC-1 § 4.3 : « […] seuil d'immobilité, garde-fou de durée : cinq paramètres de `nunki.yaml` » | La même phrase en nomme six, et ne donne que cinq valeurs par défaut, « (45, 15, 3, 3 contrôles, 8 h) ». Le plafond d'attente du harnais vaut « six heures » ailleurs dans § 4.3 | Q1.16 a), par défaut : six paramètres, dont le plafond d'attente du harnais à six heures |
| 10 | SRC-1 § 4.4, porte 8, « Exemple réel » : « la section 7 interdit les dépendances git, ce que `deny.toml` applique » | SRC-1 § 7 ne parle pas des dépendances git. La règle est à SRC-3 § 7 | Q1.16 a), par défaut : la règle cite SRC-3 § 7 |
| 11 | SRC-2 « Le sujet » : 77 % d'attente de l'humain, sur une mission rejouée | SRC-1 § 7 : 42 % d'attente humaine, sur sept missions | Ce n'est pas une contradiction : ce sont deux échantillons. Depuis Q1.7, BO-1 se mesure par fonctionnalité, et ces deux mesures par mission ne sont plus qu'un contexte (OD-20) |
| 12 | décideur, 2026-11-22 : le découpage est « un des points les plus importants qui fait qu'une mission est trop longue » | SRC-1 § 7 et SRC-2 « Le sujet » : l'attente de l'humain fait 42 % et 77 % de l'horloge | Ce n'est pas une contradiction : ce sont deux causes de la durée. Leur part respective est à mesurer (H-8, OD-20) |
| 13 | décideur, 2026-11-29 (Q1.7) : 2 à 3 fonctionnalités par jour « sans intervention du décideur sauf incident technique » | SRC-1 § 3.1.1 : « le merge est humain » ; § 4.5 : l'acceptation d'un risque est humaine au-dessus de `LOW` ; § 4.4 : une équivalence est tranchée par le HQ ou l'humain | L'existant contre la cible. La cible est gardée, fusion par nunki comprise (Q1.28 a) : OD-15 et OD-17 restent à trancher avant toute fusion par nunki ; OD-1, OD-3, OD-5, OD-6, OD-8 et OD-14 le sont (décideur, 2026-12-22). L'existant peut changer à une gate (décideur, 2026-11-28) |
| 14 | décideur, 2026-11-29 (Q1.28 a) : la fusion par nunki entre dans la cible, sans geste du décideur | SRC-1 § 3.1.1 : « le merge est humain » ; SRC-3 § 8 : « `nunki push` does, on an explicit human argument » ; C-10, dans sa forme d'avant Q1.31 : « L'humain reste le point de contrôle » | Tranchée pour la cible (décideur, 2026-11-29, Q1.31 a, Q1.34 a et Q1.35 a) : le décideur contrôle par des règles posées d'avance (C-10 ; périmètre 20), et un cas que ses règles ne couvrent pas est une intervention (OD-27) ; une équivalence ne demande plus de règle (Q2.40 a). SRC-1 § 3.1.1 et SRC-3 § 8 décrivent l'existant ; SRC-3 § 8 change avec la mission qui livrera la fusion, après G12 |
