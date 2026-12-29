## Règles posées d'avance, spécification et découpage

### Cas d'utilisation

### UC-6 — Déclarer d'avance ce que nunki peut trancher et livrer seul

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Poser, une fois pour le projet, les règles sous lesquelles nunki accepte un risque ou un survivant tel quel, et livre une mission sans lui demander.
- **Objectifs métier** : BO-1, BO-4
- **Préconditions** : Le dépôt est orchestrable (UC-1).
- **Garanties en cas de succès** : Les règles du décideur sont déclarées pour le projet, hors du dépôt. Il a lu ce que chacune permet, ce que la forge en empêche, et ce qui reste non déclaré, avec sa conséquence. Chaque mission cadrée ensuite les reprend dans son cadre proposé, et les fige quand il la démarre.
- **Garanties minimales** : Seul le décideur déclare (BR-235). Une règle absente ne permet rien : aucun risque au-dessus de `LOW`, aucun survivant accepté tel quel, aucune livraison seule (BR-187, BR-182, BR-190). Une règle qui ne se lit pas n'est jamais lue comme une permission, ni comme une absence (BR-238). Un changement n'élargit jamais ce que nunki peut faire pour une mission déjà démarrée (BR-236, BR-237). Déclarer n'écrit rien dans le dépôt (C-11), et ne change aucune protection de la forge (BR-208).
- **Priorité** : Should (décideur, 2026-12-15, Q2.6) — relâché, chaque risque au-dessus de `LOW`, chaque survivant accepté tel quel et chaque livraison revient au décideur : coûteux pour BO-1, mais visible. Elle reste *Should* (décideur, 2026-12-22, Q2.42 a). Que nunki ne tranche jamais hors d'une règle posée reste une garantie de BO-4.
- **Scénario nominal** :
  1. Le décideur demande ce que nunki peut trancher et livrer seul dans le projet.
  2. Le système montre chaque règle, sa valeur ou son absence, et ce que cela entraîne.
  3. Le décideur déclare le niveau de gravité, et la limite des survivants acceptés tels quels.
  4. Le décideur déclare la livraison : jusqu'où nunki va seul, dans quelles branches cibles, par quelle méthode de fusion, et sur quels checks quand la forge ne les exige pas (BR-190, BR-193). S'il le veut, il déclare aussi les checks que chaque lot attend (BR-339), et la stack de la forge (BR-344).
  5. Le système interroge la forge pour chaque branche cible, et dit celles où la livraison s'arrêtera à la pull request, avec la raison (BR-208).
  6. Le système garde les règles déclarées. Il montre l'ensemble tel qu'il l'a compris, et ce que chaque mission déjà démarrée garde de l'ancien.
- **Extensions** :
  - 2a. Si rien n'est déclaré, alors le système le dit : tout ce qu'une règle aurait couvert est un problème majeur, et rien ne se livre seul (BR-180, BR-190).
  - 3a. Si le décideur veut une autre valeur pour une seule mission, alors il l'écrit dans le cadre de cette mission (UC-10 ; BR-236).
  - 4a. Si la livraison va jusqu'à la fusion sans méthode de fusion, ou sans branche cible, alors le système dit que rien ne sera fusionné, et ce qui manque (BR-190).
  - 4b. Si le décideur cadre des prototypes, ou si le projet n'a pas de spécification, alors ces missions s'arrêtent à la pull request, quelle que soit la livraison déclarée (BR-190, BR-85).
  - 4c. Si le décideur déclare des checks pour les lots, alors le système l'avertit qu'une forge peut n'en lancer aucun sur une pull request qui ne vise pas la base : une mission s'arrêterait alors au plafond d'attente (BR-199, BR-339). S'il déclare aussi la stack de la forge, le système l'avertit qu'un de ces checks peut ne démarrer que par elle (BR-344).
  - 5a. Si la forge ne répond pas, alors la branche est dite non vérifiée, et rien n'y est fusionné tant que ce n'est pas établi (BR-208).
  - 6a. Si une valeur ne se lit pas, ou si le système ne la connaît pas, alors il refuse la déclaration, nomme la valeur et celles qu'il accepte, et garde les règles d'avant (BR-238).
  - 6b. Si la déclaration est interrompue, alors les règles d'avant restent, entières.
  - 6c. Si des missions sont en cours, alors elles gardent la politique de leur cadre figé (BR-236). Une livraison que le décideur réduit ou retire vaut pour elles tout de suite ; une livraison qu'il élargit ne vaut que pour les missions démarrées ensuite (BR-237). Un check des lots retiré n'est plus attendu ; un check ajouté, ou la stack de la forge changée, ne vaut que pour les missions démarrées ensuite (BR-339, BR-344).

Ce qu'une règle citée ailleurs dit déclaré d'avance, réuni ici :

| Déclaration | Ce qu'elle permet | Sans elle | Règles |
|---|---|---|---|
| Niveau de gravité | nunki lève un constat, sur l'avis de l'agent arbitre, jusqu'à ce niveau inclus | `LOW` | BR-187 |
| Limite des survivants acceptés tels quels | nunki en accepte, sur l'avis de l'agent arbitre, jusqu'à ce nombre par mission | aucun | BR-182 |
| Livraison | nunki envoie seul chaque lot terminé, puis la fonctionnalité : jusqu'à leurs pull requests, ou jusqu'à la fusion | rien ne part seul | BR-190, BR-338, BR-157 |
| Branches cibles | nunki fusionne dans ces branches | aucune fusion | BR-190, BR-208 |
| Méthode de fusion | la forge fusionne ainsi | aucune fusion | BR-190 |
| Checks exigés | nunki les attend sur la pull request de la fonctionnalité, quand la forge ne les exige pas elle-même | aucune fusion si la forge n'en exige aucun | BR-193 |
| Checks des lots | le lot suivant attend qu'ils soient verts sur la pull request du précédent | aucune attente | BR-339, BR-345, BR-348 |
| Stack de la forge | rien de plus à trancher ni à livrer : nunki lie seulement les pull requests des lots en une stack sur la forge, quel que soit celui qui ordonne l'envoi | aucun lien, et les mêmes pull requests | BR-344 |
| Délai des campagnes | une campagne dure jusque-là ; seul un recadrage le relève | un délai atteint est tranché par BR-148 | BR-148 |
| Services | une mission lève un rendu approuvé (UC-12), et un service déclaré partagé | aucun service levé | BR-75, BR-117 |

Une équivalence ne demande aucune déclaration (BR-174). Les trois limites d'une mission se fixent au cadrage ; le projet peut en déclarer les valeurs par défaut (BR-67), et le canal de notification se déclare avec le projet (BR-213, BR-214).

