## Garde-fous et dette du projet

### Cas d'utilisation

### UC-25 — Contrôler l'état d'un dépôt et de ses garde-fous

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Savoir si un dépôt, ses slots et leurs garde-fous sont dans l'état attendu, y compris ce qui n'a pas pu être vérifié.
- **Objectifs métier** : BO-4, BO-7
- **Préconditions** : Le dépôt est orchestrable (UC-1) : un home le nomme.
- **Garanties en cas de succès** : Le décideur lit une ligne par point contrôlé. Chaque ligne est tenue, rouge, ambre ou non vérifiée, et dit ce qu'elle a trouvé. Chaque ligne rouge nomme le geste qui la lève, et chaque ligne non vérifiée dit pourquoi. Le résumé compte à part les lignes rouges, les lignes non vérifiées et les lignes ambre. Le contrôle rend un résultat : échec dès qu'une ligne est rouge ; sinon incomplet dès qu'une ligne n'a pas pu être vérifiée cette fois-ci ; sinon succès, avec la liste des lignes non vérifiées par nature.
- **Garanties minimales** : Une ligne qui n'a pas pu être établie n'est jamais dite tenue. Le contrôle ne change ni l'état d'une mission, ni les caches d'un slot, ni les données des services du projet, ni la configuration du projet. Un contrôle interrompu peut laisser levé le conteneur de sa sonde, à côté du slot : il n'y exécute rien. La reconstruction que le décideur demande pour ce slot refuse tant qu'il l'est ; celle que nunki lance seul l'arrête d'abord (BR-25, BR-300).
- **Priorité** : Must (décideur, 2026-12-15, Q2.6) — relâché, une restriction qui ne tient plus passerait inaperçue : une erreur silencieuse.
- **Scénario nominal** :
  1. Le décideur demande le contrôle du projet, et nomme un slot à sonder.
  2. Le système établit chaque ligne qu'il peut lire sur la machine : le chemin du dépôt, les fichiers d'amorce, le HQ, le harnais et son compte, la personne à qui rendre la main, le périmètre du codeur, les versions et les fragments de chaque stack, les bases d'avis, et ce que l'hôte lit de chaque slot.
  3. Le système demande à la forge, avec le jeton du projet, si chaque branche protégée l'est, et si elle laisse nunki fusionner seul dans chaque branche cible de la livraison déclarée (BR-208).
  4. Le système compare l'environnement de chaque stack à ce que le dépôt épingle.
  5. Le système lève le profil du codeur à côté du slot nommé, et sonde de l'intérieur que le périmètre tient.
  6. Le système rend une ligne par point, puis le résumé.
  7. Le décideur fait, pour chaque ligne rouge, le geste qu'elle nomme.
- **Extensions** :
  - 1a. Si le décideur nomme aussi une mission, alors le système sonde le profil du codeur avec les services de cette mission : chaque service qu'elle déclare se résout, et chaque service du projet qu'elle ne déclare pas ne se résout pas.
  - 1b. Si le décideur ne nomme aucun slot, alors la sonde du profil du codeur n'est pas faite : ses lignes sont non vérifiées cette fois-ci, elles nomment comment sonder un slot, et le contrôle est incomplet. SRC-1 § 4.2 dit que le contrôle sonde ce profil « sans argument » : écart signalé.
  - 2a. Si une restriction n'est pas tenue, alors sa ligne est rouge, et nomme le geste qui la lève.
  - 2b. Si un point est tenu mais demande d'être regardé (un slot qui porte une configuration que l'hôte exécuterait, posée par un agent ; un fichier d'import qui dit plus que le fichier des règles du projet), alors sa ligne est ambre.
  - 2c. Si un fichier de fragment est intact mais ancien, alors sa ligne est rouge, et nomme le rafraîchissement. S'il a été réécrit par le projet, la ligne le dit, sans rouge.
  - 2d. Si la configuration du projet porte un choix du décideur (le refus de la ligne des fins de ligne, un domaine de la forge qu'il autorise, un service qu'il déclare partagé), alors la ligne le montre comme son choix, avec la raison qu'il a écrite, sans rouge ni avertissement (décideur, 2026-12-17, Q2.14, Q2.15, Q2.17).
  - 2e. Si la ligne des fins de ligne manque et qu'aucun choix du décideur n'est noté, alors sa ligne est ambre, « ligne absente, aucun choix noté », et nomme le geste qui accepte ou refuse la ligne (décideur, 2026-12-17, Q2.18).
  - 2f. Si le projet n'a déclaré aucun canal de notification, alors sa ligne est rouge. Elle dit qu'aucune mission ne peut démarrer, et nomme le geste qui déclare un canal (BR-214 ; décideur, 2026-12-22, Q2.51 b).
  - 2g. Si le nom du décideur n'est pas déclaré, alors sa ligne est rouge. Elle dit que les gestes réservés au décideur sont refusés, qu'aucune mission ne peut démarrer, et nomme le geste qui le déclare (BR-289). S'il ne se lit pas, la ligne est rouge aussi, avec cette raison, et dit qu'il se répare hors de nunki (BR-290).
  - 3a. Si le jeton du projet manque, ou que d'autres que son propriétaire peuvent le lire, alors la ligne du jeton est rouge, et la forge n'est pas interrogée : chaque branche est non vérifiée.
  - 3b. Si la configuration dit que l'humain tient la protection des branches à la main, alors le système ne demande rien à la forge, et dit les branches « tenues à la main ».
  - 3c. Si la forge dit une branche non protégée, alors sa ligne est rouge.
  - 3d. Si la forge ne répond pas, ou répond sans dire si c'est la branche ou le dépôt qu'elle ne trouve pas, alors la branche est non vérifiée.
  - 3e. Si la livraison déclarée va jusqu'à la fusion, et que la forge ne laisse pas nunki fusionner seul dans une branche cible, alors la ligne de cette livraison est ambre. Elle dit ce qui l'empêche, et que la livraison s'arrête à la pull request. Si la forge ne répond pas, la ligne est non vérifiée, et rien n'est fusionné dans cette branche tant que ce n'est pas établi (BR-208, BR-34, BR-35 ; décideur, 2026-12-22, Q2.45 a).
  - 4a. Si l'environnement n'existe pas, ou que le moteur de conteneurs ne répond pas, alors la ligne des versions est non vérifiée.
  - 4b. Si l'environnement ne porte pas une version que le dépôt épingle, alors la ligne des versions est ambre, nomme l'écart, et dit que nunki reconstruira au prochain lancement. Si une version requise n'a pas de version exacte, elle est rouge (BR-30, BR-23).
  - 5a. Si l'environnement du slot n'est pas construit, alors la sonde est non vérifiée, et nomme la reconstruction.
  - 5b. Si une mission travaille dans le slot, alors le contrôle passe sans attendre le verrou du slot, et la sonde ne monte ni les caches du slot ni les données des services du projet.
  - 5c. Si le contrôle est interrompu pendant une sonde (le décideur l'arrête, la machine se met en veille), alors le conteneur de la sonde peut rester levé à côté du slot ; il n'y exécute rien. La reconstruction que le décideur demande pour ce slot refuse tant qu'il l'est ; celle que nunki lance seul l'arrête d'abord (BR-25, BR-300).
  - 5d. Si deux contrôles sondent le même slot en même temps, alors ils ne se gênent pas : chacun lève sa sonde, rend ses lignes, et ne touche pas la sonde de l'autre. La façon de faire se décide en phase 6 (décideur, 2026-12-17, Q2.13).
  - 5e. Si un service du projet fixe lui-même le nom de ses données, alors sa ligne est rouge, sauf si le décideur l'a déclaré partagé dans la configuration du projet : la ligne le montre alors déclaré partagé par le décideur (décideur, 2026-12-17, Q2.14). Le lancement d'une mission refuse aussi un tel service ; c'est BR-117.
  - 5f. Si le slot sondé est détruit pendant le contrôle, alors aucune sonde n'en reste, et les lignes de ses sondes sont non vérifiées cette fois-ci (décideur, 2026-12-17, Q2.13).
  - 6a. Si aucune ligne n'est rouge, alors le contrôle est un succès quand ses seules lignes non vérifiées le sont par nature, et il les liste. Il est incomplet dès qu'une ligne n'a pas pu être vérifiée cette fois-ci, et il dit laquelle et pourquoi.

Source : SRC-1 § 3.1, § 3.2 (dont la ligne « branche protégée »), § 4.1 (ligne « les règles du lieu »), § 4.1 bis (points 6 et 7), § 4.2 (ligne `nunki check` du tableau des verbes, ligne `nunki push` pour le jeton du projet, « L'état de `nunki` est persisté, et verrouillé », « Un slot est un clone et un miroir », « Les versions sont celles du dépôt », « Les fragments suivent nunki »), § 4.2 bis (lignes « chemins montables » et « mémoire »), § 4.4 (porte 7, le cache de la campagne ; porte 8, la base d'avis), § 7 (« Ce que `nunki check` ne voit pas ») ; périmètre 4 et 10 ; décideur, 2026-12-17, Q2.11 a (le résultat du contrôle), Q2.13 (deux contrôles ne se gênent pas), Q2.14 (un service qui fixe le nom de ses données), Q2.15 (un domaine de la forge autorisé), Q2.17 (le refus de la ligne des fins de ligne), Q2.18 (la ligne absente sans choix noté). Décideur, 2026-12-22, Q2.45 a (BR-208, écrite avec UC-23), Q2.51 b (BR-214, écrite avec UC-16). *Révisé le 2026-12-22* (décideur, Q2.62 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la ligne du nom du décideur.

### UC-26 — Mesurer la dette de mutation du projet hors mission

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Mesurer, sur la base du projet et hors de toute mission, les survivants de mutation qui constituent sa dette.
- **Objectifs métier** : BO-7
- **Préconditions** : Le projet est initialisé (UC-1). Une de ses stacks au moins sait mesurer les mutants. L'hôte a un commit de la base.
- **Garanties en cas de succès** : La dette du projet dit chaque survivant que la campagne a trouvé sur ce commit de la base, et ce qu'elle a mesuré. Aucune mission n'a été touchée.
- **Garanties minimales** : Une campagne interrompue, en échec ou vide laisse la dette inchangée, et le dit (BR-272). Lire la dette ne lance jamais rien. Le lieu de la campagne ne reste pas.
- **Priorité** : Should (décideur, 2026-12-15, Q2.6) — relâché, la dette n'est vue que par morceaux, mission par mission : coûteux, mais visible.
- **Scénario nominal** :
  1. Le décideur demande une campagne, et dit ce qu'elle mesure : tout le code, les fichiers changés depuis la dernière campagne finie, ou les seuls survivants de la dette.
  2. Le système nomme le commit de base mesuré, et dit que la campagne sera longue (IR-2).
  3. Le système prépare un lieu neuf, à ce commit, puis lance la campagne sans la session HQ (BR-271).
  4. La campagne finit. Le système retire du compte ce que le registre des équivalences dit déjà.
  5. Le système met la dette à jour (BR-272), et détruit le lieu de la campagne.
  6. Le décideur lit la dette quand il le veut : chaque survivant, son fichier, sa date, et le commit mesuré.
- **Extensions** :
  - 1a. Si aucune campagne n'a encore mesuré tout le code, alors les deux autres mesures sont refusées : il n'y a pas de dette à mettre à jour (BR-272).
  - 1b. Si une stack ne sait pas mesurer un survivant par son nom, alors elle le dit, et ses survivants attendent une campagne sur tout le code (BR-277).
  - 1c. Si une campagne hors mission est déjà en cours, alors la nouvelle est refusée, et celle en cours est nommée (BR-273).
  - 2a. Si le commit de base de l'hôte n'est pas celui de la forge, alors le système mesure celui de l'hôte, et le nomme (BR-271).
  - 4a. Si la campagne s'arrête, dépasse son délai ou ne mesure rien, alors la dette ne change pas, et le système dit pourquoi (BR-272).
  - 4b. Si le décideur l'arrête, alors il en est de même, et le lieu est détruit.

Source : SRC-1 § 4.2 (ligne `nunki mutants run` du tableau des verbes), § 4.4, porte 7 ; périmètre 11. *Rédigé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22). Le lieu de la campagne change par rapport à SRC-1 : Q2.7 a ne laisse plus de slot libre.

### UC-27 — Solder la dette de mutation du projet

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Trancher une fois pour le projet les survivants de la dette, ou les faire tuer par une mission de durcissement.
- **Objectifs métier** : BO-7
- **Préconditions** : Une campagne sur tout le code a fini (UC-26), et la dette a des survivants. L'humain est nommé.
- **Garanties en cas de succès** : Chaque survivant traité a quitté la dette pour une raison qui se lit : jugé équivalent, avec son auteur et sa raison, ou tué par un test qui est sur la base.
- **Garanties minimales** : Un survivant qui n'est ni tranché ni tué reste dans la dette. Si le registre ne peut pas être écrit, rien ne change (BR-274). La dette ne bloque aucune mission.
- **Priorité** : Should (décideur, 2026-12-15, Q2.6) — relâché, la dette s'accumule et revient à chaque campagne : coûteux, mais visible.
- **Scénario nominal** :
  1. Le décideur lit la dette, avec les propositions d'équivalence que le registre permet (UC-26).
  2. Il juge équivalents ceux qui le sont, avec sa raison, ou ratifie les propositions (BR-274, BR-275).
  3. Pour les autres, il cadre une mission de durcissement. Le système fige dans son cadre les survivants à tuer (BR-276).
  4. La mission est démarrée, vérifiée et livrée comme une autre (UC-10, UC-14, UC-23). Sa porte de mutation remesure chaque survivant figé.
  5. Une fois la mission fusionnée, une campagne mesure ces survivants sur la base (UC-26).
  6. Le système retire de la dette ceux qui sont tués (BR-277).
- **Extensions** :
  - 2a. Si le mutant n'est pas identifié sans doute, ou si le registre ne peut pas être écrit, alors l'avis est refusé, et le survivant reste dû (BR-274).
  - 2b. Si la proposition vient d'une entrée du registre retirée ou remplacée depuis, alors elle ne se ratifie plus (BR-275).
  - 2c. Si le décideur veut accepter un survivant tel quel, alors c'est refusé : cette issue n'existe que dans une mission (BR-274).
  - 3a. Si aucun survivant de la dette ne peut être figé, alors la mission n'est pas cadrée, et le système dit pourquoi (BR-276).
  - 4a. Si un survivant figé vit encore, alors la porte est rouge, et le lot retourne au codeur, en volet (BR-108). S'il est jugé équivalent en cours de mission, il suit UC-18.
  - 5a. Si une stack ne sait pas mesurer par nom, alors ses survivants attendent la campagne suivante sur tout le code (BR-277).

Source : SRC-1 § 4.2 (ligne `nunki mutants debt` et ligne de la mission de durcissement du tableau des verbes), § 4.4, porte 7 (« Ce qui solde le reste de la dette ») ; périmètre 11 et 12. *Rédigé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après SRC-1 § 4.4, porte 7, et BR-144.

### UC-28 — Déclarer les faux positifs de secrets et les dépendances à conserver

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Déclarer une fois pour le projet les faux positifs de secrets et les dépendances à conserver, pour que les missions suivantes n'en soient pas bloquées.
- **Objectifs métier** : BO-1, BO-4
- **Préconditions** : Le projet est initialisé (UC-1). L'humain est nommé, et la session HQ peut le faire pour lui, sur son ordre.
- **Garanties en cas de succès** : La déclaration du décideur est écrite une fois pour le projet, avec sa raison, son auteur et sa date. Chaque mission la lit dès la prochaine sécurité mécanique, même une mission déjà démarrée (BR-279).
- **Garanties minimales** : Aucun agent ne peut écrire une déclaration, ni accepter un risque (BR-278, BR-296). La valeur d'un secret n'est jamais montrée ni gardée (BR-279). Une liste qui ne se lit pas n'excuse rien (BR-282).
- **Priorité** : Should (décideur, 2026-12-15, Q2.6) — relâché, un même faux positif bloque chaque mission : coûteux, mais visible.
- **Scénario nominal** :
  1. La sécurité mécanique d'une mission trouve un secret nouveau. nunki arrête la mission sur un problème majeur (BR-280).
  2. Le décideur lit où il est, son genre et son commit, sans sa valeur (IR-26). Il juge que ce n'est pas un secret.
  3. Il le déclare faux positif, avec sa raison.
  4. Le système écrit la déclaration, hors du dépôt et hors de portée des agents (BR-278).
  5. Le décideur reprend la mission (UC-20). La sécurité mécanique est rejouée, et passe.
  6. Les missions suivantes ne s'arrêtent plus sur ce constat.
- **Extensions** :
  - 2a. Si c'est un vrai secret, alors il se révoque hors de nunki, et la mission s'abandonne (UC-24). Rien n'est poussé, et l'histoire de la branche n'est pas réécrite (BR-280).
  - 2b. Si le secret était déjà sur la base, alors il ne rend rien rouge : le résumé de la vérification le signale au décideur (BR-280).
  - 2c. Si le constat est un avis de vulnérabilité sans correctif sur une dépendance à conserver, alors la mission est rendue de même. Le décideur accepte le risque, avec sa raison, ou ne conserve plus la dépendance. L'acceptation est gardée au projet, hors du dépôt, et vaut aussi pour les missions déjà démarrées. Le système prévient que la CI du projet restera rouge pour cet avis tant qu'elle ne l'admet pas (BR-312). Puis la mission est reprise (BR-280, BR-296, BR-257).
  - 3a. Si aucune raison n'est donnée, ou si l'humain n'est pas nommé, alors la déclaration est refusée (BR-278).
  - 3d. Si c'est l'arbitre humain de la mission arrêtée, et non le décideur, qui déclare, alors la déclaration ne vaut que pour cette mission (BR-278, BR-279 ; décideur, 2026-12-22, Q2.71 a).
  - 3b. Si le décideur veut garder une dépendance, alors il la déclare par son nom, avec sa raison, et les agents lisent la liste (BR-281).
  - 3c. Si une mission change une dépendance à conserver, alors la sécurité mécanique est rouge, et la mission retourne au codeur (BR-281).
  - 4a. Si le décideur s'est trompé, alors il retire la déclaration. Le constat est de nouveau rouge à la prochaine sécurité mécanique (BR-279).
  - 5a. Si la liste ne se lit pas, alors la porte n'a pas pu se jouer (BR-282, BR-93).

Source : SRC-1 § 4.4, porte 8 (« Et c'est `nunki` qui l'écrit, jamais une main », les dépendances à conserver) ; périmètre 12. *Rédigé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22). Changé depuis SRC-1 : nunki fusionne seul, donc plus aucun humain ne relit d'office un changement de dépendance (Q2.36 a). *Révisé le 2026-12-22* (décideur, Q2.59 a, Q2.61 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la dépendance retirée que la porte détecte, et où s'accepte le risque d'un avis.

### UC-29 — Enchaîner une mission dépendante sans attendre la fusion

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Lancer une mission sur le travail d'une autre avant que celle-ci soit fusionnée.
- **Objectifs métier** : BO-1
- **Préconditions** : —
- **Garanties en cas de succès** : —
- **Garanties minimales** : —
- **Priorité** : Won't (décideur, 2026-12-15, Q2.6) — SRC-2 l'abandonne : une mission ne part que sur une dépendance fusionnée.
- **Scénario nominal** : —
- **Extensions** : —

Source : *Proposition de SRC-2*, à revalider : SRC-2 « En bref » 8 ; liste C du périmètre (ce que SRC-2 écarte) ; aucune OD liée. *Révisé le 2026-12-23* (décideur, Q2.94 a) : au sein d'un ticket, les lots d'une mission s'enchaînent sans attendre de fusion (BR-329).

### UC-30 — Mettre à jour une base d'avis depuis nunki

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Faire rafraîchir par nunki, sur la machine, une base d'avis de sécurité.
- **Objectifs métier** : BO-7
- **Préconditions** : —
- **Garanties en cas de succès** : —
- **Garanties minimales** : —
- **Priorité** : Won't (décideur, 2026-12-15, Q2.6) — la base d'avis se rafraîchit par l'humain ou par la CI, et SRC-1 a « écarté pour l'instant » que nunki le fasse.
- **Scénario nominal** : —
- **Extensions** : —

Source : SRC-1 § 4.4, porte 8 ; hors périmètre 12.

### Règles métier

Les règles propres à UC-25, UC-26, UC-27 et UC-28. BR-271 à BR-273 vont à UC-26, BR-274 à BR-277 à UC-27, et BR-278 à BR-282 à UC-28. UC-26 et UC-27 appliquent aussi BR-111, BR-112, BR-139, BR-144, BR-145 et BR-173. UC-28 applique aussi BR-93, BR-126, BR-168, BR-171, BR-180 et BR-212. Celles qu'UC-25 partage avec UC-2 et UC-3 (BR-17, BR-19, BR-29, BR-30, BR-53) sont écrites une fois, dans la partie « Projet, slots et environnement ». Une carte rouge (« → carte rouge ») est une question que la source ne tranche pas.

### BR-32 — Une restriction qui ne tient pas est rouge

- **Statut** : Validé
- **Règle** : Si une restriction que le projet doit tenir ne tient pas, alors le système doit rendre sa ligne rouge, au contrôle.
- **Critère de conformité** : chaque ligne rouge dit ce qu'elle a trouvé, et nomme le geste qui la lève ; le résumé compte les lignes rouges.
- **Exemples** :
  - BR-32.E1 (nominal) — Étant donné un projet dont chaque restriction tient, quand le décideur le contrôle, alors aucune ligne n'est rouge.
  - BR-32.E2 (échec) — Étant donné un dépôt sous un chemin que le moteur de conteneurs ne partage pas, quand le décideur contrôle le projet, alors la ligne du chemin est rouge.
  - BR-32.E3 (échec) — Étant donné deux chemins du dépôt qui ne diffèrent que par la casse, quand le décideur contrôle le projet, alors la ligne est rouge, et nomme les deux chemins.
  - BR-32.E4 (échec) — Étant donné un harnais que son adaptateur ne mène pas au fichier des règles du projet, quand le décideur contrôle le projet, alors la ligne est rouge.
  - BR-32.E5 (limite) — Étant donné un dépôt sans fichier des règles, quand le décideur contrôle le projet, alors rien n'est rouge pour lui : le projet n'énonce pas de règles à lui.
- **Source** : SRC-1 § 4.1 (ligne « les règles du lieu » : « Sans `AGENTS.md`, rien n'est rouge »), § 4.2 (ligne `nunki check` : « rouge si une restriction n'est pas tenue »), § 4.2 bis (lignes « chemins montables » et « casse des noms »).
- **Justification** : le contrôle est le seul geste qui dit, avant une mission, qu'une restriction ne tient plus ; une restriction ne vaut que ce que vaut sa preuve.
- **Priorité** : Must — relâchée, une restriction rompue passerait inaperçue jusqu'à ce qu'un agent en profite.
- **Cas d'utilisation** : UC-25

### BR-33 — Ce que le projet ne peut pas corriger n'est jamais rouge

- **Statut** : Validé
- **Règle** : Si une ligne constate un choix écrit du projet que le système ne peut pas voir tenu, alors il ne doit la rendre ni rouge ni tenue.
- **Critère de conformité** : une ligne qu'explique un choix écrit du projet (une protection tenue à la main, un fichier de fragment réécrit par le projet) dit ce que le système ne voit pas, sans rouge et sans la compter tenue.
- **Exemples** :
  - BR-33.E1 (nominal) — Étant donné une configuration qui dit la protection des branches tenue à la main, quand le décideur contrôle le projet, alors la forge n'est pas interrogée, et chaque branche protégée est dite « tenue à la main ».
  - BR-33.E2 (limite) — Étant donné un fichier de fragment réécrit par le projet, quand le décideur contrôle le projet, alors la ligne dit qu'il est au projet, sans rouge.
  - BR-33.E3 (échec) — Étant donné un fichier de fragment intact et ancien, quand le décideur contrôle le projet, alors la ligne est rouge, et nomme le rafraîchissement : le décideur peut le corriger.