Source : périmètre 20 ; C-10 ; glossaire, « Politique de risque ». *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : le niveau de livraison du projet et les branches où nunki peut fusionner (SRC-2 « En bref » 5, § 4.3). Décideur, 2026-12-22 : Q2.35 a (le niveau de gravité), Q2.38 a (la limite des survivants acceptés tels quels, déclarée au cadrage), Q2.40 a (une équivalence ne demande aucune règle), Q2.45 a (la forge est interrogée dès la déclaration ; BR-208), Q2.46 a (la méthode de fusion se déclare avec la livraison ; BR-190), Q2.47 a (un prototype s'arrête à la pull request). *Proposition IA* de l'analyste métier, lot H1 (2026-12-22) : la politique déclarée pour le projet et reprise par chaque cadre, et l'effet d'un changement sur les missions en cours. Q2.72 a (décideur, 2026-12-22) : la limite est un nombre par mission (OD-27, tranchée) ; la forme de la déclaration se conçoit en phase 5. *Révisé le 2026-12-27* (décideur, OD-58 b, Q2.100) ; *Proposition IA* de l'analyste métier, lot R (2026-12-27) : les checks des lots, avec leur avertissement, et la stack de la forge.

### UC-7 — Rédiger la spécification d'une fonctionnalité avec l'aide

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Écrire en amont, en dialogue avec une aide qui suit le guide, la spécification d'une fonctionnalité et ses critères d'acceptation.
- **Objectifs métier** : BO-8, BO-11
- **Préconditions** : Le décideur a une fonctionnalité à décrire. Le projet a une spécification, ou le décideur en commence une. Un projet existant sans spécification en écrit d'abord une par la transposition (1a).
- **Garanties en cas de succès** : La fonctionnalité est écrite dans la spécification du projet, au format du contrat de spec : son cas d'utilisation, ses règles avec leurs exemples, et ses critères d'acceptation. Le décideur a validé chaque élément. La spécification passe le contrat (UC-8), et une mission peut en partir.
- **Garanties minimales** : L'aide ne valide rien à la place du décideur (BR-239). Ce qu'il n'a pas dit reste marqué comme proposé, à fixer ou ouvert (BR-240). nunki n'écrit pas la spécification dans le dépôt, et ne la commite pas (C-11) : le décideur le fait, ou la session HQ sur son ordre. Une spécification en cours d'écriture ne change aucune mission démarrée (BR-62).
- **Priorité** : Should (décideur, 2026-12-15, Q2.6) — relâché, le décideur rédige seul la spécification dont BO-8 et BO-11 ont besoin : coûteux, mais visible.
- **Scénario nominal** :
  1. Le décideur décrit la fonctionnalité qu'il veut.
  2. L'aide lit la spécification du projet, et dit ce que la fonctionnalité y ajoute ou y change.
  3. L'aide pose ses questions, et propose le cas d'utilisation, ses règles, ses exemples et ses critères.
  4. Le décideur répond, corrige, et valide chaque élément.
  5. Le système valide la spécification contre le contrat, et rend ses écarts (UC-8).
  6. Le décideur fait corriger les écarts, valide la gate, et commite la spécification.
- **Extensions** :
  - 1a. Si le projet n'a pas de spécification, alors, pour un projet existant, l'aide passe d'abord par la transposition que décrit le guide : elle écrit la spécification de ce qui existe, et le décideur la valide. Les fonctionnalités suivantes s'y ajoutent ensuite, par la phase du guide prévue pour un projet existant (décideur, 2026-12-22, Q2.73 a). Sans spécification, une mission peut quand même démarrer (BR-84).
  - 2a. Si la fonctionnalité change un élément déjà validé, alors l'aide le nomme, et demande au décideur avant de le changer.
  - 3a. Si une valeur manque, alors l'aide n'en invente aucune : elle la laisse à fixer, ou ouvre une décision (BR-240).
  - 4a. Si le décideur s'arrête avant la fin, alors ce qu'il a validé reste validé, le reste demeure proposé, et la reprise part de là.
  - 5a. Si la spécification ne passe pas, alors aucune mission n'en part, et le décideur lit chaque écart (BR-59 ; IR-10). Un élément encore « Proposé » arrête les missions qui le citent (BR-313).
  - 6a. Si une mission en cours doit suivre la spécification changée, alors le décideur la recadre (UC-11).
  - 6b. Si le décideur ne commite pas la spécification, alors aucune mission ne la lit (BR-83).

Source : périmètre 14 (axe 1 ; décideur, 2026-11-29, Q1.21 et Q1.22) ; C-16 et OD-25 (le contrat de spec) ; OD-16 a (décideur, 2026-12-22, Q2.73 a) : un projet existant sans `design/` passe par la transposition (principes § 16), puis suit la phase 13 du guide. *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : l'aide côté HQ et un outil BDD (Behavior-Driven Development) que le projet déclare (SRC-2 « En bref » 1 et 3, § 3). Où l'aide tourne se décide en phase 6 (Q1.22). Attendre le décideur est voulu ici : c'est le cadrage (Q2.34). *Proposition IA* : la reprise d'une rédaction interrompue.

### UC-8 — Valider une spécification avant toute mission

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Savoir, avant de lancer une mission, si la spécification dont elle part passe le contrat de spec, et qu'aucune mission ne parte sur une spécification invalide.
- **Objectifs métier** : BO-11
- **Préconditions** : Le dépôt est orchestrable (UC-1).
- **Garanties en cas de succès** : Le décideur sait si la spécification passe le contrat de spec, sous quelle version du contrat, et sur quelle version de la spécification. Chaque écart est nommé avec l'élément qu'il vise. Une mission ne démarre que sur une spécification qui a franchi G2, lue au commit d'où part la mission (décideur, 2026-12-19, Q2.21). Elle est jugée, jusqu'à sa fin, sur la spécification validée à son démarrage, jamais sur celle de l'arbre (R-15). Un projet sans spécification démarre quand même une mission : son cadre note l'absence, la montre, et nunki ne va pas plus loin que la pull request (décideur, 2026-12-19, Q2.22).
- **Garanties minimales** : Aucune mission ne démarre sur une spécification qui ne passe pas le contrat, ni sur une spécification que le système n'a pas pu valider jusqu'au bout (BO-11). Aucune ne démarre sur un critère, un cas ou une règle qu'elle cite et que le décideur n'a pas validé (BR-313 ; décideur, 2026-12-22, Q2.68 a). Une modification qui n'est pas commitée n'entre jamais dans la spécification d'une mission (décideur, 2026-12-19, Q2.21). Une spécification qui déclare une version du contrat que le système ne connaît pas, ou qui n'en déclare aucune, ne passe pas (OD-25). Valider ne change rien dans le dépôt (C-11).
- **Priorité** : Must (décideur, 2026-12-15, Q2.6) — relâché, une mission partirait sur une spécification invalide, ce que BO-11 exclut, et l'erreur ne se verrait qu'au jugement du code.
- **Scénario nominal** :
  1. Le décideur demande de valider la spécification du projet.
  2. Le système lit la version du contrat de spec que la spécification déclare.
  3. Le système valide la spécification contre le contrat de cette version.
  4. Le système dit si elle passe, sous quelle version du contrat, et sur quelle version de la spécification. Il nomme chaque écart avec l'élément qu'il vise, et dit s'il est bloquant.
  5. Le décideur démarre une mission qui part de cette spécification (UC-10).
  6. Le système valide de nouveau la spécification, telle que la porte le commit d'où part la mission, et fige pour la mission la version qu'il a validée (décideur, 2026-12-19, Q2.21).
  7. Le système juge la mission, jusqu'à sa fin, sur cette spécification figée (UC-14).
- **Extensions** :
  - 1a. Si le projet n'a pas de spécification, alors une mission démarre quand même. Son cadre note l'absence de spécification, et la mission la montre. nunki ne la mène pas plus loin que la pull request (décideur, 2026-12-19, Q2.22). Pour en avoir une, un projet existant passe d'abord par la transposition (UC-7, 1a).
  - 2a. Si la spécification déclare une version du contrat que le système ne connaît pas, ou n'en déclare aucune, alors le système la dit invalide. Il nomme la version déclarée, ou son absence, et les versions qu'il connaît.
  - 3a. Si un fichier de la spécification ne se lit pas, alors le système la dit non validée, et nomme le fichier avec la raison. Il ne la dit jamais valide.
  - 3b. Si la validation est interrompue (le décideur l'arrête, la machine se met en veille), alors aucun verdict n'est rendu, et rien n'est tenu pour validé. La rejouer valide de nouveau.
  - 4a. Si la validation ne rend que des avertissements, alors la spécification passe, et le système nomme chaque avertissement (contrat de spec § 2.3).
  - 4b. Si la validation rend un écart bloquant, alors la spécification ne passe pas.
  - 4c. Si la spécification n'a pas franchi G2, par exemple parce qu'un cas n'a pas de critère, alors elle ne passe pas pour une mission, même si la validation ne rend aucun écart bloquant aux gates d'avant (décideur, 2026-12-19, Q2.21).
  - 5a. Si la spécification a changé depuis sa dernière validation, alors le démarrage ne compte pas sur cette validation : il valide la spécification telle que la porte le commit d'où part la mission.
  - 6a. Si la spécification ne passe pas le contrat au démarrage, alors le système refuse de démarrer la mission, et nomme chaque écart bloquant. La mission reste non démarrée.
  - 6d. Si un critère que cite la mission, ou un cas ou une règle qu'il vérifie, n'est pas « Validé », alors le système refuse de démarrer la mission, et nomme chaque élément (BR-313).
  - 6b. Si deux missions démarrent en même temps sur la même spécification, alors chacune la valide, et fige pour elle seule la version qu'elle a validée.
  - 6c. Si le dépôt du décideur porte des modifications de la spécification qui ne sont pas commitées, alors le démarrage ne les lit pas : il lit la spécification au commit d'où part la mission (décideur, 2026-12-19, Q2.21).
  - 7a. Si la spécification change pendant la mission, dans l'arbre du slot ou sur la base, alors la mission reste jugée sur sa spécification figée. Si le décideur veut qu'une mission en cours suive une spécification changée, alors il la recadre (UC-11) (décideur, 2026-12-19, Q2.21).

Source : périmètre 19 (décideur, 2026-11-29, Q1.25 : « nunki lit et valide mécaniquement une spécification écrite avec le guide, et exécute ses critères ») ; BO-11 (« Missions refusées avant leur lancement parce que leur spécification ne passe pas le validateur ») ; C-10 (la spécification validée, une règle posée d'avance) ; C-16 ; OD-25 (tranchée a : « nunki refusant une spécification d'une version qu'il ne connaît pas ») ; R-15 (« faire juger la mission sur la spécification figée et validée au lancement, non sur celle de l'arbre ») ; OD-16 a (décideur, 2026-12-22, Q2.73 a) ; contrat de spec, version 1.1, § 2 (points 1 et 3 : « Un outil doit refuser une conception dont il ne connaît pas le `spec_format`, ou qui n'en déclare aucun » ; « Un avertissement […] ne change jamais le code de sortie »), § 10 et § 11 (codes de sortie). SRC-1 ne valide aucune spécification : c'est une capacité nouvelle. Par analogie, SRC-1 § 4.1 (règle 2) fige le cadre et ne le relit jamais. Décideur, 2026-12-19, Q2.21 (« Elle a passé G2, la gate où tu valides les cas, les règles et les critères. nunki la lit dans le commit d'où part la mission, pas dans les fichiers en cours d'édition. La changer en cours de mission passe par un recadrage ») et Q2.22 (« La mission démarre quand même. L'absence de spec est notée dans le cadre et affichée, et nunki ne va pas plus loin que la pull request » ; *proposition de SRC-2*, « Une mission sans `AC-n` […] ne va pas au-delà de `pull_request` »).

### UC-9 — Découper une mission en lots et faire relire le découpage

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Obtenir, à partir de la spécification d'une fonctionnalité, des lots que le décideur relit, corrige, puis valide avec le cadre de la mission.
- **Objectifs métier** : BO-9, BO-1
- **Préconditions** : La spécification de la fonctionnalité a franchi G2, et elle est commitée (UC-8 ; BR-59, BR-83). La mission a son dossier et un cadre proposé (UC-10, étape 2).
- **Garanties en cas de succès** : Le cadre de la mission porte ses lots, dans l'ordre, chacun avec sa description et les critères qu'il sert. Chaque critère de la fonctionnalité est dans un lot, ou nommé comme laissé hors du découpage. Les remarques de l'agent code reviewer sont lisibles à côté. Rien n'est encore validé : le décideur valide le cadre et le découpage en une fois, au démarrage (UC-10, étape 4).
- **Garanties minimales** : Aucun lot ne part d'un découpage que le décideur n'a pas validé (C-10 ; BR-68). Aucun critère n'est perdu en silence (BR-241). Le découpage ne change ni la spécification, ni le dépôt. Une proposition ou une relecture qui manque ne bloque pas le cadrage : le décideur découpe à la main.
- **Priorité** : Should (décideur, 2026-12-15, Q2.6) — relâché, le décideur découpe à la main, ou la mission n'a qu'un gros lot (BO-9) : coûteux, mais visible.
- **Scénario nominal** :
  1. Le décideur demande de découper la mission qu'il cadre.
  2. Le système valide la spécification, au commit que la mission lirait maintenant (BR-83).
  3. Une IA estime la charge, et propose les lots, dans l'ordre : pour chacun, un titre, une description, les critères qu'il sert et sa charge estimée (BR-326).
  4. Le système vérifie que chaque critère est couvert (BR-241), puis fait lire le découpage une fois par l'agent code reviewer (BR-327).
  5. Le système montre le découpage : les lots, leurs critères, leur charge, les critères laissés dehors et les remarques de l'agent code reviewer (IR-25).
  6. Le décideur corrige le découpage, et le garde dans le cadre. Il le validera avec lui (UC-10).
- **Extensions** :
  - 2a. Si la spécification ne passe pas, alors rien n'est découpé, et le système nomme les écarts (BR-59).
  - 2b. Si le projet n'a pas de spécification, alors le décideur écrit les lots à la main : aucun ne cite de critère (BR-84).
  - 3a. Si la fonctionnalité tient dans un seul lot, alors le découpage n'en a qu'un.
  - 3b. Si aucune proposition n'arrive, ou qu'elle ne se lit pas, alors le système le dit, et le décideur découpe à la main.
  - 4a. Si un critère n'est dans aucun lot, alors le système le nomme. Le décideur le met dans un lot, ou le laisse hors du découpage en disant pourquoi (BR-241).
  - 4b. Si la relecture manque ou ne se lit pas, alors le système le dit, et le cadrage continue (BR-327).
  - 6a. Si la spécification a changé depuis que le découpage a été montré, alors le démarrage est refusé, et le système dit quels lots sont touchés (BR-68).
  - 6b. Si le découpage est interrompu, alors le cadre garde les lots d'avant, ou les nouveaux, jamais un mélange.

Source : périmètre 15 (axe 2 ; décideur, 2026-11-29, Q1.22) ; C-10 (le découpage validé) ; BO-9 ; OD-24 (ce qu'est une tâche), tranchée (décideur, 2026-12-22, Q2.55 a). *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : un élément de backlog par mission, ses critères pour lots, une liste de préparation, un plan validé en une fois (SRC-2 « En bref » 2 et 7, § 3, § 4.4). Une tâche est une petite mission, avec son cadre, sa branche et sa pull request (Q2.55 a). Valider le plan vaut validation du cadre de chaque mission (décideur, 2026-12-22, Q2.56 a). Aucune taille maximale n'est fixée : BO-9 se mesure d'abord (OD-19). Où le découpage tourne se décide en phase 6 (Q1.22). *Proposition IA* de l'analyste métier, lot H1 (2026-12-22) : une tâche bloquée reste hors du plan validé, pour que le plan n'attende pas le décideur une fois lancé. *Révisé le 2026-12-23* (décideur, 2026-12-22, Q2.86 a, Q2.93 a, et 2026-12-23, Q2.94 a) : une mission est un ticket entier, et ce cas la découpe en lots. Cela remplace Q2.55 a, et le plan de missions est mis de côté avec UC-13. *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : l'étape où le découpage entre dans le cadre, et la proposition ou la relecture qui manque.

### Règles métier

Les règles de UC-6 à UC-9. Celles que UC-8 partage avec le démarrage d'une mission (UC-10) sont écrites ici une fois. UC-6 applique aussi BR-85, BR-174, BR-180, BR-182, BR-187, BR-190, BR-193 et BR-208, écrites avec d'autres cas. UC-7 applique aussi BR-59, BR-62, BR-83 et BR-84. UC-9 applique aussi BR-59, BR-68, BR-83, BR-84 et BR-114. BR-242 à BR-244 sont retirées avec le plan de missions (Q2.94 a). BR-241 et BR-327, écrites avec UC-9, servent aussi UC-10.

### BR-59 — Une mission ne démarre pas sur une spécification qui ne passe pas le contrat

- **Statut** : Validé
- **Règle** : Si la spécification dont part une mission ne passe pas le contrat de spec au démarrage de la mission, alors le système doit refuser de la démarrer.
- **Critère de conformité** : aucune mission démarrée ne part d'une spécification dont la validation, à son démarrage, a rendu un écart bloquant. Le refus nomme chaque écart bloquant et l'élément qu'il vise, et la mission reste non démarrée. Des avertissements seuls ne font pas refuser. Une validation plus ancienne ne compte pas : le démarrage valide la spécification telle qu'il la lit (BR-83). Pour une mission, passer le contrat, c'est avoir franchi G2 : la gate G2 de la spécification est validée, et la validation à cette gate ne rend aucun écart bloquant. Une spécification dont un cas n'a pas de critère ne passe pas (décideur, 2026-12-19, Q2.21). Un projet sans spécification relève de BR-84. Ce que la mission cite doit en plus être « Validé » (BR-313).
- **Exemples** :
  - BR-59.E1 (nominal) — Étant donné une spécification qui passe le contrat, quand le décideur démarre la mission « m1 » qui en part, alors « m1 » démarre.
  - BR-59.E2 (échec) — Étant donné une spécification dont le critère « AC-3 » n'a pas de scénario, quand le décideur démarre « m1 », alors le démarrage est refusé, nomme « AC-3 » et l'écart, et « m1 » reste non démarrée.
  - BR-59.E3 (limite) — Étant donné une spécification dont la validation ne rend que des avertissements, quand le décideur démarre « m1 », alors « m1 » démarre, et le système nomme les avertissements.
  - BR-59.E4 (limite) — Étant donné une spécification validée hier, puis changée sur la base de sorte qu'elle ne passe plus, quand le décideur démarre « m1 », alors le démarrage est refusé : la validation d'hier ne compte pas.
  - BR-59.E5 (échec) — Étant donné une spécification dont seule la gate G1 est validée, et dont un cas n'a pas de critère, quand le décideur démarre « m1 », alors le démarrage est refusé, et dit que la spécification n'a pas franchi G2.
- **Source** : BO-11 (« Qu'aucune mission ne parte sur une spécification invalide » ; indicateur 1 : « Missions refusées avant leur lancement parce que leur spécification ne passe pas le validateur ») ; R-15 (« la spécification figée et validée au lancement ») ; périmètre 19 ; contrat de spec, version 1.1, § 2 (point 3 : « Un avertissement […] ne change jamais le code de sortie »), § 11 (code de sortie 0 : « aucun constat bloquant »), § 10 (une règle rattachée à une gate « est bloquante dès que cette gate est enregistrée comme validée ») ; décideur, 2026-12-19, Q2.21 (« Elle a passé G2, la gate où tu valides les cas, les règles et les critères »).
- **Justification** : une spécification invalide ne se voit qu'au jugement du code, après des heures de mission. La refuser au démarrage ne coûte qu'une validation.
- **Priorité** : Must — relâchée, une mission partirait sur une spécification invalide, et rien ne le montrerait avant son jugement.
- **Cas d'utilisation** : UC-8, UC-10

### BR-313 — Une mission ne démarre pas sur une exigence que le décideur n'a pas validée

- **Statut** : Validé
- **Règle** : Si un critère que cite une mission, ou un cas d'utilisation ou une règle que ce critère vérifie, n'est pas « Validé », alors le système doit refuser de démarrer la mission.
- **Critère de conformité** : le statut est lu dans la spécification au commit d'où part la mission (BR-83). Le refus nomme chaque élément en cause et son statut, en une fois, et la mission reste non démarrée. Une gate G2 validée auparavant n'y suffit pas : un élément ajouté ou changé depuis est « Proposé » (BR-239). Les éléments qu'aucun critère de la mission n'atteint ne comptent pas. La même vérification se fait quand un recadrage suit la spécification changée (BR-250). Une mission sans spécification, ou de durcissement, ne cite aucun critère : il n'y a rien à vérifier (BR-84, BR-276).
- **Exemples** :
  - BR-313.E1 (nominal) — Étant donné « m1 » qui cite « AC-3 », « AC-3 » et la règle « BR-7 » qu'il vérifie étant « Validé », quand le décideur démarre « m1 », alors « m1 » démarre.
  - BR-313.E2 (échec) — Étant donné la gate G2 validée, puis « AC-9 » ajouté, encore « Proposé », et « m1 » qui le cite, quand le décideur démarre « m1 », alors le démarrage est refusé, et nomme « AC-9 » et son statut.
  - BR-313.E3 (échec) — Étant donné « AC-3 », « Validé », qui vérifie « BR-7 », changée et redevenue « Proposé », quand le décideur démarre « m1 », qui cite « AC-3 », alors le démarrage est refusé, et nomme « BR-7 ».
  - BR-313.E4 (limite) — Étant donné « AC-9 », « Proposé », qu'aucun lot de « m1 » ne cite, quand le décideur démarre « m1 », alors « m1 » démarre.
- **Source** : décideur, 2026-12-22, Q2.68 a (« une mission est refusée si un élément qu'elle cite n'est pas « Validé » ») ; BO-11 ; contrat de spec, version 1.1 (statuts). *Proposition IA* de l'analyste métier, lot N (2026-12-22) : le recadrage et la tâche d'un plan.
- **Justification** : une gate dit l'accord du décideur au jour où il l'a donné. Ce qui vient après ne l'a pas.
- **Priorité** : Must — relâchée, une mission serait jugée et fusionnée sur une exigence que personne n'a validée, sans que rien ne le montre.
- **Cas d'utilisation** : UC-8, UC-9, UC-10, UC-11

### BR-60 — Une spécification d'une version du contrat inconnue ne passe pas

- **Statut** : Validé
- **Règle** : Si une spécification déclare une version du contrat de spec que le système ne connaît pas, ou n'en déclare aucune, alors le système doit la dire invalide.
- **Critère de conformité** : le verdict nomme la version déclarée, ou son absence, et les versions que le système connaît. Le système ne lit jamais une spécification sous une autre version que celle qu'elle déclare.
- **Exemples** :
  - BR-60.E1 (nominal) — Étant donné une spécification qui déclare la version 1 du contrat, que le système connaît, quand le décideur la fait valider, alors elle est validée sous la version 1.
  - BR-60.E2 (échec) — Étant donné une spécification qui déclare la version 2 du contrat, et un système qui ne connaît que la version 1, quand le décideur la fait valider, alors elle est dite invalide, et le verdict nomme les versions 2 et 1.
  - BR-60.E3 (échec) — Étant donné une spécification qui ne déclare aucune version du contrat, quand le décideur la fait valider, alors elle est dite invalide, et le verdict dit qu'aucune version n'est déclarée.
- **Source** : OD-25 (tranchée a, décideur, 2026-12-15 : « nunki refusant une spécification d'une version qu'il ne connaît pas ») ; contrat de spec, version 1.1, § 2 (point 1 : « Un outil doit refuser une conception dont il ne connaît pas le `spec_format`, ou qui n'en déclare aucun » ; point 5 : « Un outil fixe la version majeure qu'il lit »), § 11 (code de sortie 3) ; C-16.
- **Justification** : une version que le système ne connaît pas peut changer le sens d'un champ. La lire sous une autre version donnerait un verdict faux.
- **Priorité** : Must — relâchée, une spécification serait jugée sous un contrat qu'elle ne suit pas, et le verdict faux ne le dirait pas.
- **Cas d'utilisation** : UC-8

### BR-61 — Une validation qui n'a pas pu aller au bout ne vaut pas validation

- **Statut** : Validé
- **Règle** : Si le système ne peut pas finir la validation d'une spécification, alors il doit la dire non validée, avec la raison.
- **Critère de conformité** : une spécification dont un fichier ne se lit pas, ou dont la validation est interrompue, n'est jamais dite valide. Le verdict nomme ce qui n'a pas pu être lu, et pourquoi. Pour le démarrage d'une mission, une spécification non validée ne passe pas (BR-59).
- **Exemples** :
  - BR-61.E1 (nominal) — Étant donné une spécification dont chaque fichier se lit, quand le décideur la fait valider, alors le système rend un verdict, valide ou invalide.
  - BR-61.E2 (échec) — Étant donné une spécification dont un fichier ne se lit pas, quand le décideur démarre « m1 », alors la spécification est dite non validée, le système nomme le fichier et la raison, et « m1 » reste non démarrée.
  - BR-61.E3 (limite) — Étant donné une validation que la veille de la machine interrompt, quand le décideur démarre ensuite « m1 », alors le démarrage ne compte pas sur cette validation, et valide de nouveau la spécification.
- **Source** : SRC-3 § 4 (« A check that cannot say "I do not know" will lie ») ; BO-11 ; contrat de spec, version 1.1, § 11 (code de sortie 2 : « Erreur d'entrée : répertoire, configuration ou contrat illisible »). Par analogie, BR-34 pour le contrôle.
- **Justification** : une validation qui ne sait pas dire « je ne sais pas » ment. Une spécification lue à moitié passerait pour valide.
- **Priorité** : Must — relâchée, une spécification lue à moitié passerait pour valide, sans que rien ne le montre.
- **Cas d'utilisation** : UC-8

### BR-62 — Une mission est jugée sur la spécification figée à son démarrage

- **Statut** : Validé
- **Règle** : Le système doit juger une mission sur la spécification qu'il a validée et figée à son démarrage, jamais sur celle de l'arbre.
- **Critère de conformité** : la version figée est celle-là même que la validation du démarrage a lue : un changement fait entre cette lecture et le figement ne s'y glisse pas. Après le démarrage, un changement de la spécification, dans l'arbre du slot ou sur la base, ne change ni les critères contre lesquels la mission est jugée, ni le verdict de sa validation. La mission dit sur quelle version de la spécification elle est jugée. Seul un recadrage (UC-11) change la spécification figée d'une mission en cours (décideur, 2026-12-19, Q2.21).
- **Exemples** :
  - BR-62.E1 (nominal) — Étant donné « m1 » démarrée sur une spécification dont le critère « AC-3 » demande un refus, quand ce critère change dans l'arbre du slot de « m1 », alors « m1 » est jugée sur « AC-3 » tel qu'il était à son démarrage.
  - BR-62.E2 (limite) — Étant donné « m1 » démarrée, quand la spécification change sur la base, après la fusion d'une autre mission, alors « m1 » reste jugée sur sa spécification figée, et son suivi nomme cette version.
  - BR-62.E3 (limite) — Étant donné une spécification qui change pendant que le démarrage de « m1 » la valide, quand « m1 » démarre, alors la version figée pour « m1 » est celle que la validation a lue.
- **Source** : R-15 (action de phase 2 : « faire juger la mission sur la spécification figée et validée au lancement, non sur celle de l'arbre » ; impact : « un juge que le jugé réécrit ne juge plus ») ; BO-11 ; par analogie, SRC-1 § 4.1 (règle 2 : nunki « ne relit jamais l'en-tête » ; il le « fige dans son état ») ; décideur, 2026-12-19, Q2.21 (« La changer en cours de mission passe par un recadrage »).
- **Justification** : la spécification vit dans le dépôt, là où la mission travaille. Un juge que le jugé réécrit ne juge plus (R-15).
- **Priorité** : Must — relâchée, une mission serait jugée sur des critères changés pendant qu'elle travaillait, et le verdict ne le dirait pas.
- **Cas d'utilisation** : UC-8

### BR-83 — La spécification d'une mission se lit au commit d'où elle part

- **Statut** : Validé
- **Règle** : Le système doit lire la spécification dont part une mission au commit d'où part la branche de sa fonctionnalité, jamais dans l'arbre.
- **Critère de conformité** : la version validée et figée au démarrage est celle de ce commit. Une modification qui n'est pas commitée, dans le dépôt du décideur ou dans l'arbre du slot, n'y entre jamais. Ce commit est celui de la base que l'hôte a enregistré au démarrage : chaque lot part du précédent (BR-329), et n'en change pas. Une seule exception : quand le décideur demande, en recadrant, que la mission suive la spécification changée, elle se lit au commit présent de cette base (BR-250).
- **Exemples** :
  - BR-83.E1 (nominal) — Étant donné une spécification qui a franchi G2 au commit d'où part « m1 », quand le décideur démarre « m1 », alors « m1 » démarre, et sa spécification figée est celle de ce commit.
  - BR-83.E2 (limite) — Étant donné la même spécification, et dans le dépôt du décideur, sans commit, un cas ajouté sans critère, quand le décideur démarre « m1 », alors « m1 » démarre : ce cas n'est pas lu.
  - BR-83.E3 (échec) — Étant donné une spécification qui ne passe pas au commit d'où part « m1 », et sa correction faite dans le dépôt du décideur sans commit, quand le décideur démarre « m1 », alors le démarrage est refusé : la correction n'est pas lue.
- **Source** : décideur, 2026-12-19, Q2.21 (« nunki la lit dans le commit d'où part la mission, pas dans les fichiers en cours d'édition ») ; R-15 ; par analogie, SRC-1 § 3.2 (ligne du fichier de services : « lu au commit d'où part la branche de la mission, par le miroir, jamais dans l'arbre »). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-250 : le recadrage. *Révisée le 2026-12-22* (décideur, Q2.58 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : où se lit la spécification changée, au recadrage. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après BR-329 : une branche par lot.
- **Justification** : une spécification lue dans l'arbre changerait avec ce que personne n'a commité. Lue au commit, elle est celle que le décideur a validée et poussée sur la base.
- **Priorité** : Must — relâchée, une mission partirait d'une spécification que personne n'a commitée, et rien ne le montrerait.
- **Cas d'utilisation** : UC-8

### BR-84 — Un projet sans spécification démarre une mission qui le dit

- **Statut** : Validé
- **Règle** : Si le projet n'a pas de spécification, alors le système doit démarrer la mission en notant cette absence dans son cadre figé.
- **Critère de conformité** : le cadre figé dit que la mission n'a pas de spécification, et le suivi de la mission le montre. Le projet n'a pas de spécification quand le commit d'où part la mission n'en porte aucune. Une spécification présente qui ne passe pas n'est pas une absence : le démarrage est refusé (BR-59).
- **Exemples** :
  - BR-84.E1 (nominal) — Étant donné un projet sans spécification, quand le décideur démarre « m1 », alors « m1 » démarre, et son cadre figé note qu'elle n'a pas de spécification.
  - BR-84.E2 (limite) — Étant donné « m1 » démarrée sans spécification, quand le décideur suit « m1 », alors le suivi montre qu'elle n'a pas de spécification.
  - BR-84.E3 (échec) — Étant donné un projet dont la spécification n'a pas franchi G2, quand le décideur démarre « m1 », alors le démarrage est refusé (BR-59) : ce n'est pas une absence.
- **Source** : décideur, 2026-12-19, Q2.22 (« La mission démarre quand même. L'absence de spec est notée dans le cadre et affichée ») ; *proposition de SRC-2*, § 4.2 (« Une mission sans `AC-n` n'a pas de porte 9, par déclaration validée ») ; OD-16 a (décideur, 2026-12-22, Q2.73 a) : un projet existant obtient sa spécification par la transposition (UC-7).
- **Justification** : les autres projets du décideur n'ont pas de spécification aujourd'hui (Q2.22). Les refuser rendrait nunki inutilisable pour eux ; noter l'absence la garde visible.
- **Priorité** : Must — relâchée, une mission sans spécification passerait pour une mission jugée sur ses critères, sans que rien ne le dise.
- **Cas d'utilisation** : UC-8, UC-10

### BR-85 — Une mission sans spécification ne va pas plus loin que la pull request

- **Statut** : Validé
- **Règle** : Si le cadre figé d'une mission note qu'elle n'a pas de spécification, alors le système ne doit pas la mener plus loin que la pull request.
- **Critère de conformité** : nunki ne fusionne jamais une mission sans spécification, quelle que soit la livraison déclarée pour le projet. Il peut ouvrir les pull requests de ses lots et de sa fonctionnalité, et la fusion reste au décideur.
- **Exemples** :
  - BR-85.E1 (nominal) — Étant donné « m1 » vérifiée, dont le cadre note l'absence de spécification, quand elle est livrée, alors nunki ouvre la pull request de sa fonctionnalité, et ne fusionne rien.
  - BR-85.E2 (limite) — Étant donné un projet qui déclare la livraison jusqu'à la fusion, et « m1 » sans spécification, vérifiée, quand elle est livrée, alors nunki s'arrête à la pull request.
- **Source** : décideur, 2026-12-19, Q2.22 (« nunki ne va pas plus loin que la pull request ») ; *proposition de SRC-2*, § 4.2 (« ne va pas au-delà de `pull_request` (4.3) ») ; C-10.
- **Justification** : sans spécification, aucun critère ne dit ce que la mission devait faire. La fusion reste alors un geste du décideur (C-10).
- **Priorité** : Must — relâchée, nunki fusionnerait un travail qu'aucun critère n'a jugé, sans geste du décideur.
- **Cas d'utilisation** : UC-8, UC-10, UC-23

R-15 demande aussi de protéger la spécification de chaque projet comme un chemin refusé (SRC-1 § 3.1.4). Cette protection appartient à la porte de périmètre, donc à UC-14 (BR-103).

### BR-235 — Seul le décideur déclare ce que nunki peut faire seul

- **Statut** : Validé
- **Règle** : Le système ne doit tenir pour règle déclarée d'avance que ce que le décideur a déclaré, hors du dépôt et hors de portée des agents.
- **Critère de conformité** : les règles sont celles que UC-6 réunit. Un texte du dépôt, un commit, un avis d'agent, une pull request ou une réponse par le canal de notification n'en déclare aucune, et n'en change aucune. La session HQ ne déclare que sur l'ordre du décideur, reconnu à son nom déclaré (BR-289). Le système n'en propose aucune comme déjà acceptée : une valeur non déclarée est montrée non déclarée.
- **Exemples** :
  - BR-235.E1 (nominal) — Étant donné le décideur qui déclare le niveau `MEDIUM` pour le projet, quand il cadre « m1 », alors le cadre proposé de « m1 » porte `MEDIUM`.
  - BR-235.E2 (échec) — Étant donné aucun niveau déclaré, et un commit du codeur qui écrit dans le dépôt que `HIGH` est accepté, quand l'agent arbitre juge acceptable un constat `HIGH` de « m1 », alors rien n'est levé, et c'est un problème majeur.
  - BR-235.E3 (limite) — Étant donné un projet neuf, quand le décideur demande ce que nunki peut trancher seul, alors chaque règle est dite non déclarée, avec sa conséquence.
- **Source** : C-10 (« par des règles qu'il pose d'avance ») ; BO-4 ; SRC-1 § 3.1 ; par analogie, BR-78 et BR-213. *Proposition IA* : la liste de ce qui ne déclare rien. *Révisée le 2026-12-22* (décideur, Q2.62 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : le nom déclaré du décideur.
- **Justification** : une règle qu'un agent pourrait écrire serait un agent qui accepte son propre risque, ce que C-10 exclut.
- **Priorité** : Must — relâchée, nunki accepterait un risque ou fusionnerait par une règle que le décideur n'a jamais posée, sans que rien ne le montre.
- **Cas d'utilisation** : UC-6

### BR-236 — La politique d'une mission est celle de son cadre figé

- **Statut** : Validé
- **Règle** : Le système doit trancher les constats et les survivants d'une mission par la politique de risque que porte son cadre figé.
- **Critère de conformité** : la politique est le niveau de gravité et la limite des survivants acceptés tels quels, un nombre par mission (BR-182). Le cadre proposé reprend ceux du projet, et le décideur peut les changer pour cette mission avant de valider. Un changement fait ensuite pour le projet ne touche pas une mission démarrée, ni pour l'élargir, ni pour la réduire : seul un recadrage par le décideur le fait (UC-11 ; BR-286). Une mission cadrée et non démarrée dont le cadre montré portait l'ancienne valeur est montrée de nouveau (BR-68). Chaque décision de nunki garde la valeur appliquée (BR-177). La forme de la déclaration se conçoit en phase 5.
- **Exemples** :
  - BR-236.E1 (nominal) — Étant donné « m1 » démarrée avec le niveau `MEDIUM`, quand l'agent arbitre juge acceptable un constat `MEDIUM`, alors nunki le lève.
  - BR-236.E2 (limite) — Étant donné « m1 » démarrée sans niveau déclaré, puis `MEDIUM` déclaré pour le projet, quand l'agent arbitre juge acceptable un constat `MEDIUM` de « m1 », alors rien n'est levé, et c'est un problème majeur.
  - BR-236.E3 (limite) — Étant donné un projet qui déclare `MEDIUM`, et « m2 » dont le cadre dit `LOW`, quand « m2 » démarre, alors son niveau est `LOW`.
- **Source** : décideur, 2026-12-22, Q2.35 a (« jusqu'au niveau de gravité que tu fixes au départ ») et Q2.38 a (« dans une limite que le décideur fixe au cadrage ») ; C-10 ; par analogie, BR-67 et BR-71. *Proposition IA* : la valeur du projet reprise par le cadre. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : qui recadre. *Révisée aussi* par Q2.72 a (décideur, 2026-12-22) : la limite est un nombre par mission (OD-27, tranchée).
- **Justification** : le décideur lit, avant de valider, ce que nunki tranchera pour cette mission (IR-11). Une règle qui bougerait ensuite rendrait cette lecture fausse.
- **Priorité** : Must — relâchée, nunki accepterait pour une mission un risque que son cadre n'admet pas, et rien ne le montrerait.
- **Cas d'utilisation** : UC-6, UC-10, UC-11, UC-18, UC-19

### BR-237 — Un changement de livraison ne fait jamais aller une mission démarrée plus loin

- **Statut** : Validé
- **Règle** : Quand la livraison déclarée change après le démarrage d'une mission, le système ne doit livrer seul cette mission que jusqu'où l'ancienne et la nouvelle le permettent toutes les deux.
- **Critère de conformité** : le système relit la livraison déclarée avant chaque envoi et avant chaque fusion. Une livraison retirée ou réduite vaut donc tout de suite pour chaque mission en cours, dès le lot suivant ; élargie, elle ne vaut que pour les missions démarrées ensuite, ou recadrées par le décideur (BR-286). Une branche cible doit être dans les deux. La méthode de fusion est celle d'aujourd'hui, et les checks exigés sont ceux des deux. Ce qui est déjà envoyé ou fusionné le reste (BR-165). Une mission arrêtée plus tôt par un retrait le dit, et le décideur en est prévenu (BR-190, BR-209).
- **Exemples** :
  - BR-237.E1 (nominal) — Étant donné « m1 » démarrée quand la livraison allait jusqu'à la fusion, et une livraison inchangée, quand « m1 » est vérifiée, alors nunki la livre jusqu'à la fusion.
  - BR-237.E2 (échec) — Étant donné la pull request de la fonctionnalité de « m1 » ouverte par nunki, et la fusion retirée de la livraison pendant l'attente des checks, quand ils sont verts, alors rien n'est fusionné, et le décideur est prévenu que « m1 » attend sa fusion.
  - BR-237.E3 (limite) — Étant donné « m1 » démarrée sans livraison déclarée, puis une livraison déclarée jusqu'à la fusion, quand « m1 » est vérifiée, alors rien ne part seul, et « m1 » attend l'ordre du décideur.
- **Source** : C-10 ; BO-4 ; BR-190 (« Une mission peut demander moins que la livraison du projet, jamais plus ») ; BR-195. *Proposition IA* de l'analyste métier, lot H1 (2026-12-22) : l'effet d'un changement sur les missions en cours. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : qui recadre.
- **Justification** : retirer la livraison est le moyen du décideur de tout arrêter d'un geste ; il doit prendre effet tout de suite. L'élargir ne doit pas fusionner une mission qu'il a cadrée en comptant la relire.
- **Priorité** : Must — relâchée, nunki fusionnerait après que le décideur le lui a retiré : irrattrapable.
- **Cas d'utilisation** : UC-6, UC-23

### BR-238 — Une règle qui ne se lit pas ne permet rien

- **Statut** : Validé
- **Règle** : Si une règle déclarée d'avance ne se lit pas, ou porte une valeur que le système ne connaît pas, alors le système doit la refuser, et ne rien faire en son nom.
- **Critère de conformité** : elle n'est lue ni comme la valeur la plus proche, ni comme une absence. À la déclaration, le refus nomme la valeur et celles qui sont acceptées, et les règles d'avant restent. Au démarrage, la mission reste non démarrée. Pour une mission en cours, la politique est dans son cadre figé, et tient ; une livraison qui ne se lit pas ne fait rien envoyer ni rien fusionner, et c'est un problème majeur, une panne que nunki ne sait pas lever seul (BR-180, BR-192).
- **Exemples** :
  - BR-238.E1 (nominal) — Étant donné le niveau `MEDIUM` déclaré, quand le système lit les règles du projet, alors il montre `MEDIUM`.
  - BR-238.E2 (échec) — Étant donné un niveau de gravité qui vaut « extreme », quand le décideur démarre « m1 », alors le démarrage est refusé, et nomme cette valeur et celles qui sont acceptées.
  - BR-238.E3 (limite) — Étant donné le lot « L1 » terminé, et une livraison déclarée qui ne se lit plus, quand nunki en vient à l'envoyer, alors rien ne part, et c'est un problème majeur.
- **Source** : SRC-3 § 4 (« A check that cannot say "I do not know" will lie ») ; BO-4 ; par analogie, BR-69, BR-79 et BR-214. *Proposition IA* pour les règles déclarées d'avance.
- **Justification** : une faute de frappe dans une règle ne doit ni ouvrir un droit, ni faire croire qu'aucune règle n'est posée.
- **Priorité** : Must — relâchée, une valeur mal lue ferait accepter un risque ou fusionner sans que le décideur l'ait permis.
- **Cas d'utilisation** : UC-6, UC-10, UC-23

### BR-239 — L'aide à la spécification ne valide rien à la place du décideur

- **Statut** : Validé
- **Règle** : Le système ne doit tenir pour validé, dans une spécification que l'aide rédige, que ce que le décideur a validé.
- **Critère de conformité** : tout élément écrit par l'aide naît proposé. Il ne devient validé que sur la parole du décideur, élément par élément ou par une gate qu'il valide. L'aide ne valide aucune gate. Un élément validé qu'elle change redevient proposé. Une spécification dont la gate G2 n'est pas validée par le décideur ne fait démarrer aucune mission (BR-59) ; un élément ajouté ou changé depuis cette gate arrête celles qui le citent (BR-313).
- **Exemples** :
  - BR-239.E1 (nominal) — Étant donné la règle « BR-12 » proposée par l'aide, quand le décideur la valide, alors elle est dite validée.
  - BR-239.E2 (échec) — Étant donné une fonctionnalité que l'aide a écrite en entier, et que le décideur n'a pas validée, quand il démarre une mission qui en part, alors le démarrage est refusé, et dit que la spécification n'a pas franchi G2.
  - BR-239.E3 (limite) — Étant donné « BR-12 » validée, quand l'aide en change un exemple, alors « BR-12 » est de nouveau proposée, et le décideur sait ce qui a changé.
- **Source** : C-10 (« la spécification validée ») ; BO-11 ; Q1.22 a (« en dialogue avec le décideur ») ; Q2.21 a (« la gate où tu valides les cas, les règles et les critères ») ; contrat de spec, version 1.1 (statuts et gates). *Proposition IA* : le retour d'un élément changé à l'état proposé.
- **Justification** : la spécification est la règle contre laquelle nunki juge seul. Validée par celui qui l'écrit, elle ne porterait plus la volonté du décideur.
- **Priorité** : Must — relâchée, une mission serait jugée et fusionnée sur une spécification que personne n'a validée, sans que rien ne le montre.
- **Cas d'utilisation** : UC-7

### BR-240 — Ce que le décideur n'a pas dit reste visible dans la spécification

- **Statut** : Validé
- **Règle** : Quand le décideur n'a pas donné une valeur ou une réponse, le système doit la laisser marquée dans la spécification, à fixer ou ouverte, sans en inventer une.
- **Critère de conformité** : une valeur que l'aide propose est dite proposée, avec sa raison, jusqu'à ce que le décideur la confirme. Une question sans réponse est une décision ouverte, avec ses options. Les marques sont celles du contrat de spec (C-16), pour que la validation les trouve (UC-8). Une rédaction interrompue laisse ces marques telles quelles.
- **Exemples** :
  - BR-240.E1 (nominal) — Étant donné une règle qui demande un délai que le décideur n'a pas donné, quand l'aide l'écrit, alors le délai est marqué à fixer, et rattaché à une décision ouverte.
  - BR-240.E2 (limite) — Étant donné un délai que l'aide propose et que le décideur confirme, quand la règle est écrite, alors le délai n'est plus marqué, et sa source nomme le décideur.
  - BR-240.E3 (échec) — Étant donné une question restée sans réponse quand le décideur s'arrête, quand il reprend, alors elle est toujours ouverte, et aucune réponse n'a été supposée.
- **Source** : contrat de spec, version 1.1, § 8 (les seuils à fixer) ; C-16 ; OD-25 ; guide `ai-driven-software-design`, phase 2 (« Aucune valeur métier n'a été inventée »).
- **Justification** : une valeur inventée ressemble à une valeur décidée. Elle ne se découvre qu'après la fusion, comme un écart à ce que le décideur voulait (BO-8).
- **Priorité** : Should — relâchée, la relecture du décideur avant G2 peut encore trouver la valeur.
- **Cas d'utilisation** : UC-7

### BR-241 — Chaque critère de la fonctionnalité est dans un lot, ou nommé hors du découpage

- **Statut** : Validé
- **Règle** : Si un critère d'acceptation de la fonctionnalité n'est dans aucun lot, alors le système doit le nommer, et refuser de démarrer la mission tant que le décideur ne l'a pas mis dans un lot ou laissé dehors.
- **Critère de conformité** : le cadre nomme ce que la mission réalise : des cas d'utilisation, ou des critères nommés un à un (UC-10). Le système compare les critères que la spécification leur attache à ceux que les lots citent. Un critère laissé dehors est gardé dans le cadre, avec qui l'a décidé et pourquoi. Un lot qui cite un critère absent de la spécification est refusé aussi, et nommé. Un critère peut être dans plusieurs lots ; le découpage le montre. Une mission sans spécification, ou de durcissement, ne cite aucun critère : il n'y a rien à comparer (BR-84, BR-276).
- **Exemples** :
  - BR-241.E1 (nominal) — Étant donné une fonctionnalité aux critères « AC-3 », « AC-4 » et « AC-5 », et des lots qui les citent tous, quand le système vérifie le découpage, alors aucun ne manque.
  - BR-241.E2 (échec) — Étant donné un découpage qui ne cite pas « AC-5 », quand le décideur démarre « m1 », alors le démarrage est refusé, et nomme « AC-5 ».
  - BR-241.E3 (limite) — Étant donné le même découpage, et « AC-5 » que le décideur laisse dehors avec sa raison, quand il démarre « m1 », alors « m1 » démarre, et son cadre garde « AC-5 » comme laissé dehors.
- **Source** : BO-8 (« un comportement absent ») ; SRC-2 « En bref » 2 (« les lots de la mission sont ses critères », *proposition*) ; BR-114. *Proposition IA* : la comparaison, et le critère laissé dehors. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.93 a, et 2026-12-23, Q2.94 a) : les lots d'une seule mission, au lieu des tâches d'un plan ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : le cadre nomme ce que la mission réalise.
- **Justification** : la mission est jugée sur les critères de ses lots (BR-114). Un critère qui n'est dans aucun lot ne serait jugé par personne, et la fonctionnalité passerait pour finie.
- **Priorité** : Must — relâchée, une part de la fonctionnalité manquerait sans que rien ne le dise.
- **Cas d'utilisation** : UC-9, UC-10

### BR-242 — Un plan qui ne peut pas aller à son terme est refusé

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Règle** : Si un plan a un cycle de dépendances, une dépendance qui ne pourra jamais être satisfaite, ou une mission dont le cadre serait refusé, alors le système doit refuser de le valider.
- **Critère de conformité** : une dépendance nomme une autre mission du plan, ou une mission du projet qui n'est pas abandonnée, et de même base : fusionnée ailleurs, elle ne serait jamais dans la base de celle qui l'attend (BR-251). Le refus nomme chaque dépendance ou chaque cadre en cause, en une fois. Un cadre est refusé pour les raisons d'un démarrage : sans lot (BR-69), non admis par son niveau d'exigence (BR-66), identifiant déjà pris (BR-63), arbitre humain sans accès au HQ (BR-291).
- **Exemples** :
  - BR-242.E1 (nominal) — Étant donné un plan où « m2 » et « m3 » dépendent de « m1 », quand le décideur le valide, alors il est validé.
  - BR-242.E2 (échec) — Étant donné un plan où « m1 » dépend de « m2 » et « m2 » de « m1 », quand le décideur le valide, alors la validation est refusée, et nomme le cycle.
  - BR-242.E3 (limite) — Étant donné « m2 » qui dépend de « m0 », mission du projet déjà fusionnée et hors du plan, quand le décideur valide le plan, alors il est validé.
- **Source** : *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : § 4.4 (les dépendances d'une mission du plan). *Proposition IA* : les refus. *Révisée le 2026-12-22* (décideur, Q2.53 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : l'accès de l'arbitre humain au HQ.
- **Justification** : un tel plan s'arrêterait en route, une fois le décideur parti. Le dire à la validation ne coûte qu'une correction.
- **Priorité** : Should — relâchée, des missions du plan ne partent jamais ; le suivi le montre, mais tard.
- **Cas d'utilisation** : UC-9, UC-13

### BR-243 — Une tâche qui n'est pas prête reste hors du plan validé

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Règle** : Si une tâche ne peut pas démarrer sans une réponse ou un geste du décideur, alors le système doit la laisser hors du plan validé, avec celles qui en dépendent.
- **Critère de conformité** : une tâche est prête quand ses critères sont dans une spécification qui a franchi G2, qu'eux et ce qu'ils vérifient sont « Validé » (BR-313), que ses dépendances et ses modules sont nommés, que ses services sont approuvés (BR-75), et qu'aucune question ne la bloque. Une tâche qui n'est pas prête est montrée bloquée, avec ce qui manque et le geste qui le lève. Les autres peuvent être validées sans elle. Les critères d'une tâche bloquée sont dits non encore planifiés, et non laissés dehors (BR-241) : ils n'empêchent pas la validation. Elle entre dans le plan quand le décideur l'y valide (BR-244).
- **Exemples** :
  - BR-243.E1 (nominal) — Étant donné « m1 » et « m2 » prêtes, quand le décideur valide le plan, alors les deux y sont.
  - BR-243.E2 (échec) — Étant donné « m2 » bloquée par une question, « m3 » qui dépend de « m2 », et « m1 » prête, quand le décideur valide le plan, alors « m1 » seule est dans le plan validé, et la question de « m2 » est nommée.
  - BR-243.E3 (limite) — Étant donné « m2 » dont les services ne sont pas approuvés, quand le système montre le plan, alors « m2 » est dite bloquée, et le geste nommé est d'approuver ses services.
- **Source** : *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : « En bref » 2 (la liste « prêt à démarrer ») et § 3 (« Une mission qui ne la passe pas est marquée bloquée, avec sa question »). Q2.34 : le décideur n'intervient qu'au cadrage. *Proposition IA* : la tâche bloquée hors du plan validé, là où SRC-2 § 4.4 l'y laisse.
- **Justification** : une question laissée dans le plan ferait attendre le décideur en cours de route. Dehors, elle attend au cadrage, et le reste avance.
- **Priorité** : Should — relâchée, une mission du plan s'arrête sur une question : coûteux, mais visible.
- **Cas d'utilisation** : UC-9

### BR-244 — La validation d'un plan porte sur le plan montré, et vaut pour chacun de ses cadres

- **Statut** : Remplacé par BR-68 (2026-12-23, décideur, Q2.94 a : il n'y a plus de plan ; les lots sont dans le cadre, validé en un seul geste)
- **Règle** : Quand le décideur valide un plan, le système doit figer le plan tel qu'il le lui a montré, et tenir pour validé le cadre de chacune de ses missions.
- **Critère de conformité** : une seule validation couvre le plan entier : ses missions, leurs cadres, leurs dépendances, leurs modules, les critères laissés dehors, le budget et le plafond d'heures du plan s'il en a (BR-315), et la spécification dont il part. Si l'un de ces éléments a changé depuis qu'il a été montré, la validation est refusée, dit ce qui a changé, et rien n'est figé. Le plan validé garde qui l'a validé et quand ; sans un humain que le système sait nommer, il est refusé. Une validation interrompue vaut en entier, ou pas du tout. Changer un plan validé demande de valider la seule part qui change ; les missions déjà démarrées n'en font pas partie (UC-11). Aucun autre geste n'est demandé pour valider le cadre d'une mission du plan.
- **Exemples** :
  - BR-244.E1 (nominal) — Étant donné un plan de « m1 » et « m2 » relu par le décideur, quand il le valide, alors le plan est figé, et les cadres de « m1 » et de « m2 » sont validés.
  - BR-244.E2 (échec) — Étant donné un lot ajouté à « m2 » après que le plan a été montré, quand le décideur le valide, alors la validation est refusée, nomme ce lot, et rien n'est figé.
  - BR-244.E3 (limite) — Étant donné un plan validé dont « m1 » est démarrée, quand le décideur y ajoute « m4 », alors il ne valide que « m4 », et rien ne change pour « m1 ».
- **Source** : C-10 (« le découpage validé ») ; Q1.22 a (« Le découpage produit un plan que tu valides ») ; Q2.34 ; par analogie, BR-68, BR-74, BR-81 et BR-88. *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : « En bref » 7 (« Tu le valides en une fois ») et § 4.4 (« sur ce qui a changé »). *Révisée le 2026-12-22* (décideur, Q2.56 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : un seul geste valide le plan et chacun de ses cadres.
- **Justification** : après cette validation, plus personne ne relit un cadre. Elle doit donc porter sur tout ce que nunki lancera, et sur rien d'autre.
- **Priorité** : Must — relâchée, nunki lancerait des missions sur un cadre que le décideur n'a jamais lu.
- **Cas d'utilisation** : UC-9, UC-13

### BR-326 — Une IA propose le découpage, et la charge de chaque lot

- **Statut** : Validé
- **Règle** : Quand le décideur demande de découper une mission, le système doit lui proposer des lots, avec la charge estimée de chacun.
- **Critère de conformité** : la proposition vient d'une IA, qui lit la spécification et le dépôt, et ne change ni l'une ni l'autre. Chaque lot a un titre, une description, et les critères qu'il sert. Les lots sont dans l'ordre où ils se poseront l'un sur l'autre (BR-329). La charge est une estimation : elle est dite telle, ne fixe aucune limite (BR-67), et n'arrête rien. La proposition n'est jamais un découpage validé : seul le décideur valide (BR-68). Quand elle manque ou ne se lit pas, le système le dit, et le décideur écrit les lots.
- **Exemples** :
  - BR-326.E1 (nominal) — Étant donné une spécification qui passe, aux critères « AC-3 » à « AC-8 », quand le décideur demande de découper « m1 », alors il reçoit des lots ordonnés, avec leurs critères et leur charge.
  - BR-326.E2 (échec) — Étant donné une proposition qui ne se lit pas, quand le système la reçoit, alors il le dit, et le cadre de « m1 » ne change pas.
- **Source** : décideur, 2026-12-22, Q2.93 a (« Une IA évalue la charge et propose le découpage en lots, que le décideur valide au départ ») ; Q1.22 a. *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : ce que porte chaque lot, et la proposition qui manque.
- **Justification** : un lot plus petit se relit et se corrige mieux (BO-9). Le découper demande de lire la spécification et le code ensemble.
- **Priorité** : Should — relâchée, le décideur découpe à la main : coûteux, mais visible.
- **Cas d'utilisation** : UC-9

### BR-327 — L'agent code reviewer lit le découpage une fois, et ne bloque rien

- **Statut** : Validé
- **Règle** : Quand un découpage est proposé, le système doit le faire lire une fois par l'agent code reviewer avant que le décideur le valide.
- **Critère de conformité** : l'agent signale ce qui est flou ou infaisable, lot par lot. Le décideur lit ses remarques avec le découpage (IR-25), et en fait ce qu'il veut. Elles ne refusent aucun démarrage. Le découpage corrigé ensuite n'est pas relu, sauf si le décideur le demande. Une relecture qui manque ou ne se lit pas est dite, et ne retient rien. Un prototype n'en a pas (BR-323).
- **Exemples** :
  - BR-327.E1 (nominal) — Étant donné un découpage où « L2 » cite un critère que rien dans « L1 » ne prépare, quand l'agent code reviewer le lit, alors le décideur lit cette remarque à côté de « L2 » avant de valider.
  - BR-327.E2 (limite) — Étant donné la même remarque, quand le décideur valide le cadre sans changer « L2 », alors la mission démarre.
- **Source** : décideur, 2026-12-22, Q2.86 a, à l'essai (« le lecteur est l'agent code reviewer, et il lit le découpage »). *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la remarque ne bloque rien, et la relecture qui manque.
- **Justification** : un défaut du découpage vu ici coûte une correction ; vu plus tard, il coûte des volets.
- **Priorité** : Should — relâchée, un lot flou se découvre pendant la mission : coûteux, mais visible.
- **Cas d'utilisation** : UC-9, UC-10

### Exigences d'interaction

### IR-10 — Corriger une spécification à partir de ses écarts

- **Statut** : Validé
- **Exigence** : Quand une spécification ne passe pas, le décideur doit pouvoir la corriger à partir des seuls écarts rendus, en commençant par ceux qui bloquent.
- **Critère de conformité** : une validation rend tous les écarts qu'elle peut établir, pas seulement le premier. Le décideur distingue ceux qui bloquent des avertissements, et connaît le nombre de chacun. Chaque écart dit l'élément, l'endroit où le trouver, ce qui est attendu et ce qui a été lu. Quand un écart a empêché d'en chercher d'autres, le système le dit. Le verdict dit quelle version a été validée, et si une mission démarrée maintenant lirait la même.
- **Exemples** :
  - IR-10.E1 (nominal) — Étant donné une spécification qui porte trois écarts bloquants et quarante avertissements, quand le décideur la valide, alors il retrouve les trois sans parcourir les quarante, et sait où corriger chacun.
  - IR-10.E2 (limite) — Étant donné une correction que le décideur n'a pas commitée, quand il valide la spécification, alors il sait qu'une mission démarrée maintenant ne lirait pas cette correction.
  - IR-10.E3 (échec) — Étant donné un fichier de la spécification qui ne se lit pas, quand le décideur la valide, alors il lit que la spécification n'est pas validée, quels écarts ont été établis, et que d'autres peuvent rester.
- **Source** : UC-8 (étape 4 ; 3a, 4a, 6c) ; contrat de spec § 2.3. S'appuie sur BR-59, BR-60, BR-61 et BR-83. *Proposition IA* : tous les écarts en une fois, et la comparaison avec ce qu'une mission lirait.
- **Justification** : la spécification se corrige avant la mission, au seul moment où le décideur est là. Des écarts rendus un par un, ou une correction oubliée hors du commit, lui coûtent ce moment.
- **Priorité** : Should — relâchée, le démarrage refuse encore une spécification invalide ; le décideur y passe plus de temps.
- **Cas d'utilisation** : UC-7, UC-8

### IR-25 — Savoir, avant de valider un découpage, ce que chaque lot fera, et ce qui est laissé dehors

- **Statut** : Validé
- **Exigence** : Quand il s'apprête à valider une mission, le décideur doit pouvoir savoir dans quel ordre ses lots partiront, ce que chacun fera, et ce que le découpage laisse dehors.
- **Critère de conformité** : une seule lecture dit, dans l'ordre, chaque lot avec sa description, les critères qu'il sert et sa charge estimée. Elle met à côté les remarques de l'agent code reviewer, ou dit qu'il n'y en a pas, et pourquoi (BR-327). Elle nomme les critères laissés dehors, avec leur raison, et ceux qui manquent encore (BR-241). Elle dit jusqu'où la mission ira seule (BR-190). Le décideur peut aller de là au cadre entier, tel que IR-11 le demande. Après une correction, il lit ce qu'elle change aux autres lots.
- **Exemples** :
  - IR-25.E1 (nominal) — Étant donné une mission de trois lots, quand le décideur relit le découpage, alors il sait lequel part le premier, et les critères que chacun sert.
  - IR-25.E2 (limite) — Étant donné une livraison déclarée jusqu'à la pull request, quand le décideur relit le découpage, alors il lit que la fusion attendra son geste.
  - IR-25.E3 (échec) — Étant donné un critère qu'aucun lot ne sert, quand le décideur relit le découpage, alors il lit lequel, et que le démarrage sera refusé.
- **Source** : Q1.22 a (« un plan que tu valides ») ; Q2.34 ; UC-9 (étape 5), UC-10 (étape 3). S'appuie sur BR-190, BR-241, BR-326 et BR-327. *Proposition IA* de l'analyste métier, lot H1 (2026-12-22). *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.86 a, Q2.93 a, et 2026-12-23, Q2.94 a) : le découpage d'une mission, au lieu d'un plan de missions.
- **Justification** : le découpage se valide une fois, avec le cadre. Ensuite, plus aucun geste n'est attendu du décideur hors d'un problème majeur.
- **Priorité** : Should — relâchée, le décideur découvre au suivi qu'un lot ne fait pas ce qu'il croyait : du temps perdu, mais visible.
- **Cas d'utilisation** : UC-9, UC-10

### Critères d'acceptation

Sauf quand un scénario dit autre chose, démarrer une mission y veut dire valider le cadre que le système a montré, inchangé depuis (BR-68).

### AC-74 — Une spécification qui passe le contrat laisse démarrer la mission

- **Statut** : Validé
- **Vérifie** : UC-8, BR-59

```gherkin
@AC-74
Scenario: A mission starts on a specification that passes the spec contract
  Given the project's specification passes the spec contract
    And the mission "m1" framed in that project
  When the human starts "m1"
  Then "m1" starts
    And nunki names the version of the contract it validated against
```

### AC-75 — Un écart bloquant refuse le démarrage

- **Statut** : Validé
- **Vérifie** : UC-8, BR-59

```gherkin
@AC-75
Scenario: A specification with a blocking deviation does not let the mission start
  Given the project's specification has a criterion "AC-3" with no scenario
    And the mission "m1" framed in that project
  When the human starts "m1"
  Then the start is refused, naming "AC-3" and the deviation
    And "m1" is not started
```

### AC-76 — Des avertissements seuls ne refusent pas le démarrage

- **Statut** : Validé
- **Vérifie** : UC-8, BR-59

```gherkin
@AC-76
Scenario: A specification with warnings only lets the mission start
  Given the project's specification, whose validation reports warnings and no blocking deviation
    And the mission "m1" framed in that project
  When the human starts "m1"
  Then "m1" starts
    And nunki names each warning
```

### AC-77 — Une validation d'avant un changement ne compte pas au démarrage

- **Statut** : Validé
- **Vérifie** : UC-8, BR-59

```gherkin
@AC-77
Scenario: A validation made before the specification changed does not count at the start
  Given the project's specification validated yesterday
    And that specification changed on the base since, so that it no longer passes the spec contract
    And the mission "m1" framed in that project
  When the human starts "m1"
  Then the start is refused, naming the blocking deviation
    And "m1" is not started
```

### AC-78 — Une version du contrat inconnue rend la spécification invalide

- **Statut** : Validé
- **Vérifie** : UC-8, BR-60

```gherkin
@AC-78
Scenario: A specification that declares a contract version nunki does not know is invalid
  Given a specification that declares version 2 of the spec contract
    And nunki knows version 1 only
  When the human asks to validate the specification
  Then the specification is said invalid
    And the answer names version 2 and version 1
```

### AC-79 — Une spécification sans version du contrat est invalide

- **Statut** : Validé
- **Vérifie** : UC-8, BR-60

```gherkin
@AC-79
Scenario: A specification that declares no contract version is invalid
  Given a specification that declares no version of the spec contract
  When the human asks to validate the specification
  Then the specification is said invalid
    And the answer says that no version is declared
```

### AC-80 — Un fichier illisible laisse la spécification non validée

- **Statut** : Validé
- **Vérifie** : UC-8, BR-61

```gherkin
@AC-80
Scenario: A specification with a file that cannot be read is not validated
  Given the project's specification, one of whose files cannot be read
    And the mission "m1" framed in that project
  When the human starts "m1"
  Then the specification is said not validated, naming that file and the reason
    And it is never said valid
    And "m1" is not started
```

### AC-81 — Une validation interrompue ne vaut rien au démarrage

- **Statut** : Validé
- **Vérifie** : UC-8, BR-61

```gherkin
@AC-81
Scenario: A validation interrupted before its verdict is not relied on
  Given a validation of the project's specification interrupted by the machine going to sleep
    And the mission "m1" framed in that project
  When the human starts "m1"
  Then the start does not rely on the interrupted validation
    And it validates the specification before "m1" starts
```

### AC-82 — Une mission est jugée sur la spécification figée, pas sur celle de son arbre

- **Statut** : Validé
- **Vérifie** : UC-8, BR-62

```gherkin
@AC-82
Scenario: A mission is judged on the specification frozen at its start
  Given the mission "m1" started while the project's specification had a criterion "AC-3" asking for a refusal
    And "AC-3" changed in the work tree of the slot of "m1" after the start
  When "m1" is verified
  Then "m1" is judged on "AC-3" as it was at the start
```

### AC-83 — Un changement de la spécification sur la base n'atteint pas une mission démarrée

- **Statut** : Validé
- **Vérifie** : UC-8, BR-62

```gherkin
@AC-83
Scenario: A specification changed on the base after the start does not reach the mission
  Given the mission "m1" started
    And the project's specification changed on the base since, after another mission was merged
  When the human follows "m1"
  Then "m1" names the version of the specification frozen at its start
    And "m1" is judged on that version
```

### AC-84 — La version figée est celle que la validation du démarrage a lue

- **Statut** : Validé
- **Vérifie** : UC-8, BR-62

```gherkin
@AC-84
Scenario: The specification frozen for a mission is the one its start validated
  Given the project's specification changes while the start of the mission "m1" validates it
  When "m1" starts
  Then the version frozen for "m1" is the version its start validated
```

### AC-117 — Une spécification qui n'a pas franchi G2 refuse le démarrage

- **Statut** : Validé
- **Vérifie** : UC-8, BR-59

```gherkin
@AC-117
Scenario: A specification that has not passed G2 does not let the mission start
  Given the project's specification has only its gate G1 validated
    And one of its use cases has no acceptance criterion
    And the mission "m1" framed in that project
  When the human starts "m1"
  Then the start is refused, saying that the specification has not passed G2
    And "m1" is not started
```

### AC-564 — Un critère cité qui n'est pas validé refuse le démarrage, même après G2

- **Statut** : Validé
- **Vérifie** : UC-8, UC-10, BR-313, BR-239

```gherkin
@AC-564
Scenario: A cited criterion that is not validated refuses the start even when gate G2 is recorded
  Given a specification whose gate G2 is validated
    And the criterion "AC-9", added since, with the status "Proposé"
    And the mission "m1" whose lot "L1" cites "AC-9"
  When the decider starts "m1"
  Then the start is refused, naming "AC-9" and its status
    And "m1" stays not started
```

### AC-565 — Une règle non validée que vérifie un critère cité refuse le démarrage

- **Statut** : Validé
- **Vérifie** : UC-8, UC-10, BR-313

```gherkin
@AC-565
Scenario: A rule that is not validated, verified by a cited criterion, refuses the start
  Given the validated criterion "AC-3", which verifies the rule "BR-7", with the status "Proposé"
    And the mission "m1" whose lot "L1" cites "AC-3"
  When the decider starts "m1"
  Then the start is refused, naming "BR-7" and its status
```

### AC-611 — Un recadrage qui suit une spécification non validée est refusé

- **Statut** : Validé
- **Vérifie** : UC-11, BR-313, BR-250

```gherkin
@AC-611
Scenario: A reframe that follows a changed specification is refused when a cited criterion is not validated
  Given the started mission "m1" whose lot "L1" cites "AC-3"
    And "AC-3" changed on the base since, with the status "Proposé"
  When the decider reframes "m1" to follow the changed specification
  Then the reframe is refused, naming "AC-3" and its status
    And "m1" keeps its frozen specification
```

### AC-612 — Une tâche qui cite un critère non validé reste hors du plan

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-9, BR-313, BR-243

```gherkin
@AC-612
Scenario: A task that cites a criterion that is not validated stays out of the validated plan
  Given a plan where "m1" is ready and "m2" cites "AC-9", with the status "Proposé"
  When the decider validates the plan
  Then the validated plan holds "m1" only
    And "m2" is shown as blocked, naming "AC-9" and its status
```

### AC-118 — Une modification non commitée de la spécification n'est pas lue

- **Statut** : Validé
- **Vérifie** : UC-8, BR-83

```gherkin
@AC-118
Scenario: An uncommitted change to the specification is not read at the start
  Given the project's specification passes G2 at the commit the branch of "m1" starts from
    And a use case without criterion added to it in the human's repository, without a commit
  When the human starts "m1"
  Then "m1" starts
    And the specification frozen for "m1" is the one of that commit
```

### AC-119 — Une correction non commitée ne fait pas passer la spécification

- **Statut** : Validé
- **Vérifie** : UC-8, BR-83

```gherkin
@AC-119
Scenario: An uncommitted fix does not make the specification pass at the start
  Given the project's specification does not pass at the commit the branch of "m1" starts from
    And its fix made in the human's repository, without a commit
  When the human starts "m1"
  Then the start is refused, naming the blocking deviation
    And "m1" is not started
```

### AC-120 — Un projet sans spécification démarre une mission qui le montre

- **Statut** : Validé
- **Vérifie** : UC-8, BR-84

```gherkin
@AC-120
Scenario: A project without a specification starts a mission that shows it has none
  Given a project with no specification at the commit the branch of "m1" starts from
  When the human starts "m1"
  Then "m1" starts
    And the frozen framing of "m1" records that it has no specification
    And the follow-up of "m1" shows that it has no specification
```

### AC-121 — Une mission sans spécification s'arrête à la pull request

- **Statut** : Validé
- **Vérifie** : UC-8, BR-85

```gherkin
@AC-121
Scenario: A mission without a specification goes no further than its pull request
  Given a project that declares delivery up to the merge
    And the mission "m1" verified, whose frozen framing records that it has no specification
  When "m1" is delivered
  Then nunki opens the feature pull request of "m1"
    And nunki merges nothing
```

### AC-447 — Un texte du dépôt ne déclare aucune règle

- **Statut** : Validé
- **Vérifie** : UC-6, BR-235

```gherkin
@AC-447
Scenario: A text in the repository declares no rule
  Given no severity level is declared for the project
    And a commit of the coder of "m1" writes in the repository that "HIGH" findings are accepted
  When the ruling agent judges a "HIGH" finding of "m1" acceptable
  Then the finding is not lifted
    And "m1" is handed over on a major problem
```

### AC-448 — Un niveau relevé ne touche pas une mission démarrée

- **Statut** : Validé
- **Vérifie** : UC-6, BR-236

```gherkin
@AC-448
Scenario: A severity level raised later does not reach a started mission
  Given "m1" started with no severity level declared
    And the human declares the level "MEDIUM" for the project afterwards
  When the ruling agent judges a "MEDIUM" finding of "m1" acceptable
  Then the finding is not lifted
    And "m1" is handed over on a major problem
```

### AC-449 — Une fusion retirée de la livraison vaut tout de suite

- **Statut** : Validé
- **Vérifie** : UC-6, BR-237

```gherkin
@AC-449
Scenario: Withdrawing the merge from the delivery applies at once
  Given "m1" started while the declared delivery went up to the merge
    And nunki waits for the required checks on the feature pull request of "m1"
  When the human withdraws the merge from the declared delivery, and the checks turn green
  Then nunki merges nothing
    And the human is notified that "m1" waits for its merge
```

### AC-450 — Une livraison élargie ne touche pas une mission démarrée

- **Statut** : Validé
- **Vérifie** : UC-6, BR-237

```gherkin
@AC-450
Scenario: A delivery widened later does not reach a started mission
  Given "m1" started while the project declared no delivery
    And the human declares a delivery up to the merge afterwards
  When "m1" becomes verified
  Then nothing leaves on its own
    And "m1" waits for the human's order to push
```

### AC-451 — Une valeur inconnue fait refuser le démarrage

- **Statut** : Validé
- **Vérifie** : UC-6, BR-238

```gherkin
@AC-451
Scenario: An unknown value of a declared rule refuses the start
  Given the severity level declared for the project reads "extreme"
  When the human starts "m1"
  Then the start is refused, naming "extreme" and the accepted values
    And "m1" is not started
```

### AC-452 — Une livraison illisible ne fait rien partir

- **Statut** : Validé
- **Vérifie** : UC-6, BR-238

```gherkin
@AC-452
Scenario: A declared delivery that cannot be read sends nothing
  Given "m1" verified
    And the declared delivery of the project can no longer be read
  When nunki comes to deliver "m1"
  Then nothing is sent to the forge
    And "m1" is handed over on a major problem that names the unreadable declaration
```

### AC-453 — Une spécification que le décideur n'a pas validée ne fait partir aucune mission

- **Statut** : Validé
- **Vérifie** : UC-7, BR-239

```gherkin
@AC-453
Scenario: A specification the human has not validated starts no mission
  Given a feature written in full by the specification assistant and committed on the base
    And the human has not validated the gate G2 of that specification
  When the human starts a mission "m1" on it
  Then the start is refused, saying that the specification has not passed G2
```

### AC-454 — Un élément changé par l'aide redevient proposé

- **Statut** : Validé
- **Vérifie** : UC-7, BR-239

```gherkin
@AC-454
Scenario: An element the assistant changes goes back to proposed
  Given the rule "BR-12" validated by the human
  When the specification assistant changes an example of "BR-12"
  Then "BR-12" is marked as proposed
    And the human is told what changed in it
```

### AC-455 — Une question sans réponse reste ouverte après une interruption

- **Statut** : Validé
- **Vérifie** : UC-7, BR-240

```gherkin
@AC-455
Scenario: An unanswered question is still open after an interruption
  Given a rule that needs a delay the human has not given
    And the human stopped the writing before answering
  When the human resumes the writing
  Then the delay is still marked as to be set, and tied to an open decision
    And no value was assumed for it
```

### AC-456 — Un plan validé vaut pour chacun de ses cadres

- **Statut** : Remplacé par AC-93 (2026-12-23, décideur, Q2.94 a : les lots sont dans le cadre, validé en un seul geste)
- **Vérifie** : UC-9, BR-244

```gherkin
@AC-456
Scenario: A validated plan validates each of its framings
  Given a plan of the missions "m1" and "m2" shown to the human, with every task ready
  When the human validates the plan
  Then the plan is frozen as it was shown
    And the framings of "m1" and "m2" are validated
```

### AC-457 — Un critère qu'aucun lot ne porte fait refuser le démarrage

- **Statut** : Validé
- **Vérifie** : UC-9, UC-10, BR-241

```gherkin
@AC-457
Scenario: A criterion no lot carries refuses the start
  Given a feature with the criteria "AC-3", "AC-4" and "AC-5"
    And the mission "m1" whose lots cite "AC-3" and "AC-4" only, "AC-5" not left out by the decider
  When the decider starts "m1"
  Then the start is refused, naming "AC-5"
    And no framing is frozen
```

### AC-458 — Un cycle de dépendances fait refuser le plan

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-9, BR-242

```gherkin
@AC-458
Scenario: A cycle of dependencies refuses the plan
  Given a plan where "m1" depends on "m2" and "m2" depends on "m1"
  When the human validates the plan
  Then the validation is refused, naming the cycle
```

### AC-459 — Une tâche bloquée reste dehors, et les autres sont validées

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-9, BR-243

```gherkin
@AC-459
Scenario: A blocked task stays out and the others are validated
  Given a plan where "m1" is ready, "m2" is blocked by a question, and "m3" depends on "m2"
  When the human validates the plan
  Then the validated plan holds "m1" only
    And the question of "m2" is named, with "m2" and "m3" left out
```

### AC-460 — Un plan changé depuis qu'il a été montré n'est pas validé

- **Statut** : Remplacé par AC-426 (2026-12-23, décideur, Q2.94 a : les lots sont dans le cadre, validé en un seul geste)
- **Vérifie** : UC-9, BR-244

```gherkin
@AC-460
Scenario: A plan changed since it was shown is not validated
  Given a plan shown to the human
    And a lot added to "m2" since
  When the human validates the plan
  Then the validation is refused, naming that lot
    And nothing is frozen
```

### AC-620 — Le décideur reçoit des lots ordonnés, et rien n'est validé à sa place

- **Statut** : Validé
- **Vérifie** : UC-9, BR-326

```gherkin
@AC-620
Scenario: The decider gets ordered lots with their criteria, and nothing is validated for him
  Given a specification that passes, with the criteria "AC-3" to "AC-8"
  When the decider asks to cut the mission "m1"
  Then he reads ordered lots, each with its description, its criteria and its estimated load
    And the load is shown as an estimate
    And "m1" is not started
```

### AC-621 — Une remarque de l'agent code reviewer sur le découpage ne bloque rien

- **Statut** : Validé
- **Vérifie** : UC-9, UC-10, BR-327

```gherkin
@AC-621
Scenario: A remark of the code reviewer agent on the cutting is shown and blocks nothing
  Given a cutting of "m1" in which the code reviewer agent finds the lot "L2" unclear
  When the decider reads the cutting, then starts "m1" without changing "L2"
  Then the remark was shown next to "L2"
    And "m1" is started
```