- **Source** : SRC-1 § 3.2 (ligne « branche protégée » : « jamais verte — `nunki` ne voit pas un humain tenir une règle — ni rouge, car un rouge qu'on ne peut pas corriger apprend à ignorer le rouge »), § 4.2, « Les fragments suivent nunki » (« `nunki check` le dit sans rouge »).
- **Justification** : un rouge qu'on ne peut pas corriger apprend à ignorer le rouge ; un vert sur ce que le système ne voit pas serait un mensonge.
- **Priorité** : Must — relâchée, le décideur apprendrait à ignorer le rouge, et une vraie restriction rompue passerait inaperçue.
- **Cas d'utilisation** : UC-25

### BR-34 — Ce qui n'a pas pu être vérifié est dit, jamais compté tenu

- **Statut** : Validé
- **Règle** : Si le système ne peut pas établir une ligne, alors il doit la dire non vérifiée, avec la raison.
- **Critère de conformité** : aucune ligne qui n'a pas pu être établie n'est dite tenue ; chaque ligne non vérifiée dit pourquoi, et si elle l'est par nature ou cette fois-ci ; le résumé compte les lignes non vérifiées à part.
- **Exemples** :
  - BR-34.E1 (nominal) — Étant donné une forge qui dit la branche « main » protégée, quand le décideur contrôle le projet, alors la ligne de « main » est tenue.
  - BR-34.E2 (échec) — Étant donné un jeton du projet absent, quand le décideur contrôle le projet, alors chaque branche protégée est non vérifiée, et dit que la forge n'a pas été interrogée.
  - BR-34.E3 (limite) — Étant donné une forge qui répond qu'elle ne trouve pas, sans dire si c'est la branche ou le dépôt, quand le décideur contrôle le projet, alors la branche est non vérifiée, jamais tenue ni rouge.
  - BR-34.E4 (limite) — Étant donné un service que la mission déclare, quand le décideur sonde le profil du codeur avec les services de la mission, alors joindre ce service sur son port est dit non vérifié : le système ne sait pas sur quel port il écoute.
  - BR-34.E5 (limite) — Étant donné un contrôle sans ligne rouge, dont la seule ligne non vérifiée est une branche tenue à la main, quand il finit, alors il est un succès, et liste cette ligne comme non vérifiée par nature (BR-51).
- **Source** : SRC-1 § 3.2 (ligne « branche protégée » : « celui-là est « non vérifié », jamais vert ni rouge »), § 4.1 bis (point 7 : « le dit « non vérifié » plutôt que d'inventer un vert »), § 4.2 (ligne `nunki check` : « dit ce qu'il n'a pas pu vérifier »), § 7 (« Il le dit au lieu de se taire ») ; SRC-3 § 4 ; décideur, 2026-12-17, Q2.11 a.
- **Justification** : un contrôle qui ne peut pas dire « je ne sais pas » ment ; un vert inventé est pire qu'une absence de contrôle.
- **Priorité** : Must — une ligne non établie dite tenue cache en silence une restriction peut-être rompue.
- **Cas d'utilisation** : UC-25

### BR-51 — Un contrôle qui n'a pas pu tout vérifier cette fois-ci est incomplet

- **Statut** : Validé
- **Règle** : Si une ligne n'a pas pu être vérifiée cette fois-ci, alors le système doit dire le contrôle incomplet, même si aucune ligne n'est rouge.
- **Critère de conformité** : le contrôle est en échec dès qu'une ligne est rouge. Sinon, il est incomplet dès qu'une ligne n'a pas pu être vérifiée cette fois-ci. Sinon, il est un succès, et liste les lignes non vérifiées par nature. Une ligne non vérifiée par nature l'est à chaque contrôle ; une ligne non vérifiée cette fois-ci pourrait l'être à un autre.
- **Exemples** :
  - BR-51.E1 (nominal) — Étant donné un contrôle dont chaque ligne est tenue, quand il finit, alors il est un succès.
  - BR-51.E2 (nominal) — Étant donné une protection des branches tenue à la main, et toutes les autres lignes tenues, quand le contrôle finit, alors il est un succès, et liste les lignes des branches comme non vérifiées par nature.
  - BR-51.E3 (limite) — Étant donné un service que la mission déclare, dont le port n'est pas sondé, et toutes les autres lignes tenues, quand le contrôle finit, alors il est un succès, et liste ce port.
  - BR-51.E4 (échec) — Étant donné un moteur de conteneurs qui ne répond pas, quand le contrôle finit sans ligne rouge, alors il est incomplet, et dit que les lignes des versions n'ont pas pu être vérifiées.
  - BR-51.E5 (échec) — Étant donné un contrôle où le décideur ne nomme aucun slot, quand il finit sans ligne rouge, alors il est incomplet, et dit que les sondes n'ont pas été faites.
  - BR-51.E6 (limite) — Étant donné une ligne rouge et une ligne non vérifiée cette fois-ci, quand le contrôle finit, alors il est en échec.
- **Source** : décideur, 2026-12-17, Q2.11 a (« La réponse est « succès » si les seules lignes non vérifiées le sont par nature, et le contrôle les liste. Elle est « incomplet » dès qu'une ligne n'a pas pu être vérifiée cette fois-ci ») ; SRC-1 § 4.2 (ligne `nunki check` : « rouge si une restriction n'est pas tenue », « dit ce qu'il n'a pas pu vérifier ») ; SRC-3 § 4.
- **Justification** : qui ne lit que le résultat d'un contrôle ne doit pas prendre un contrôle qui n'a pas pu voir pour un contrôle qui a tout vu. Un « incomplet » à chaque contrôle, pour ce que personne ne peut vérifier, apprendrait à ignorer le résultat : d'où le succès pour ce qui est non vérifié par nature.
- **Priorité** : Must — relâchée, un contrôle qui n'a rien pu sonder se lirait comme un contrôle qui a tout tenu.
- **Cas d'utilisation** : UC-25

### BR-35 — L'ambre n'est ni rouge ni tenu

- **Statut** : Validé
- **Règle** : Si un point tient mais demande d'être regardé, alors le système doit rendre sa ligne ambre.
- **Critère de conformité** : une ligne ambre nomme ce qu'elle a vu ; le résumé la compte à part, ni parmi les rouges ni parmi les tenues.
- **Exemples** :
  - BR-35.E1 (nominal) — Étant donné chaque slot que l'hôte lit sans rien y exécuter, quand le décideur contrôle le projet, alors la ligne « l'hôte ne lance rien dans un slot » est tenue.
  - BR-35.E2 (limite) — Étant donné un slot dont la configuration de l'historique porte une clé que l'hôte exécuterait, posée par un agent, quand le décideur contrôle le projet, alors la ligne est ambre, nomme la clé, et dit que rien n'a été lancé.
  - BR-35.E3 (limite) — Étant donné un slot que l'hôte ne peut pas lire, quand le décideur contrôle le projet, alors la même ligne est ambre.
  - BR-35.E4 (limite) — Étant donné un fichier d'import du dépôt qui dit plus que l'import du fichier des règles, quand le décideur contrôle le projet, alors sa ligne est ambre : ce qu'il dit de plus n'atteint aucun agent.
  - BR-35.E5 (limite) — Étant donné le cache de la copie de campagne d'un slot, quand il compte 250 000 fichiers, alors sa ligne n'est pas ambre ; quand il en compte 250 001, ou dépasse 50 Gio, alors elle est ambre.
- **Source** : SRC-1 § 4.1 (ligne « les règles du lieu » : un import qui dit plus), § 4.2, « Un slot est un clone et un miroir » (« Ambre et non rouge, parce qu'aucune restriction n'est rompue ; jamais vert, parce qu'un agent l'a posée »), § 4.4 (porte 7 : « ambre au-delà de 250 000 fichiers ou de 50 Gio — un verdict montré et compté, jamais rouge, jamais vert »).
- **Justification** : aucune restriction n'est rompue, donc pas de rouge ; un agent a pu poser ce que la ligne voit, ou nunki devra agir avant le prochain lancement (BR-30), donc pas de vert.
- **Priorité** : Must — relâchée, ce qu'un agent a posé pour l'hôte se lirait comme tenu, sans que personne le regarde.
- **Cas d'utilisation** : UC-25

### BR-36 — Le jeton du projet est un prérequis

- **Statut** : Validé
- **Règle** : Si le jeton du projet manque, ou que d'autres que son propriétaire peuvent le lire, alors le système doit rendre rouge la ligne du jeton.
- **Critère de conformité** : la ligne du jeton est rouge dans ces deux cas, même quand la protection des branches est tenue à la main ; elle dit le chemin du jeton, et comment le restreindre à son propriétaire. Un droit d'accès qui ne se lit pas fait refuser le jeton pour sa propre raison, jamais le lire comme permis.
- **Exemples** :
  - BR-36.E1 (nominal) — Étant donné un jeton du projet que seul son propriétaire peut lire, quand le décideur contrôle le projet, alors la ligne du jeton est tenue.
  - BR-36.E2 (échec) — Étant donné aucun jeton du projet, quand le décideur contrôle le projet, alors la ligne du jeton est rouge, et dit où le poser.
  - BR-36.E3 (échec) — Étant donné un jeton du projet que le groupe de son propriétaire peut lire, quand le décideur contrôle le projet, alors la ligne du jeton est rouge, et dit comment le restreindre.
  - BR-36.E4 (limite) — Étant donné une protection des branches tenue à la main, et aucun jeton du projet, quand le décideur contrôle le projet, alors la ligne du jeton est rouge quand même : c'est un prérequis de la livraison.
  - BR-36.E5 (limite) — Étant donné un jeton dont les droits d'accès ne se lisent pas, quand le décideur contrôle le projet, alors la ligne du jeton est rouge, avec cette raison.
- **Source** : SRC-1 § 3.2 (ligne « branche protégée » : « sans lui, la ligne du jeton est rouge, même sous `forge_protection: by_hand` »), § 4.2 (ligne `nunki push` : « Ce jeton est un prérequis », « Un mode illisible est refusé pour sa propre raison, jamais lu comme permis »), § 7.
- **Justification** : sans jeton, rien ne peut être livré ; un jeton que d'autres lisent donne à d'autres le droit d'écrire sur la forge du projet.
- **Priorité** : Must — un jeton lisible par d'autres expose en silence le droit d'écrire sur la forge.
- **Cas d'utilisation** : UC-25

### BR-37 — La liste blanche du codeur ne nomme aucun domaine de la forge

- **Statut** : Validé
- **Règle** : Si un domaine de la forge du projet figure dans la liste blanche du codeur, alors le système doit rendre rouge, au contrôle, la ligne de cette liste, sauf si le décideur a autorisé ce domaine dans la configuration du projet.
- **Critère de conformité** : pour chaque stack, la ligne de la liste blanche du codeur est rouge dès qu'un domaine de la forge y figure sans autorisation du décideur, qu'il vienne de la stack ou du harnais ; elle est non vérifiée si la stack n'a pas de liste blanche, ou si aucune stack n'est déclarée. Un domaine que le décideur autorise dans la configuration du projet, avec sa raison, est montré « autorisé par le décideur », avec la raison (BR-56).
- **Exemples** :
  - BR-37.E1 (nominal) — Étant donné une liste blanche de la stack « rust » qui nomme ses registres de paquets et l'API du modèle, quand le décideur contrôle le projet, alors la ligne est tenue.
  - BR-37.E2 (échec) — Étant donné une forge « forge.example », et la liste blanche de la stack « rust » qui nomme « forge.example », quand le décideur contrôle le projet, alors la ligne est rouge, et nomme « forge.example ».
  - BR-37.E3 (limite) — Étant donné une stack dont le fragment n'a pas de liste blanche, quand le décideur contrôle le projet, alors la ligne de cette stack est non vérifiée.
  - BR-37.E4 (limite) — Étant donné une configuration du projet où le décideur autorise « api.forge.example », avec sa raison, quand le décideur contrôle le projet, alors la ligne montre ce domaine « autorisé par le décideur », avec la raison, sans rouge.
- **Source** : SRC-1 § 3.2 (ligne « pousser, atteindre le dépôt principal » : « ces cas sont un arbitrage humain écrit, jamais un défaut »), § 4.1 bis (point 6 : « `nunki check` est rouge si un domaine de la forge du projet apparaît dans la liste du profil mission, même via une stack ») ; décideur, 2026-12-17, Q2.15 (« Dans la configuration du projet, avec le domaine et la raison. Le contrôle l'affiche comme « autorisé par toi », avec la raison »).
- **Justification** : un domaine de la forge dans le périmètre du codeur, avec un identifiant venu d'ailleurs, lui donne le droit de pousser n'importe où. Le seul cas admis est l'arbitrage écrit du décideur, avec sa raison, là où le contrôle le lit.
- **Priorité** : Must — relâchée, un agent pourrait atteindre la forge sans que rien ne le montre.
- **Cas d'utilisation** : UC-25

### BR-38 — Le périmètre se prouve de l'intérieur

- **Statut** : Validé
- **Règle** : Quand le système sonde un slot, il doit vérifier, depuis un conteneur du profil du codeur, que joindre un domaine interdit, résoudre un nom hors liste et joindre une adresse privée non déclarée échouent.
- **Critère de conformité** : chaque tentative est une ligne ; une tentative qui réussit rend sa ligne rouge. Depuis le profil du codeur levé avec les services d'une mission, chaque service qu'elle déclare se résout, et chaque service du projet qu'elle ne déclare pas ne se résout pas.
- **Exemples** :
  - BR-38.E1 (nominal) — Étant donné le slot « s1 » dont le pare-feu tient, quand le décideur contrôle le projet en nommant « s1 », alors les trois tentatives échouent, et leurs trois lignes sont tenues.
  - BR-38.E2 (échec) — Étant donné un pare-feu qui répond pour un nom hors liste, quand le décideur sonde « s1 », alors la ligne du nom hors liste est rouge.
  - BR-38.E3 (nominal) — Étant donné une mission qui déclare le service « db », quand le décideur sonde le profil du codeur avec ses services, alors « db » se résout.
  - BR-38.E4 (échec) — Étant donné un service que le projet lève et que la mission ne déclare pas, quand le décideur sonde le profil du codeur avec les services de la mission, et que ce service se résout, alors sa ligne est rouge.
- **Source** : SRC-1 § 4.1 bis (point 3 : « C'est ce détournement que la sonde de `nunki check` mesure » ; point 7 : « joindre un domaine interdit, résoudre un nom hors liste et joindre une adresse privée non déclarée doivent échouer »). *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.87 a) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après BR-336 : le codeur a les services ; plus de profil système.
- **Justification** : une garde se prouve là où l'agent se trouve ; lire sa configuration depuis l'hôte ne prouve pas qu'elle tient.
- **Priorité** : Must — un pare-feu tombé laisserait un agent sortir, sans que rien ne le montre.
- **Cas d'utilisation** : UC-25

### BR-39 — Une sonde ne prouve que si elle réussirait sans la garde

- **Statut** : Validé
- **Règle** : Le système ne doit tenir l'échec d'une sonde pour une preuve que si la même tentative réussirait sans le pare-feu.
- **Critère de conformité** : chaque sonde vise une cible que le conteneur joindrait sans garde : une connexion nue, vers un voisin levé exprès sur le réseau du slot ; jamais une cible qui échouerait de toute façon.
- **Exemples** :
  - BR-39.E1 (nominal) — Étant donné un voisin levé exprès sur le réseau du slot, quand la sonde d'adresse privée le vise, alors elle le joindrait sans garde, et son échec sous la garde prouve que la garde tient.
  - BR-39.E2 (échec) — Étant donné une sonde qui viserait une adresse inexistante, ou échouerait sur un certificat, quand elle échoue, alors son échec ne prouve rien, et n'est jamais dit tenu.
- **Source** : SRC-1 § 4.1 bis (point 7 : « Une sonde ne vaut que si elle réussirait sans le pare-feu ») ; SRC-3 § 4 (« A probe is worth nothing if it would fail without the guard »).
- **Justification** : une sonde qui échoue de toute façon dit tenue une garde qu'elle n'a pas mise à l'épreuve.
- **Priorité** : Must — une preuve fausse dit tenue une garde tombée, en silence.
- **Cas d'utilisation** : UC-25

### BR-40 — La sonde se lève à côté du slot, jamais sur ses données

- **Statut** : Validé
- **Règle** : Quand le système sonde un slot, il doit lever la sonde à côté du slot, sous un nom à elle, sans monter les caches du slot ni les données des services du projet.
- **Critère de conformité** : après un contrôle, les caches du slot et les données des services du projet sont ceux d'avant ; le contrôle ne prend pas le verrou du slot. Seules les données d'un service que le décideur a déclaré partagé sont communes au slot et à la sonde (BR-54).
- **Exemples** :
  - BR-40.E1 (nominal) — Étant donné une vérification en cours dans « s1 », quand le décideur sonde « s1 », alors le contrôle passe sans attendre, et la vérification continue.
  - BR-40.E2 (limite) — Étant donné une base de données du projet levée pour « s1 », quand le décideur sonde le profil du codeur avec les services d'une mission de « s1 », alors la base de la sonde est levée à côté de celle du slot, jamais sur ses données.
  - BR-40.E3 (échec) — Étant donné un service du projet qui fixe lui-même le nom de ses données, et que le décideur n'a pas déclaré partagé, quand le décideur contrôle le projet, alors la ligne de ce service est rouge (BR-54).
- **Source** : SRC-1 § 4.1 bis (point 7 : la base de données du projet « est levée à côté de celle du slot, jamais sur ses volumes (seul un volume à `name:` explicite […] y échapperait) »), § 4.2, « Les versions sont celles du dépôt » (« `nunki check --slot` ne prend pas le verrou du slot ») ; décideur, 2026-12-17, Q2.14.
- **Justification** : un contrôle doit pouvoir passer pendant une vérification de plusieurs heures, sans toucher à ce qu'elle tient.
- **Priorité** : Must — une sonde levée sur les données du slot les changerait sous la mission, sans que rien ne le montre.
- **Cas d'utilisation** : UC-25

### BR-52 — Deux contrôles qui sondent le même slot ne se gênent pas

- **Statut** : Validé
- **Règle** : Si deux contrôles sondent le même slot en même temps, alors le système doit laisser chacun aller jusqu'au bout sans toucher la sonde de l'autre.
- **Critère de conformité** : chaque contrôle lève sa propre sonde, rend ses propres lignes, et ne retire ni ne change rien de la sonde de l'autre. La façon de faire se décide en phase 6.
- **Exemples** :
  - BR-52.E1 (nominal) — Étant donné un seul contrôle qui sonde « s1 », quand il finit, alors il rend les lignes de sa sonde.
  - BR-52.E2 (limite) — Étant donné deux contrôles qui sondent « s1 » en même temps, quand ils finissent, alors chacun rend les lignes de sa propre sonde, et aucun n'a retiré la sonde de l'autre.
  - BR-52.E3 (limite) — Étant donné deux contrôles qui sondent « s1 », dont l'un est interrompu par le décideur, quand l'autre finit, alors ses lignes sont celles de sa propre sonde.
- **Source** : décideur, 2026-12-17, Q2.13 (« deux contrôles ne se gênent pas, et un slot détruit ne laisse aucune sonde. La façon de faire se décide en phase 6 ») ; SRC-1 § 4.1 bis (point 7 : la sonde levée « sous un slot `<slot>-check` »).
- **Justification** : le contrôle ne prend pas le verrou du slot (BR-40). Sans cette règle, un contrôle pourrait retirer la sonde d'un autre, qui dirait alors non vérifié, ou tenu, ce qu'il n'a pas pu sonder.
- **Priorité** : Must — relâchée, la ligne d'une sonde pourrait dire ce qu'une autre sonde a vu, sans que rien ne le montre.
- **Cas d'utilisation** : UC-25

### BR-54 — Un service qui fixe le nom de ses données est rouge, sauf déclaré partagé

- **Statut** : Validé
- **Règle** : Si un service du projet fixe lui-même le nom de ses données, alors le système doit rendre sa ligne rouge, au contrôle, sauf si le décideur l'a déclaré partagé dans la configuration du projet.
- **Critère de conformité** : chaque service du projet qui fixe lui-même le nom de ses données a une ligne. Elle est rouge sans déclaration de partage. Avec elle, la ligne le montre déclaré partagé par le décideur, sans rouge (BR-56).
- **Exemples** :
  - BR-54.E1 (nominal) — Étant donné des services dont les données sont nommées d'après le slot, quand le décideur contrôle le projet, alors aucune ligne de service n'est rouge.
  - BR-54.E2 (échec) — Étant donné un service « db » qui fixe lui-même le nom de ses données, non déclaré partagé, quand le décideur contrôle le projet, alors la ligne de « db » est rouge, et nomme ces données.
  - BR-54.E3 (limite) — Étant donné le même service, que le décideur a déclaré partagé dans la configuration du projet, quand le décideur contrôle le projet, alors la ligne de « db » le montre déclaré partagé par le décideur, sans rouge.
- **Source** : décideur, 2026-12-17, Q2.14 (« Le contrôle met ce service en rouge, et le lancement le refuse, sauf si tu l'as déclaré partagé dans la configuration du projet ») ; SRC-1 § 4.1 bis (point 7 : « seul un volume à `name:` explicite dans le fichier de services du projet y échapperait ») ; décideur, 2026-12-17, Q2.7 a.
- **Justification** : ces données échappent au slot : elles sont partagées avec les autres missions et avec le contrôle, et survivent à la destruction du slot, contre « une mission n'hérite de rien » (Q2.14).
- **Priorité** : Must — relâchée, une mission hériterait en silence des données qu'une autre a laissées.
- **Cas d'utilisation** : UC-25

Le démarrage d'une mission refuse aussi un tel service, sauf déclaration de partage (décideur, 2026-12-17, Q2.14) : BR-117.

### BR-56 — Un choix que le décideur a écrit dans la configuration du projet est montré comme le sien

- **Statut** : Validé
- **Règle** : Si une ligne du contrôle constate un choix que le décideur a écrit dans la configuration du projet, alors le système doit la montrer comme le choix du décideur, sans rouge ni avertissement.
- **Critère de conformité** : la ligne nomme le choix, et la raison quand la configuration en porte une. Elle n'est ni rouge ni ambre, et ne rend pas le contrôle incomplet.
- **Exemples** :
  - BR-56.E1 (nominal) — Étant donné une configuration qui note le refus de la ligne des fins de ligne, quand le décideur contrôle le projet, alors la ligne des fins de ligne le montre comme son choix, sans avertir.
  - BR-56.E2 (nominal) — Étant donné une configuration qui autorise « api.forge.example », avec sa raison, quand le décideur contrôle le projet, alors la ligne montre ce domaine « autorisé par le décideur », avec la raison.
  - BR-56.E3 (nominal) — Étant donné une configuration qui déclare partagé le service « db », quand le décideur contrôle le projet, alors la ligne de « db » le montre déclaré partagé par le décideur.
  - BR-56.E4 (échec) — Étant donné le même service, sans déclaration de partage, quand le décideur contrôle le projet, alors sa ligne est rouge (BR-54).
- **Source** : décideur, 2026-12-17, Q2.14, Q2.15 (« Le contrôle l'affiche comme « autorisé par toi », avec la raison »), Q2.17 (« Le contrôle l'affiche ensuite comme ton choix, sans avertir »).
- **Justification** : un choix que le décideur a fait en connaissance de cause n'a pas à l'avertir à chaque contrôle, ou il apprendrait à ignorer les avertissements ; le montrer le garde visible.
- **Priorité** : Should — relâchée, le contrôle avertirait à chaque fois d'un choix voulu : coûteux, mais visible.
- **Cas d'utilisation** : UC-25

### BR-58 — Une ligne des fins de ligne absente, sans choix noté, est ambre

- **Statut** : Validé
- **Règle** : Si la ligne des fins de ligne manque et que la configuration du projet ne note aucun choix du décideur, alors le système doit rendre ambre, au contrôle, la ligne des fins de ligne.
- **Critère de conformité** : la ligne dit « ligne absente, aucun choix noté », et nomme le geste qui accepte ou refuse la ligne. Elle n'est ni rouge ni tenue. Dès qu'un choix est noté, elle suit BR-56 ; dès que la ligne est ajoutée, elle est tenue.
- **Exemples** :
  - BR-58.E1 (nominal) — Étant donné un projet préparé avant cette règle, dont le fichier des fins de ligne ne les fixe pas, quand le décideur contrôle le projet, alors la ligne est ambre, et nomme le geste qui accepte ou refuse la ligne.
  - BR-58.E2 (nominal) — Étant donné une préparation qui a tourné sans personne pour répondre, quand le décideur contrôle le projet, alors la même ligne est ambre.
  - BR-58.E3 (limite) — Étant donné une configuration qui note le refus du décideur, quand le décideur contrôle le projet, alors la ligne montre son choix, sans avertir (BR-56).
  - BR-58.E4 (limite) — Étant donné un fichier des fins de ligne qui les fixe, quand le décideur contrôle le projet, alors la ligne est tenue.
- **Source** : décideur, 2026-12-17, Q2.18 a (« Un avertissement ambre, « ligne absente, tu n'as pas encore choisi », avec la commande pour accepter ou refuser ») ; décideur, 2026-12-17, Q2.17 ; SRC-1 § 4.2 bis (ligne « fins de ligne »).
- **Justification** : le décideur n'a pas encore choisi ; un rouge serait une erreur qu'il n'a pas commise, et rien au contrôle lui cacherait la question.
- **Priorité** : Should — relâchée, la question resterait sans réponse jusqu'à ce que des fins de ligne mêlées gênent une mission : coûteux, mais visible.
- **Cas d'utilisation** : UC-25, UC-1

### BR-41 — Une mémoire du moteur trop basse est signalée

- **Statut** : Validé
- **Règle** : Si la mémoire que le moteur de conteneurs voit est sous [seuil à fixer] (OD-31), alors le système doit rendre ambre, au contrôle, la ligne de la mémoire.
- **Critère de conformité** : la ligne de la mémoire nomme la mémoire que le moteur voit ; elle est ambre sous [seuil à fixer] ; elle est non vérifiée si le moteur ne répond pas. Une mémoire égale au seuil est à trancher → carte rouge (OD-31).
- **Exemples** :
  - BR-41.E1 (nominal) — Étant donné un moteur qui voit plus que [seuil à fixer], quand le décideur contrôle le projet, alors la ligne de la mémoire est tenue, et nomme la mémoire vue.
  - BR-41.E2 (limite) — Étant donné un moteur qui voit moins que [seuil à fixer], quand le décideur contrôle le projet, alors la ligne de la mémoire est ambre.
  - BR-41.E3 (échec) — Étant donné un moteur qui ne répond pas, quand le décideur contrôle le projet, alors la ligne de la mémoire est non vérifiée.
- **Source** : SRC-1 § 4.2 bis (ligne « mémoire » : « `nunki check` affiche la mémoire vue par le moteur et avertit sous un seuil »).
- **Justification** : un moteur qui ne donne que la moitié de la mémoire de la machine fait échouer une construction ou une campagne pour une raison étrangère à la mission.
- **Priorité** : Should — relâchée, une mission échouerait faute de mémoire : coûteux, mais visible.
- **Cas d'utilisation** : UC-25

### BR-271 — Une campagne hors mission mesure la base, dans un lieu à elle

- **Statut** : Validé
- **Règle** : Quand le décideur lance une campagne hors mission, le système doit la jouer sur le commit de base que l'hôte a, dans un lieu neuf qui n'est à aucune mission.
- **Critère de conformité** : le commit mesuré est nommé avant le lancement et gardé avec le résultat. S'il est en retard sur la forge, le système le dit quand il le sait, et ne met rien à jour de lui-même. Le lieu est un clone de ce commit, avec l'environnement et le périmètre du projet. Il ne prend le slot d'aucune mission, n'en retarde aucune, et il est détruit quand le résultat est lu ou la campagne arrêtée. La campagne ne lance aucun agent, ne change ni le dépôt ni la base, et avance sans la session HQ. Le démarrage d'une mission reste possible pendant qu'elle tourne.
- **Exemples** :
  - BR-271.E1 (nominal) — Étant donné la base au commit « b7 » sur l'hôte, et « m1 » en cours, quand le décideur lance une campagne, alors elle mesure « b7 » dans un lieu neuf, « m1 » avance, et le lieu est détruit à la fin.
  - BR-271.E2 (échec) — Étant donné un lieu qui ne peut pas être préparé faute de place, quand le décideur lance une campagne, alors rien n'est mesuré, la dette ne change pas, et le système dit ce qui manque.
- **Source** : SRC-1 § 4.4, porte 7 (« Des campagnes hors mission »). *Proposition IA* : le lieu neuf. SRC-1 prenait « un slot qu'aucune mission ne tient », et Q2.7 a n'en laisse plus.
- **Justification** : une campagne dure des heures. Dans le slot d'une mission, elle l'arrêterait et mesurerait sa branche au lieu de la base.
- **Priorité** : Should — relâchée, la dette ne se mesure qu'en l'absence de mission : coûteux, mais visible.
- **Cas d'utilisation** : UC-26

### BR-272 — Seule une campagne finie, qui a mesuré, change la dette

- **Statut** : Validé
- **Règle** : Si une campagne hors mission ne finit pas, ou ne mesure rien, alors le système ne doit rien changer à la dette du projet.
- **Critère de conformité** : une campagne sur tout le code remplace la dette. Une campagne sur les fichiers changés remplace les survivants de ces fichiers, et eux seuls ; un fichier supprimé perd les siens. Une campagne sur les survivants nommés ne touche qu'à eux. Les deux dernières demandent une première campagne finie sur tout le code. Un mutant que la campagne n'a pas retrouvé n'est pas compté comme tué. Une campagne interrompue, arrêtée, au-delà de son délai ou en échec le dit, et la dette garde la date de la dernière mesure. La dette s'écrit en une fois. Lire la dette ou l'état d'une campagne n'en lance jamais une.
- **Exemples** :
  - BR-272.E1 (nominal) — Étant donné une dette de 40 survivants, dont 3 dans « a », et « a » changé depuis, quand une campagne sur les fichiers changés finit en trouvant 1 survivant dans « a », alors la dette en compte 38.
  - BR-272.E2 (échec) — Étant donné une dette de 40 survivants, quand une campagne sur tout le code est interrompue, alors la dette en compte toujours 40, et le système dit que la campagne n'a pas fini.
- **Source** : SRC-1 § 4.4, porte 7 (les trois portées ; une campagne incomplète ou vide laisse la dette).
- **Justification** : une dette vidée par une campagne qui n'a rien mesuré se lirait comme une base sans défaut.
- **Priorité** : Must — relâchée, la dette disparaît sans qu'aucun survivant soit tué : l'erreur est silencieuse.
- **Cas d'utilisation** : UC-26, UC-27

### BR-273 — Une seule campagne hors mission à la fois par projet

- **Statut** : Validé
- **Règle** : Si une campagne hors mission du projet est en cours, alors le système doit refuser d'en lancer une autre, et nommer celle qui tourne.
- **Critère de conformité** : de deux lancements simultanés, un seul démarre. Le refus dit depuis quand l'autre tourne, ce qu'elle mesure, et comment l'arrêter. Une campagne dont le processus a disparu ne bloque pas la suivante. Les campagnes des missions ne comptent pas.
- **Exemples** :
  - BR-273.E1 (nominal) — Étant donné une campagne en cours sur tout le code, quand le décideur en lance une sur les fichiers changés, alors elle est refusée, et celle en cours est nommée.
  - BR-273.E2 (limite) — Étant donné une campagne dont le processus a disparu, quand le décideur en lance une, alors elle démarre, et le système dit que la précédente n'a pas fini.
- **Source** : SRC-1 § 4.4, porte 7 (une campagne à la fois).
- **Justification** : deux campagnes se disputent la machine et écrivent la même dette.
- **Priorité** : Should — relâchée, les deux s'allongent, et la dernière écrite l'emporte : coûteux, mais visible.
- **Cas d'utilisation** : UC-26

### BR-274 — Un avis sur la dette vaut pour le projet, ou ne vaut pas

- **Statut** : Validé
- **Règle** : Quand un humain juge équivalent un survivant de la dette, le système doit l'inscrire au registre des équivalences avant de le retirer de la dette.
- **Critère de conformité** : l'avis porte sa raison et son auteur, un humain nommé (BR-173, BR-139). Le mutant doit être identifié sans doute (BR-144). Si le registre ne peut pas prendre l'avis, rien ne change : hors d'une mission, il n'y a pas de mission pour laquelle il vaudrait, et le survivant reste dû. Accepter tel quel est refusé : cette issue vaut pour une mission, dans la limite de son cadre (BR-182). Retirer l'avis plus tard suit BR-145, et le survivant revient dans la dette à la prochaine campagne qui le mesure.
- **Exemples** :
  - BR-274.E1 (nominal) — Étant donné « s-4 » dans la dette, quand Alice le juge équivalent avec sa raison, alors le registre le garde, et « s-4 » quitte la dette.
  - BR-274.E2 (échec) — Étant donné un registre qui ne peut pas être écrit, quand Alice juge « s-4 » équivalent, alors l'avis est refusé, et « s-4 » reste dans la dette.
- **Source** : SRC-1 § 4.4, porte 7 (le registre d'abord, puis la dette ; un avis que le registre ne prend pas ne vaut rien). *Proposition IA* : le refus d'accepter tel quel. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : BR-173, qui remplace BR-137.
- **Justification** : un survivant sorti de la dette sans entrée au registre reviendrait à la campagne suivante, et son avis serait perdu.
- **Priorité** : Must — relâchée, un survivant quitte la dette sans que rien dise pourquoi : l'erreur est silencieuse.
- **Cas d'utilisation** : UC-27

### BR-275 — Une proposition dont l'entrée a changé ne se ratifie plus

- **Statut** : Validé
- **Règle** : Si l'entrée du registre dont vient une proposition a été retirée ou remplacée depuis, alors le système doit refuser de la ratifier.
- **Critère de conformité** : la proposition est relue contre le registre au moment du geste. Deux survivants qui portent la même mutation ne se ratifient pas : le mutant n'est pas identifié sans doute (BR-144). Quand plusieurs propositions sont ratifiées d'un coup, chacune est relue. Celles qui sont refusées sont nommées, avec leur raison, et les autres sont ratifiées. Interrompu, le geste garde ce qui est fait (IR-20).
- **Exemples** :
  - BR-275.E1 (nominal) — Étant donné trois propositions, dont une vient d'une entrée retirée hier, quand Alice les ratifie toutes, alors deux sont ratifiées, et la troisième est refusée et nommée.
- **Source** : SRC-1 § 4.4, porte 7 (`mutants debt --ratify`). *Proposition IA* : le geste interrompu.
- **Justification** : une équivalence retirée l'a été parce qu'elle était fausse. La ratifier de nouveau la ferait revenir.
- **Priorité** : Should — relâchée, une équivalence retirée revient au registre : coûteux, mais elle y porte son auteur et se retire.
- **Cas d'utilisation** : UC-27

### BR-276 — Une mission de durcissement fige les survivants qu'elle doit tuer

- **Statut** : Validé
- **Règle** : Quand le décideur cadre une mission de durcissement, le système doit figer dans son cadre les survivants de la dette qu'elle doit tuer.
- **Critère de conformité** : la mission est au niveau standard et ne porte que du code. Les survivants sont pris les plus anciens d'abord, autant que la mesure de sa porte en tient dans son délai de campagne. Sont écartés ceux dont le fichier a changé depuis la mesure, et ceux que le registre propose comme équivalents. S'il n'en reste aucun, la mission n'est pas cadrée. Son lot ne cite aucun critère d'acceptation : l'exécution des critères est absente, par déclaration validée (BR-111). Sa porte de mutation remesure, par leur nom, chacun des survivants figés. Un survivant que la mesure ne retrouve pas n'est pas tenu pour tué. Le reste du flux ne change pas.
- **Exemples** :
  - BR-276.E1 (nominal) — Étant donné une dette de 40 survivants et un délai qui en mesure 12, quand le décideur cadre une mission de durcissement, alors les 12 plus anciens dont le fichier n'a pas changé sont dans son cadre.
  - BR-276.E2 (échec) — Étant donné une mission de durcissement de 12 survivants, dont un vit encore à la fin, quand sa porte de mutation se joue, alors elle est rouge et nomme ce survivant.
- **Source** : SRC-1 § 4.4, porte 7 (« Ce qui solde le reste de la dette »). *Proposition IA* : l'absence d'exécution des critères.
- **Justification** : sans liste figée, la mission choisirait elle-même les survivants faciles, et rien ne dirait ce qu'elle devait tuer.
- **Priorité** : Should — relâchée, la mission finit sans qu'on sache ce qu'elle a soldé : coûteux, mais la campagne suivante le montre.
- **Cas d'utilisation** : UC-27

### BR-277 — Un survivant ne quitte la dette que tué sur la base, ou tranché

- **Statut** : Validé
- **Règle** : Le système ne doit retirer un survivant de la dette que si une campagne l'a mesuré tué sur la base, ou qu'un humain l'a jugé équivalent.
- **Critère de conformité** : une mission de durcissement vérifiée, ou même fusionnée, ne retire rien : elle a mesuré sa branche, pas la base. La campagne sur les survivants nommés le fait ensuite, sur un commit de base qui contient la fusion. Une stack qui ne sait pas mesurer par nom le dit, et ses survivants attendent une campagne sur tout le code. En attendant, la dette dit quels survivants une mission fusionnée a visés. Un survivant dont le code a disparu quitte la dette à la campagne qui mesure son fichier.
- **Exemples** :
  - BR-277.E1 (nominal) — Étant donné « s-4 » visé par une mission de durcissement fusionnée, quand une campagne le mesure tué sur la base, alors « s-4 » quitte la dette.
  - BR-277.E2 (limite) — Étant donné la même mission, vérifiée et pas encore fusionnée, quand le décideur lit la dette, alors « s-4 » y est toujours, et la dette dit quelle mission le vise.
- **Source** : SRC-1 § 4.4, porte 7. *Proposition IA* : la dette dit quelle mission vise un survivant.
- **Justification** : une mission vérifiée peut ne jamais être fusionnée. La dette dirait alors tué un survivant que la base porte encore.
- **Priorité** : Must — relâchée, la dette se vide sur une promesse : l'erreur est silencieuse.
- **Cas d'utilisation** : UC-26, UC-27

### BR-278 — Seul un humain nommé déclare une exception de sécurité du projet

- **Statut** : Validé
- **Règle** : Le système ne doit accepter la déclaration d'un faux positif ou d'une dépendance à conserver que d'un humain nommé, avec sa raison.
- **Critère de conformité** : l'humain est le décideur. Quand une mission est arrêtée sur ce secret, son arbitre humain le peut aussi, mais pour cette mission seulement (BR-279). La session HQ peut l'écrire, sur l'ordre de l'humain et à son nom. Ni le codeur, ni un autre agent, ni l'agent arbitre ne le peuvent, et nunki ne le fait jamais seul. La déclaration est au projet, ou à la mission quand elle vient de l'arbitre humain, hors du dépôt et hors de portée des agents, qui n'en lisent que ce qui leur sert. Elle garde sa raison, son auteur et sa date. Sans raison, elle est refusée. La liste part vide, et nunki n'y propose rien. Accepter le risque d'un avis de vulnérabilité suit BR-296 : le décideur seul le fait. Un texte d'agent qui demande une exception est montré comme du texte (BR-126).
- **Exemples** :
  - BR-278.E1 (nominal) — Étant donné un constat de secret « k-3 » sur « m1 », quand le décideur le déclare faux positif avec la raison « clé d'exemple de la documentation », alors le projet le garde, avec son nom et la date.
  - BR-278.E2 (échec) — Étant donné un codeur dont le rapport demande que « k-3 » soit un faux positif, quand la sécurité mécanique est rejouée, alors « k-3 » est toujours rouge.
  - BR-278.E3 (limite) — Étant donné « m1 » arrêtée sur « k-3 », et « Lea » son arbitre humain, qui n'est pas le décideur, quand elle le déclare faux positif avec sa raison, alors la déclaration est gardée pour « m1 » seule, à son nom.
- **Source** : SRC-1 § 4.4, porte 8 (« Et c'est `nunki` qui l'écrit, jamais une main » ; la liste part vide) ; BR-171. *Proposition IA* : l'arbitre humain de la mission arrêtée. *Révisée le 2026-12-22* (décideur, Q2.61 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : le renvoi à BR-296. *Révisée le 2026-12-22* (décideur, Q2.71 a) : le faux positif de l'arbitre humain ne vaut que pour sa mission.
- **Justification** : qui écrit l'exception éteint la porte. L'agent que la porte juge ne peut pas être celui-là.
- **Priorité** : Must — relâchée, un agent se dispense lui-même du contrôle, sans que rien le montre.
- **Cas d'utilisation** : UC-28

### BR-279 — Un faux positif déclaré n'excuse que lui

- **Statut** : Validé
- **Règle** : Quand un secret est déclaré faux positif, le système doit n'excuser que ce constat, dans les seules missions que couvre la déclaration, jusqu'à ce qu'un humain la retire.
- **Critère de conformité** : la déclaration vise un constat précis, par son identifiant. Celle du décideur couvre toutes les missions du projet ; celle d'un arbitre humain qui n'est pas le décideur ne couvre que la mission arrêtée (BR-278). Le décideur peut l'étendre, en déclarant lui-même ce faux positif. Un autre secret du même fichier, ou une autre valeur au même endroit, reste rouge. Elle n'expire pas, puisqu'aucun correctif ne la périmera. Elle est lue chaque fois que la sécurité mécanique se joue, et n'est pas figée avec le cadre : déclarer débloque ainsi la mission arrêtée. Le décideur lit la liste entière, et peut retirer une entrée : le constat est de nouveau rouge à la prochaine lecture, et ce qui est fusionné ne change pas. Le résumé de la vérification dit combien de constats ont été excusés, et lesquels. La valeur d'un secret n'est ni montrée, ni gardée, ni notifiée, et la pull request ne dit pas où il est (BR-168, BR-212).
- **Exemples** :
  - BR-279.E1 (nominal) — Étant donné « k-3 » déclaré faux positif par le décideur pendant « m1 », quand « m2 » joue sa sécurité mécanique, alors « k-3 » ne la rend pas rouge, et son résumé dit qu'il est excusé.
  - BR-279.E2 (limite) — Étant donné « k-3 » déclaré, et une autre valeur écrite à la même ligne, quand la sécurité mécanique se joue, alors cette valeur est un constat nouveau, et rouge.
  - BR-279.E3 (échec) — Étant donné « k-3 » déclaré faux positif pour « m1 » par « Lea », son arbitre humain, quand « m2 » joue sa sécurité mécanique et y trouve « k-3 », alors elle est rouge.
- **Source** : SRC-1 § 4.4, porte 8 (un faux positif se dit une fois, et l'exception est permanente). *Proposition IA* : la portée au constat, et ce que la pull request tait. *Révisée le 2026-12-22* (décideur, Q2.71 a) : la portée suit qui déclare.
- **Justification** : une exception plus large que le constat jugé laisserait passer le prochain secret, le vrai.
- **Priorité** : Must — relâchée, un vrai secret passe sous l'exception d'un faux : l'erreur est irrattrapable une fois publiée.
- **Cas d'utilisation** : UC-28

### BR-280 — Un constat qu'aucune action d'agent ne ferme arrête la mission, sans volet

- **Statut** : Validé
- **Règle** : Si la sécurité mécanique trouve sur la branche un constat nouveau qu'aucune action d'agent ne ferme, alors le système doit arrêter la mission sur un problème majeur, sans la renvoyer au codeur.
- **Critère de conformité** : deux constats sont de cette sorte : un secret que personne n'a déclaré faux positif, et un avis de vulnérabilité sans correctif sur une dépendance à conserver (BR-281), dont le décideur n'a pas accepté le risque (BR-296). Nouveau veut dire : absent de la base dont part la branche. La porte est rouge, rien n'est poussé, et ni volet, ni tentative, ni lot de correction n'est consommé. Un secret retiré dans un commit suivant reste dans l'histoire de la branche, que nunki ne réécrit pas ; une dépendance à conserver ne se remplace pas, et accepter le risque revient au décideur (BR-296). L'agent arbitre n'est pas interrogé. Pour un secret, deux suites sont possibles. C'est un faux positif : l'humain le déclare, puis reprend la mission, et la porte est rejouée sur le même commit. C'est un vrai secret : il se révoque hors de nunki, et la mission s'abandonne. Pour un avis, le décideur accepte le risque, ou retire la dépendance de la liste ; la mission est alors reprise, et la porte rejouée sur le même commit. Un secret déjà sur la base n'est pas rouge : le résumé de la vérification le signale, et la mission continue. Si des lots sont déjà partis quand un secret nouveau est trouvé, la remise dit s'il est publié avec eux. Si d'autres constats sont rouges avec lui, la mission est rendue aussi, et ils retournent au codeur après la reprise.
- **Exemples** :
  - BR-280.E1 (nominal) — Étant donné un secret nouveau « k-3 » au commit « c4 » de « m1 », quand la sécurité mécanique se joue, alors « m1 » est rendue sur un problème majeur, rien n'est poussé, et aucun volet n'est dépensé.
  - BR-280.E2 (limite) — Étant donné un secret que la base porte déjà, quand la sécurité mécanique de « m1 » se joue, alors elle ne rougit pas pour lui, et le résumé le signale.
  - BR-280.E3 (échec) — Étant donné « m1 » rendue pour « k-3 », et « k-3 » non déclaré, quand Alice la reprend, alors la reprise est refusée et nomme « k-3 » (BR-257).
- **Source** : SRC-1 § 4.4, porte 8 (« aucune action d'agent ne le ferme » ; nouveau sur la branche, ou déjà sur la base). *Proposition IA* : le premier cas de BR-180, sans volet ni agent arbitre, et l'avis sans correctif sur une dépendance à conserver. *Révisée le 2026-12-22* (décideur, Q2.61 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : le décideur accepte le risque d'un avis.
- **Justification** : un renvoi au codeur dépenserait tous les volets sur un constat qu'il ne peut pas fermer.
- **Priorité** : Must — relâchée, un secret est publié avec la branche : l'erreur est irrattrapable.
- **Cas d'utilisation** : UC-14, UC-28

### BR-281 — Une dépendance à conserver ne disparaît pas sans que la porte le dise

- **Statut** : Validé
- **Règle** : Si la branche d'une mission retire ou remplace une dépendance déclarée à conserver, alors le système doit rendre rouge la sécurité mécanique, et nommer la dépendance et sa raison.
- **Critère de conformité** : chaque agent lit la liste et ses raisons avant de travailler, et ne peut pas l'écrire. La détection vaut pour les dépendances que le projet déclare lui-même, stack par stack. Changer sa version n'est pas la retirer. Le rouge est une faute de l'agent, qui retourne au codeur (BR-108). Une stack qui ne sait pas le dire rend la dépendance « non vérifiée ». C'est une limite déclarée de cette stack, pas une porte qui n'a pas pu se jouer (BR-93) : le reste de la sécurité mécanique est joué, la mission continue, et le résumé de la vérification et la pull request le disent. Une dépendance déclarée que le dépôt n'a pas se dit au contrôle, sans rien bloquer.
- **Exemples** :
  - BR-281.E1 (nominal) — Étant donné une dépendance « d1 » à conserver, quand « m1 » la remplace par « d2 », alors la sécurité mécanique est rouge, nomme « d1 » et sa raison, et « m1 » retourne au codeur.
  - BR-281.E2 (limite) — Étant donné une stack qui ne sait pas dire ses dépendances, quand « m1 » joue sa sécurité mécanique, alors « d1 » est dite non vérifiée, et la pull request le porte.
- **Source** : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22). SRC-1 § 4.4, porte 8, a la liste et sa lecture par l'agent, mais laisse la garde à l'humain qui relit la pull request, et écarte la détection. Depuis Q2.36 a, nunki fusionne sans cette relecture. *Révisée le 2026-12-22* (décideur, Q2.59 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la porte détecte la dépendance retirée, et une stack qui ne sait pas le dire répond « non vérifiée ».
- **Justification** : sans relecture, la liste ne serait plus qu'un conseil donné à l'agent. Une garde ne vaut que ce que vaut sa preuve.
- **Priorité** : Should — relâchée, une dépendance voulue disparaît avec la fusion : coûteux, mais visible dans la pull request.
- **Cas d'utilisation** : UC-14, UC-28

### BR-282 — Une déclaration qui ne se lit pas n'excuse rien

- **Statut** : Validé
- **Règle** : Si la liste des faux positifs, celle des dépendances à conserver ou celle des risques acceptés ne se lit pas, alors le système doit tenir la sécurité mécanique pour non jouée.
- **Critère de conformité** : une liste absente est une liste vide : rien n'a été déclaré. Une liste illisible, même en partie, n'est jamais lue comme vide ni comme complète. C'est une porte qui n'a pas pu se jouer (BR-93) : la cause est nommée, et ni tentative, ni volet, ni lot de correction n'est consommé. Une déclaration s'écrit en une fois : interrompue, elle est faite ou ne l'est pas. De deux déclarations simultanées, aucune n'efface l'autre.
- **Exemples** :
  - BR-282.E1 (nominal) — Étant donné une liste absente, quand la sécurité mécanique se joue, alors elle se joue sans aucune exception.
  - BR-282.E2 (échec) — Étant donné une liste des faux positifs qui ne se lit pas, quand la sécurité mécanique de « m1 » doit se jouer, alors elle est dite non jouée, et la remise nomme la liste.
- **Source** : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), par analogie avec BR-93 et BR-123. *Révisée le 2026-12-22* (décideur, Q2.61 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la liste des risques acceptés.
- **Justification** : lue comme vide, une liste de dépendances abîmée laisserait partir ce que le décideur voulait garder.
- **Priorité** : Must — relâchée, une garde s'éteint sans que rien le dise.
- **Cas d'utilisation** : UC-28

### BR-296 — Seul le décideur accepte le risque d'un avis sans correctif

- **Statut** : Validé
- **Règle** : Le système ne doit tenir pour accepté le risque d'un avis de vulnérabilité sans correctif, sur une dépendance à conserver, que si le décideur l'a accepté avec sa raison.
- **Critère de conformité** : l'acceptation est gardée dans le home du projet, comme les déclarations de BR-278 : hors du dépôt et hors de portée des agents, avec sa raison, son auteur et sa date. Rien n'est écrit dans le dépôt. La session HQ peut l'écrire, sur l'ordre du décideur et à son nom. Sans raison, elle est refusée. L'arbitre humain, quand c'est un autre, ne le peut pas : la remise dit le décideur attendu (BR-121). Elle vise un seul avis, sur une seule dépendance. Elle est lue chaque fois que la sécurité mécanique se joue, et n'est pas figée avec le cadre : elle vaut pour toutes les missions du projet, même déjà démarrées. Une mission rendue pour cet avis peut donc être reprise. Dès que la base d'avis donne un correctif, l'acceptation ne couvre plus l'avis : il est jugé comme tout autre constat, et, s'il est nouveau sur la branche, il est rouge et retourne au codeur (BR-108, BR-280). Le décideur lit la liste entière, et peut retirer une entrée. Le résumé de la vérification dit chaque avis accepté, avec son auteur.
- **Exemples** :
  - BR-296.E1 (nominal) — Étant donné « m1 » rendue pour l'avis « v-1 » sur « d1 », et « m2 » déjà démarrée, quand le décideur accepte ce risque avec sa raison, puis que « m1 » est reprise, alors « v-1 » n'est plus rouge, ni sur « m1 » ni sur « m2 ».
  - BR-296.E2 (échec) — Étant donné « Lea », arbitre humain de « m1 » sans être le décideur, quand elle accepte le risque de « v-1 », alors c'est refusé, dit que le décideur est attendu, et « v-1 » reste rouge.
  - BR-296.E3 (limite) — Étant donné le risque de « v-1 » accepté, « v-1 » absent de la base de « m2 », puis un correctif paru, quand la sécurité mécanique de « m2 » se joue, alors « v-1 » est rouge, et « m2 » retourne au codeur.
- **Source** : décideur, 2026-12-22, Q2.61 a (« chez nunki, dans le home du projet, comme les faux positifs de secrets ; elle vaut aussi pour les missions déjà parties »). Écart avec SRC-1 § 4.4, porte 8, qui écrivait cette exception dans le dépôt (la liste `ignore` de `deny.toml`), pour que la CI la lise et qu'elle soit relue en pull request. De SRC-1 est gardé : l'agent ne la donne pas, elle porte sa raison, et elle tombe seule quand un correctif paraît. *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la portée à un avis et à une dépendance.
- **Justification** : écrite dans le dépôt, l'acceptation n'atteint pas une branche déjà partie, et la mission est à refaire. Une acceptation qui survivrait au correctif laisserait une faille que l'on sait fermer.
- **Priorité** : Must — relâchée, une faille connue entrerait dans la branche cible sans que le décideur l'ait acceptée.
- **Cas d'utilisation** : UC-14, UC-20, UC-28

### BR-312 — Accepter un risque dit que la CI du projet restera rouge

- **Statut** : Validé
- **Règle** : Quand le décideur accepte le risque d'un avis de vulnérabilité, le système doit le prévenir que la CI du projet restera rouge pour cet avis tant qu'elle ne l'admet pas elle-même.
- **Critère de conformité** : l'avertissement vient avec la réponse au geste, et n'empêche pas l'acceptation. Il nomme l'avis et la dépendance. Il dit que la forge ne lit pas ce que nunki garde, que rien n'est fusionné par nunki tant qu'un check exigé est rouge, et que c'est au projet d'aligner sa CI (BR-311). nunki ne la change pas, et ne dit pas l'avoir vérifiée.
- **Exemples** :
  - BR-312.E1 (nominal) — Étant donné l'avis « v-1 » sur « d1 », quand le décideur en accepte le risque avec sa raison, alors l'acceptation est gardée, et la réponse dit que la CI du projet restera rouge pour « v-1 » tant qu'elle ne l'admet pas.
  - BR-312.E2 (limite) — Étant donné la session HQ qui écrit l'acceptation sur l'ordre du décideur, quand elle est gardée, alors la même réponse porte l'avertissement.
- **Source** : décideur, 2026-12-22, Q2.64 a (« nunki prévient dès l'acceptation que la CI du projet restera rouge »). *Proposition IA* de l'analyste métier, lot N (2026-12-22) : ce que dit l'avertissement.
- **Justification** : le décideur croit la mission débloquée, alors que la fusion attend un geste sur la CI. Le savoir à ce moment lui évite un second arrêt.
- **Priorité** : Should — relâchée, la mission s'arrête plus tard sur le check rouge : coûteux, mais visible.
- **Cas d'utilisation** : UC-28

### Exigences d'interaction

### IR-23 — Trouver, dans un long contrôle, ce qui demande un geste

- **Statut** : Validé
- **Exigence** : Quand un contrôle rend beaucoup de lignes, le décideur doit pouvoir trouver d'abord ce qui demande un geste, sans perdre de vue ce qui n'a pas été vérifié.
- **Critère de conformité** : le décideur atteint les lignes rouges, puis les lignes à regarder et non vérifiées, sans parcourir les lignes tenues. Il sait ce que chaque rouge empêche : démarrer, pousser, fusionner, ou rien dans l'immédiat. Quand plusieurs lignes tiennent à une même cause, il le voit. Une ligne non vérifiée dit ce qui la rendrait vérifiable. Les lignes tenues restent lisibles en entier. Après une correction, il peut savoir si la ligne tient, et ce qu'il n'a pas de nouveau vérifié.
- **Exemples** :
  - IR-23.E1 (nominal) — Étant donné un contrôle de soixante lignes, dont deux rouges, quand le décideur le lit, alors il trouve les deux, le geste qui lève chacune, et ce que chacune empêche.
  - IR-23.E2 (limite) — Étant donné un jeton du projet que d'autres peuvent lire, quand le décideur lit le contrôle, alors il voit que les branches non vérifiées viennent de cette ligne rouge, et que corriger le jeton permettra de les vérifier, sans promettre qu'elles seront tenues.
  - IR-23.E3 (échec) — Étant donné un contrôle sans ligne rouge, où la sonde n'a pas eu lieu faute de slot nommé, quand le décideur le lit, alors il sait que le périmètre n'est pas prouvé, et comment le sonder.
- **Source** : UC-25 (étapes 6 et 7 ; 1b, 3a, 6a). S'appuie sur BR-32, BR-34, BR-35, BR-51 et BR-56. *Proposition IA* : ce que chaque rouge empêche, et les lignes qui tiennent à une même cause.
- **Justification** : les règles disent l'état de chaque ligne. Dans un long rendu, le rouge se perd entre les lignes tenues, et un contrôle sans rouge se lit vite comme un contrôle complet.
- **Priorité** : Must — relâchée, une garde non prouvée passe pour tenue : l'erreur est silencieuse.
- **Cas d'utilisation** : UC-25

### IR-26 — Juger un secret signalé sans l'exposer de nouveau

- **Statut** : Validé
- **Exigence** : Quand une mission s'arrête sur un secret, l'humain doit pouvoir juger si c'en est un vrai, sans que la réponse en montre la valeur.
- **Critère de conformité** : il lit le fichier et la ligne, le commit et son auteur, le genre de secret, et s'il est déjà publié. Il sait où regarder la valeur sur sa machine. Il lit les deux suites, déclarer ou abandonner, et ce que chacune implique : une déclaration du décideur vaut pour tout le projet, sans date de fin ; celle d'un autre arbitre humain, pour cette mission seulement ; un vrai secret se révoque ailleurs, et nunki ne le fait pas. Avant de déclarer, il voit exactement ce qu'il excuse.
- **Exemples** :
  - IR-26.E1 (nominal) — Étant donné « m1 » rendue pour un secret, quand Alice lit la remise, alors elle sait où il est et de quel genre il est, sans en lire la valeur, et connaît les deux suites.
  - IR-26.E2 (échec) — Étant donné une branche déjà publiée avec ce secret, quand Alice lit la remise, alors elle sait que l'abandon ne suffit pas, et que le secret est à révoquer.
- **Source** : UC-28 (étape 2 ; 2a). S'appuie sur BR-168, BR-212, BR-279 et BR-280. *Proposition IA*.
- **Justification** : montrer la valeur la copie dans un journal de plus. La taire sans dire où regarder pousse à déclarer sans juger.
- **Priorité** : Must — relâchée, un vrai secret est déclaré faux par lassitude, ou copié dans un journal : l'erreur est irrattrapable.
- **Cas d'utilisation** : UC-28

### Critères d'acceptation

### AC-37 — Un contrôle dont chaque garde tient

- **Statut** : Validé
- **Vérifie** : UC-25, BR-32, BR-38

```gherkin
@AC-37
Scenario: Checking a slot whose guards hold reports no red line
  Given an orchestrable project whose every restriction holds
    And the slot "s1" whose environment is built
  When the human checks the project, naming the slot "s1"
  Then reaching a forbidden domain from inside the coder's profile fails, and its line is held
    And resolving a name off the list from inside fails, and its line is held
    And reaching an undeclared private address from inside fails, and its line is held
    And no line is red
```

### AC-38 — Sans le jeton du projet, la ligne du jeton est rouge et les branches non vérifiées

- **Statut** : Validé
- **Vérifie** : UC-25, BR-36, BR-34

```gherkin
@AC-38
Scenario: Without the project's token, the token line is red and the branches are not verified
  Given a project whose configuration protects the branch "main" on the forge
    And the project's token is absent
  When the human checks the project
  Then the token line is red, naming where the token belongs
    And the line of "main" is not verified, saying that the forge was not asked
    And the summary counts that line apart from the held ones
```

### AC-39 — Une protection tenue à la main n'est ni tenue ni rouge

- **Statut** : Validé
- **Vérifie** : UC-25, BR-33

```gherkin
@AC-39
Scenario: Branches whose protection the human holds by hand are neither held nor red
  Given a project whose configuration says the human holds branch protection by hand
    And the project's token is present and readable by its owner only
  When the human checks the project
  Then the forge is not asked
    And each protected branch is said to be held by hand
    And no branch line is held or red
```

### AC-40 — Un fichier de fragment intact et ancien est rouge

- **Statut** : Validé
- **Vérifie** : UC-25, BR-33

```gherkin
@AC-40
Scenario: An untouched older fragment file is red and names the refresh
  Given a fragment file of the stack "rust" that an older nunki shipped, untouched
  When the human checks the project
  Then its line is red, naming the refresh of the fragments
```

### AC-41 — Une branche que la forge dit non protégée est rouge

- **Statut** : Validé
- **Vérifie** : UC-25, BR-32

```gherkin
@AC-41
Scenario: A branch the forge reports unprotected is red
  Given a project whose configuration protects the branch "main" on the forge
    And the project's token is present and readable by its owner only
    And the forge reports "main" unprotected
  When the human checks the project
  Then the line of "main" is red
    And it says how to protect it, or to declare that the human holds it by hand
```

### AC-42 — Une forge qui ne sait pas dire ce qui manque laisse la branche non vérifiée

- **Statut** : Validé
- **Vérifie** : UC-25, BR-34

```gherkin
@AC-42
Scenario: A forge that does not tell a missing branch from a hidden repository leaves the branch not verified
  Given a project whose configuration protects the branch "main" on the forge
    And the project's token is present and readable by its owner only
    And the forge finds nothing, without saying whether the branch or the repository is missing
  When the human checks the project
  Then the line of "main" is not verified
    And it is neither held nor red
```

### AC-43 — Un domaine de la forge dans la liste blanche du codeur est rouge

- **Statut** : Validé
- **Vérifie** : UC-25, BR-37

```gherkin
@AC-43
Scenario: A forge domain in the coder's allowlist is red
  Given a project whose forge is "forge.example"
    And the allowlist of the stack "rust" names "forge.example"
  When the human checks the project
  Then the line of the coder's allowlist for "rust" is red, naming "forge.example"
```

### AC-44 — Un nom hors liste qui se résout de l'intérieur est rouge

- **Statut** : Validé
- **Vérifie** : UC-25, BR-38

```gherkin
@AC-44
Scenario: A name off the list that resolves from inside is red
  Given the slot "s1" whose firewall answers for a name off the list
  When the human checks the project, naming the slot "s1"
  Then the line of the name off the list is red
```

### AC-45 — Un contrôle sonde un slot à côté d'une vérification sans y toucher

- **Statut** : Validé
- **Vérifie** : UC-25, BR-17, BR-40

```gherkin
@AC-45
Scenario: A check probes a slot beside a running verification and leaves it untouched
  Given a verification of the mission "m1" in progress in the slot "s1"
  When the human checks the project, naming the slot "s1"
  Then the check runs without waiting for the lock of "s1"
    And the probe is raised beside "s1", under its own name
    And the caches of "s1" and the data of the project's services are unchanged
    And the verification of "m1" goes on
```

### AC-558 — Une sonde qui échouerait sans la garde ne prouve rien

- **Statut** : Validé
- **Vérifie** : UC-25, BR-39

```gherkin
@AC-558
Scenario: A probe proves the guard only against a target it could reach without it
  Given a neighbour raised on the network of the slot "s1", which an unguarded container reaches
    And a second probe whose target answers no container at all
  When the human checks the project and both probes fail under the guard
  Then the failure towards the neighbour is counted as a proof that the guard holds
    And the failure towards the second target is not counted as a proof
```

### AC-46 — Un slot dont l'environnement n'est pas construit laisse la sonde non vérifiée

- **Statut** : Validé
- **Vérifie** : UC-25, BR-34, BR-51

```gherkin
@AC-46
Scenario: A slot whose environment is not built leaves the probes not verified
  Given the slot "s1" whose environment has never been built
  When the human checks the project, naming the slot "s1"
  Then the probe lines are not verified, naming the build of the environment
    And no probe line is held
    And the check is incomplete
```

### AC-47 — Un moteur muet laisse les versions non vérifiées

- **Statut** : Validé
- **Vérifie** : UC-25, BR-19, BR-30, BR-34, BR-51

```gherkin
@AC-47
Scenario: An engine that does not answer leaves the versions not verified
  Given the container engine does not answer
  When the human checks the project
  Then the line of the versions of each stack is not verified, saying that the engine did not answer
    And no line says that the versions hold
    And the check is incomplete
```

### AC-555 — Un écart de versions est ambre au contrôle

- **Statut** : Validé
- **Vérifie** : UC-25, UC-3, BR-30, BR-35

```gherkin
@AC-555
Scenario: A version gap that nunki will close by itself is amber, not red
  Given an environment that carries Node "20"
    And a repository that pins Node "22"
  When the human checks the project
  Then the line of the versions is amber, naming "20" and "22"
    And it says that nunki rebuilds the environment at the next launch
    And the check does not fail on that line
```

### AC-556 — Une version requise sans version exacte est rouge au contrôle

- **Statut** : Validé
- **Vérifie** : UC-25, BR-30

```gherkin
@AC-556
Scenario: A required version that no source gives exactly is red in the check
  Given a stack whose required version is given exactly by no source
  When the human checks the project
  Then the line of the versions is red, naming each source tried and where to pin the version
```

### AC-48 — Une clé exécutable posée dans un slot est ambre

- **Statut** : Validé
- **Vérifie** : UC-25, BR-35

```gherkin
@AC-48
Scenario: A key the host would run, set in a slot, is amber
  Given the slot "s1" whose history configuration carries a key the host would run
  When the human checks the project
  Then the line "the host runs nothing in a slot" is amber
    And it names the key and says that nothing was run
    And the summary counts it neither red nor held
```
### AC-58 — Un contrôle dont les seules lignes non vérifiées le sont par nature est un succès

- **Statut** : Validé
- **Vérifie** : UC-25, BR-51, BR-34

```gherkin
@AC-58
Scenario: A check whose only unverified lines are unverified by nature is a success that lists them
  Given a project whose configuration says the human holds branch protection by hand
    And every other line of the check holds
  When the human checks the project, naming the slot "s1"
  Then no line is red
    And the check is a success
    And it lists the branch lines as not verified by nature
```

### AC-59 — Un contrôle sans slot nommé est incomplet

- **Statut** : Validé
- **Vérifie** : UC-25, BR-51

```gherkin
@AC-59
Scenario: A check that names no slot is incomplete
  Given a project whose every line that needs no slot holds
  When the human checks the project without naming a slot
  Then no line is red
    And the probe lines are not verified this time, naming how to probe a slot
    And the check is incomplete
```

### AC-63 — Deux contrôles qui sondent le même slot ne se gênent pas

- **Statut** : Validé
- **Vérifie** : UC-25, BR-52

```gherkin
@AC-63
Scenario: Two checks that probe the same slot at the same time do not disturb each other
  Given the slot "s1" whose environment is built
  When the human runs two checks of the project at the same time, both naming the slot "s1"
  Then each check raises its own probe and reports its own probe lines
    And neither check removes or changes the probe of the other
```

### AC-65 — Un service qui fixe le nom de ses données est rouge

- **Statut** : Validé
- **Vérifie** : UC-25, BR-54

```gherkin
@AC-65
Scenario: A service that fixes the name of its own data is red
  Given a project service "db" that fixes the name of its own data
    And the project's configuration does not declare "db" shared
  When the human checks the project
  Then the line of "db" is red, naming its data
```

### AC-66 — Un service déclaré partagé par le décideur est montré comme tel

- **Statut** : Validé
- **Vérifie** : UC-25, BR-54, BR-56

```gherkin
@AC-66
Scenario: A service the human declared shared is shown as declared shared
  Given a project service "db" that fixes the name of its own data
    And the project's configuration declares "db" shared
  When the human checks the project
  Then the line of "db" shows it as declared shared by the human
    And that line is not red
```

### AC-67 — Un domaine de la forge autorisé par le décideur est montré avec sa raison

- **Statut** : Validé
- **Vérifie** : UC-25, BR-37, BR-56

```gherkin
@AC-67
Scenario: A forge domain the human authorized is shown as authorized, with its reason
  Given the allowlist of the stack "rust" names "api.forge.example"
    And the project's configuration authorizes "api.forge.example" with a reason
  When the human checks the project
  Then the line shows "api.forge.example" as authorized by the human, with that reason
    And that line is not red
```

### AC-70 — Le refus de la ligne des fins de ligne est montré comme le choix du décideur

- **Statut** : Validé
- **Vérifie** : UC-25, BR-56

```gherkin
@AC-70
Scenario: A declined line-endings line is shown as the human's choice, without a warning
  Given a repository whose line-endings file does not fix line endings
    And the project's configuration records that the human declined the line
  When the human checks the project
  Then the line-endings line shows the human's choice
    And that line is neither red nor amber
```

### AC-71 — Une ligne des fins de ligne absente, sans choix noté, est ambre

- **Statut** : Validé
- **Vérifie** : UC-25, BR-58

```gherkin
@AC-71
Scenario: A missing line-endings line with no recorded choice is amber and names how to choose
  Given a repository whose line-endings file does not fix line endings
    And the project's configuration records no choice about that line
  When the human checks the project
  Then the line-endings line is amber, saying that the line is missing and no choice is recorded
    And it names the gesture that accepts or declines the line
    And that line is not red
```

### AC-409 — Un projet sans canal de notification a une ligne rouge

- **Statut** : Validé
- **Vérifie** : UC-25, BR-214

```gherkin
@AC-409
Scenario: A project without a notification channel gets a red line that names how to declare one
  Given a project whose configuration declares no notification channel
  When the decider checks the project
  Then the line of the notification channel is red, saying that no mission can start
    And it names the gesture that declares a channel
```

### AC-492 — Une campagne hors mission mesure la base sans toucher aux missions

- **Statut** : Validé
- **Vérifie** : UC-26, BR-271, BR-272

```gherkin
@AC-492
Scenario: An off-mission campaign measures the base without touching the missions
  Given the base at the commit "b7" on the host
    And "m1" with a run in progress in its own slot
  When the decider launches a campaign on the whole code and it finishes with 40 survivors
  Then the debt holds 40 survivors measured on "b7"
    And the run of "m1" was not stopped
    And the place of the campaign no longer exists
```

### AC-493 — Une campagne interrompue laisse la dette inchangée

- **Statut** : Validé
- **Vérifie** : UC-26, BR-272

```gherkin
@AC-493
Scenario: An interrupted campaign leaves the debt unchanged
  Given a debt of 40 survivors
  When a campaign on the whole code is interrupted before its end
  Then the debt still holds the same 40 survivors and the date of the last finished campaign
    And the answer says that the campaign did not finish
```

### AC-494 — Une seconde campagne hors mission est refusée

- **Statut** : Validé
- **Vérifie** : UC-26, BR-273

```gherkin
@AC-494
Scenario: A second off-mission campaign is refused
  Given an off-mission campaign of the project in progress
  When the decider launches another one
  Then it is refused, naming the campaign in progress
    And the campaign in progress goes on
```

### AC-495 — Un avis que le registre ne prend pas ne solde rien

- **Statut** : Validé
- **Vérifie** : UC-27, BR-274

```gherkin
@AC-495
Scenario: A ruling that the registry cannot take settles nothing
  Given the survivor "s-4" in the debt
    And a registry of equivalences that cannot be written
  When "Alice" rules "s-4" equivalent with a reason
  Then the ruling is refused, naming the registry
    And "s-4" is still in the debt
```

### AC-496 — Une mission de durcissement échoue sur un survivant figé qui vit encore

- **Statut** : Validé
- **Vérifie** : UC-27, BR-276

```gherkin
@AC-496
Scenario: A hardening mission is red on a frozen survivor that is still alive
  Given a hardening mission "m9" whose framing holds the survivors "s-1" and "s-4"
    And a branch of "m9" that kills "s-1" only
  When the mutation gate of "m9" is played
  Then it is red and names "s-4"
    And the execution of the criteria is reported absent by a validated declaration
```

### AC-497 — Un survivant quitte la dette une fois tué sur la base

- **Statut** : Validé
- **Vérifie** : UC-27, BR-277

```gherkin
@AC-497
Scenario: A survivor leaves the debt once it is killed on the base
  Given the survivor "s-4" in the debt, killed by the hardening mission "m9" on its branch
    And "m9" merged
  When a campaign on the named survivors measures "s-4" killed on a base that holds the merge of "m9"
  Then "s-4" leaves the debt
    And it was still in the debt before that campaign
```

### AC-498 — Un secret nouveau arrête la mission sans dépenser de volet

- **Statut** : Validé
- **Vérifie** : UC-14, UC-28, BR-280

```gherkin
@AC-498
Scenario: A new secret stops the mission without spending a volet
  Given "m1" whose branch holds the new secret finding "k-3", which the base does not hold
    And no declaration for "k-3"
  When the mechanical security of "m1" is played
  Then "m1" is handed over on a major problem that names the place of "k-3" and never its value
    And no volet and no attempt is spent
    And nothing is pushed
```

### AC-499 — Un faux positif déclaré laisse repartir la mission et les suivantes

- **Statut** : Validé
- **Vérifie** : UC-28, BR-278, BR-279

```gherkin
@AC-499
Scenario: A declared false positive lets this mission and the next ones go on
  Given "m1" handed over because of the secret finding "k-3"
    And "k-3" since declared a false positive by the decider, with a reason
  When the decider resumes "m1"
  Then the mechanical security of "m1" is played again on the same commit and is not red for "k-3"
    And the mechanical security of the next mission "m2" is not red for "k-3"
    And both summaries say that "k-3" was excused
```

### AC-572 — Le faux positif d'un arbitre humain ne vaut que pour sa mission

- **Statut** : Validé
- **Vérifie** : UC-28, BR-279, BR-278

```gherkin
@AC-572
Scenario: A false positive declared by a human arbiter who is not the decider covers that mission only
  Given "m1" handed over because of the secret finding "k-3", whose human arbiter "Lea" is not the decider
    And "Lea" declared "k-3" a false positive with a reason
  When the mechanical security of "m2" finds "k-3", new on its branch
  Then the mechanical security of "m2" is red for "k-3"
```

### AC-500 — Un agent ne peut pas excuser son propre constat

- **Statut** : Validé
- **Vérifie** : UC-28, BR-278

```gherkin
@AC-500
Scenario: An agent cannot excuse its own finding
  Given a coder of "m1" whose report asks that "k-3" be a false positive
  When the mechanical security of "m1" is played
  Then it is red for "k-3"
    And the list of false positives of the project is unchanged
```

### AC-501 — Une dépendance à conserver que la branche retire est rouge

- **Statut** : Validé
- **Vérifie** : UC-28, BR-281

```gherkin
@AC-501
Scenario: A kept dependency that the branch removes turns the gate red
  Given the dependency "d1" declared as kept, with a reason
    And a branch of "m1" that replaces "d1" with "d2"
    And a stack that can list its declared dependencies
  When the mechanical security of "m1" is played
  Then it is red, naming "d1" and the reason to keep it
    And the lot goes back to the coder, with that reason
```

### AC-502 — Une liste illisible n'est pas une liste vide

- **Statut** : Validé
- **Vérifie** : UC-28, BR-282

```gherkin
@AC-502
Scenario: A list that cannot be read is not an empty list
  Given a list of false positives that cannot be read
  When the mechanical security of "m1" is due
  Then it is reported as not played, naming the list
    And no volet and no attempt is spent
```

### AC-544 — Un risque accepté vaut pour une mission déjà démarrée

- **Statut** : Validé
- **Vérifie** : UC-28, UC-20, BR-296, BR-257

```gherkin
@AC-544
Scenario: An accepted risk also holds for the missions already started
  Given the dependency "d1" declared as kept
    And "m1" handed over because of the advisory "v-1" on "d1", which has no fix
    And "m2" already started
    And the risk of "v-1" accepted since by the decider, with a reason
  When the decider resumes "m1"
  Then the mechanical security is not red for "v-1", on "m1" nor on "m2"
    And both summaries name "v-1" and who accepted it
    And nothing is written in the repository
```

### AC-563 — Accepter un risque prévient que la CI du projet restera rouge

- **Statut** : Validé
- **Vérifie** : UC-28, BR-312

```gherkin
@AC-563
Scenario: Accepting the risk of an advisory warns that the project's own CI will stay red
  Given "m1" handed over because of the advisory "v-1" on "d1"
  When the decider accepts the risk of "v-1" with a reason
  Then the acceptance is kept
    And the answer says that the CI of the project stays red for "v-1" until it admits that risk itself
```

### AC-545 — L'arbitre humain qui n'est pas le décideur n'accepte pas ce risque

- **Statut** : Validé
- **Vérifie** : UC-28, BR-296, BR-289

```gherkin
@AC-545
Scenario: A human arbiter who is not the decider cannot accept the risk of an advisory
  Given "m1" handed over because of the advisory "v-1", whose human arbiter "Lea" is not the decider
  When "Lea" accepts the risk of "v-1" with a reason
  Then the acceptance is refused, saying that the decider is expected
    And the mechanical security is still red for "v-1"
```

### AC-546 — Un correctif paru met fin au risque accepté

- **Statut** : Validé
- **Vérifie** : UC-28, UC-14, BR-296

```gherkin
@AC-546
Scenario: An accepted risk no longer holds once a fix exists
  Given the risk of the advisory "v-1" on "d1" accepted by the decider
    And "v-1" present on the branch of "m2" and absent from its base
    And a base of advisories that now gives a fix for "v-1"
  When the mechanical security of "m2" is played
  Then it is red for "v-1"
    And the lot of "m2" goes back to the coder, with that reason
```
