## Projet, slots et environnement

### Cas d'utilisation

### UC-1 — Rendre un dépôt existant orchestrable

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Préparer un dépôt existant à recevoir des missions, puis le garder prêt quand nunki change ou que le dépôt est déplacé, sans rien y écrire hors des fichiers d'amorce absents, sauf avec l'accord du décideur.
- **Objectifs métier** : BO-1, BO-10
- **Préconditions** : Un dépôt existe sur la machine du décideur. Aucun home ne le nomme encore, ou un home le nomme : une préparation se rejoue.
- **Garanties en cas de succès** : Un seul home nomme le dépôt. Il porte l'identifiant du projet, sa configuration, son HQ et un fragment par stack déclarée. Le dépôt porte les fichiers d'amorce qui lui manquaient, et les seuls changements que le décideur a acceptés. Le décideur lit, fichier par fichier, ce qui a été créé, gardé, changé ou remplacé, et pourquoi.
- **Garanties minimales** : Aucun fichier qui existait dans le dépôt ne change sans l'accord du décideur, et aucun n'est supprimé (C-11). Rien n'est écrit avant la confirmation du décideur. Un fichier de fragment que le projet a réécrit n'est jamais remplacé. Une préparation interrompue ou refusée ne laisse ni fichier à moitié écrit, ni home de projet.
- **Priorité** : Must (décideur, 2026-12-15, Q2.6) — aucune mission ne part sans lui, et c'est là que nunki s'engage à ne rien écrire dans le dépôt hors des fichiers d'amorce absents : relâché, une écriture dans le dépôt d'un projet serait irrattrapable (SRC-1 § 3.3). Depuis Q2.12 a, une écriture dans un fichier existant demande l'accord du décideur, donné au moment même (C-11).
- **Scénario nominal** :
  1. Le décideur demande de rendre son dépôt orchestrable.
  2. Le système propose ce que la configuration du projet déclarera, à partir de ce que le dépôt dit déjà : les stacks que ses fichiers de dépendances déclarent et leurs répertoires, la forge que nomme son dépôt distant, qui tient la protection des branches, et celles de ses branches usuelles qu'il porte. Il demande aussi ce que le dépôt ne dit pas : par quel canal de notification prévenir le décideur (BR-213), et le nom du décideur du projet (BR-289).
  3. Le décideur confirme ou corrige chaque proposition.
  4. Le système donne un identifiant au projet, et prépare son home, qui nomme le dépôt. Il y écrit la configuration du projet, le nom du décideur, son HQ et un fragment par stack déclarée.
  5. Le système crée dans le dépôt les fichiers d'amorce qui y sont absents.
  6. Le système rend un résumé : ce qu'il a créé, ce qu'il a gardé et pourquoi, ce qu'il a changé avec l'accord du décideur, et ce qui manque encore pour démarrer une mission ou la livrer (IR-6).
- **Extensions** :
  - 1a. Si le décideur demande le rafraîchissement des fragments, alors le système remplace chaque fichier de fragment intact et ancien par la version du jour. Il garde chaque fichier réécrit par le projet, et dépose la version du jour à côté, dans le home. Les fichiers qui décrivent ensemble l'environnement d'une stack bougent ensemble : si le projet en a réécrit un, les autres attendent.
  - 1b. Si un conteneur du projet tourne quand le décideur demande le rafraîchissement, alors le système refuse, et ne change rien.
  - 1c. Si le moteur de conteneurs ne dit pas ce qui tourne quand le décideur demande le rafraîchissement, alors le système refuse, dit pourquoi, et ne change rien.
  - 1d. Si le décideur a déplacé son dépôt, alors il demande de rattacher le home du projet au nouveau chemin. Le système refuse tant que l'ancien chemin abrite encore un dépôt.
  - 1e. Si le décideur demande quels projets nunki connaît, alors le système lit les homes, et affiche pour chacun l'identifiant du projet et le dépôt qu'il nomme. Un home qui ne se lit pas est nommé, avec la raison.
  - 1f. Si le décideur demande, après la préparation, d'accepter ou de refuser la ligne des fins de ligne, alors le système fait ce que 2c dit d'un oui ou d'un non. Un oui porte sur le changement que le système lui a montré : si le fichier a changé depuis, le système refuse, et le montre de nouveau (BR-1). Sur un non, il note le refus dans la configuration du projet, sans rien y changer d'autre (décideur, 2026-12-17, Q2.18).
  - 1g. Si le décideur déclare, après la préparation, un canal de notification, un compte ou un nom de décideur qui manquait, ou change de canal ou de compte, alors le système l'enregistre hors du dépôt, et ne change rien d'autre. Il dit ce qui manque encore (BR-213, BR-233). Un nom de décideur ne se déclare ainsi que s'il est absent, et le journal du projet en garde la trace (BR-290).
  - 1h. Si le décideur change le nom du décideur du projet, alors le système garde l'ancien nom, le nouveau et la date. Lui seul le peut (BR-290).
  - 2a. Si le décideur a donné d'avance une réponse, alors le système ne pose pas la question qu'elle règle. S'il a demandé de prendre toutes les propositions, le système n'en pose aucune. L'accord de changer un fichier qui existe dans le dépôt ne se donne pas ainsi : ce fichier reste tel quel, et le résumé montre le changement et le geste qui l'accepte (1f ; BR-1 ; C-11).
  - 2b. Si personne n'est là pour répondre, et que le décideur n'a pas demandé de prendre les propositions, alors le système ne détecte rien et ne demande rien : seules les réponses données d'avance comptent, sauf pour changer un fichier qui existe dans le dépôt (2a).
  - 2c. Si le fichier des fins de ligne existe sans fixer les fins de ligne, alors le système montre la ligne qui les fixerait, et demande aussi s'il faut l'y ajouter. Sur un oui, il l'ajoute en tête du fichier à l'étape 5, si le fichier n'a pas changé depuis, et dit quels fichiers seront à convertir. Sur un non, rien n'est écrit dans le dépôt : le système note le refus dans la configuration du projet, et le contrôle le montre ensuite comme le choix du décideur, sans avertir (décideur, 2026-12-17, Q2.17). Rien n'est déposé à côté, dans le dépôt.
  - 2d. Si le décideur ne nomme aucun canal de notification, alors la préparation continue. Le résumé dit qu'aucune mission ne démarrera sans canal, et comment en déclarer un (BR-214).
  - 2e. Si un compte, le jeton du projet ou le secret du canal n'est pas encore en place, alors la préparation continue. Le système dit où le décideur le pose lui-même, et ne le demande jamais comme une réponse. Il dit seulement si chacun est là, et si d'autres que son propriétaire peuvent le lire, sans jamais le montrer (BR-234, BR-36, BR-233).
  - 2f. Si aucun nom de décideur n'est confirmé, alors la préparation continue. Le résumé dit qu'aucune mission ne démarrera, que les gestes réservés au décideur seront refusés, et comment déclarer ce nom (BR-289).
  - 3a. Si une réponse ne se lit pas, alors le système la redemande, « trois fois au plus » (SRC-1 § 4.2). S'il ne la lit toujours pas, il s'arrête sans rien écrire, et nomme la question.
  - 3b. Si le décideur interrompt la préparation avant de confirmer, alors rien n'est écrit, ni dans le dépôt, ni dans un home.
  - 3c. Si le décideur nomme une stack que nunki ne connaît pas, alors le système refuse ce nom, et nomme les stacks qu'il connaît. S'il l'a donnée d'avance, la préparation s'arrête sans laisser de home.
  - 4a. Si un home nomme déjà le dépôt, alors le système garde ce home et l'identifiant de son projet. Rien de ce qui existe n'est recréé.
  - 4b. Si deux homes nomment le dépôt, alors le système refuse, et nomme les deux homes.
  - 4c. Si la configuration du projet existe déjà, alors le système ne pose aucune question et ne la réécrit pas. Il signale chaque stack que le dépôt déclare et qu'elle ne déclare pas.
  - 4d. Si un fichier de fragment est intact mais ancien, alors le système le garde, et dit que le rafraîchissement le remplacerait.
  - 4e. Si deux préparations, sur deux dépôts, ont lieu en même temps, alors chacune prépare son propre home, et le système trouve ensuite chaque projet par son dépôt.
  - 5a. Si un fichier d'amorce existe déjà, alors le système le garde tel quel.
  - 5b. Si la préparation est interrompue pendant qu'elle écrit (le décideur l'arrête, la machine se met en veille), alors chaque fichier qu'elle écrivait est absent ou entier. Un home qu'elle n'a pas fini ne reste pas. La rejouer crée ce qui manque, et garde ce qui existe.

Source : SRC-1 § 1, § 3.3 (règles 2 à 4), § 3.4, § 4.1 (le registre des sessions, la configuration du projet), § 4.2 (ligne `nunki init` du tableau des verbes, `nunki adopt` dans la ligne du registre, « Les fragments de stack », « Les fragments suivent nunki »), § 4.2 bis (ligne « fins de ligne ») ; périmètre 1 et 13 ; C-11 (révisée le 2026-12-17) ; décideur, 2026-12-17, Q2.9 (plus de registre des sessions), Q2.10 a (la ligne des fins de ligne), Q2.12 a (C-11 révisée), Q2.17 (le refus noté dans la configuration du projet), Q2.18 (la ligne absente sans choix noté). *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-9 : l'accord de C-11 ne se donne pas d'avance. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : le canal de notification, les comptes et le jeton du projet. *Révisé le 2026-12-22* (décideur, Q2.62 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : le nom du décideur, déclaré à la préparation.

### UC-2 — Donner à chaque mission un slot neuf, détruit à son archivage

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Que chaque mission travaille dans un lieu neuf, que rien d'une autre mission n'atteint, et que ce lieu disparaisse à l'archivage de la mission sans emporter de travail non rapatrié.
- **Objectifs métier** : BO-1
- **Préconditions** : Le dépôt est orchestrable (UC-1).
- **Garanties en cas de succès** : Chaque mission démarrée a son slot, créé neuf pour elle : un clone du dépôt qui ne partage rien de son historique, un miroir que l'hôte seul écrit, et des caches que rien d'une autre mission n'a remplis. Le décideur sait à quelle mission sert chaque slot. À l'archivage de la mission, son slot n'existe plus, ni son miroir, ni ses caches, ni aucune sonde levée pour lui, ni les données qu'un service du projet gardait à son nom ; le dossier de la mission reste au HQ.
- **Garanties minimales** : Un refus ne détruit rien : ni l'arbre du slot, ni son miroir, ni un cache. Aucun commit non rapatrié et aucun travail non commité n'est perdu sans un forçage du décideur, qui nomme ce qu'il perd. Les données qu'un service gardait au nom du slot partent avec lui sans forçage, et sont nommées (décideur, 2026-12-17, Q2.20). Aucune mission ne travaille dans un slot dont la création n'a pas fini (décideur, 2026-12-19, Q2.23). *Proposition IA*, à confirmer : une destruction interrompue se termine quand on la rejoue ; SRC-1 ne le dit pas.
- **Priorité** : Must (décideur, 2026-12-15, Q2.6) — relâché, deux missions partageraient un lieu de travail et mêleraient leur travail sans que rien ne le montre : une erreur silencieuse.
- **Scénario nominal** :
  1. Le décideur démarre une mission.
  2. Le système crée pour elle un slot neuf, à côté du dépôt : un clone qui ne partage aucun fichier de son historique avec lui, un miroir que l'hôte seul écrit, et des caches vides.
  3. Le décideur demande la liste des slots.
  4. Le système nomme, pour chaque slot, la mission pour laquelle il a été créé.
  5. La mission finie est archivée : par nunki seul quand elle est fusionnée, par le décideur dans les autres cas (UC-24).
  6. Le système vérifie qu'aucun autre geste ne tient le slot, et qu'il ne porte aucun travail non rapatrié.
  7. Le système détruit le slot : son clone, son miroir et ses caches. Il garde le dossier de la mission au HQ, et dit ce qu'il a détruit.
- **Extensions** :
  - 2a. Si deux missions démarrent en même temps, alors chacune reçoit son propre slot neuf, et aucune ne travaille dans celui de l'autre.
  - 2b. Si la création du slot échoue ou est interrompue (la machine se met en veille, le disque est plein), alors la mission ne démarre pas dans ce slot inachevé, et le système dit pourquoi. Le démarrage rejoué reprend où il s'est arrêté, et la mission finit avec un seul slot, entier (décideur, 2026-12-19, Q2.23 ; BR-86).
  - 6a. Si un autre geste qui change l'état du slot est en cours, alors le système refuse de le détruire, et nomme ce geste.
  - 6b. Si le slot porte des commits que le dépôt n'a pas, alors le système refuse de le détruire, nomme la branche et le nombre de commits, et ne détruit rien. L'archivage est refusé avec elle : la mission reste finie, et son dossier ne bouge pas (BR-269).
  - 6c. Si le décideur force la destruction d'un slot qui porte des commits non rapatriés, alors le système le détruit, nomme la branche et le nombre de commits perdus, et en garde une ligne au journal du projet.
  - 6d. Si l'arbre du slot porte du travail non commité, alors le système refuse de le détruire, et nomme les fichiers. Si le décideur force la destruction, le système nomme les fichiers perdus, et en garde une ligne au journal du projet, comme pour les commits (décideur, 2026-12-17, Q2.16). L'archivage est refusé de même (BR-269).
  - 6e. Si le moteur de conteneurs ne répond pas, alors le système refuse de détruire le slot, dit pourquoi, et ne détruit rien.
  - 6f. Si le décideur force, et que la perte a grandi ou changé depuis qu'elle lui a été montrée, ou ne lui a jamais été montrée, alors le système refuse, ne détruit rien, et montre la perte présente. Des données d'un service qui ont changé ne font pas refuser (BR-228).
  - 7a. Si un cache ne peut pas être retiré, alors le système le nomme avec la raison donnée par le moteur de conteneurs, et la destruction finit en échec. La rejouer la termine.
  - 7b. Si la destruction est interrompue (le décideur l'arrête, la machine se met en veille), alors la rejouer la termine, et le dossier de la mission reste au HQ (*Proposition IA*, garanties minimales).
  - 7c. Si un service du projet a gardé des données au nom du slot, alors le système les détruit avec le slot, sans forçage, et les nomme dans ce qu'il dit avoir détruit. Un slot créé plus tard sous le même nom n'en trouve aucune (décideur, 2026-12-17, Q2.19, Q2.20). Les données dont le service fixe lui-même le nom relèvent de Q2.14 (UC-25).
  - 7d. Si un contrôle a levé une sonde à côté du slot, ou en lève une pendant la destruction, alors aucune sonde ne reste après elle (décideur, 2026-12-17, Q2.13).

Source : SRC-1 § 1, § 3.2 (ligne « pousser, atteindre le dépôt principal »), § 3.3 (règle 2), § 4.1 (« Le dossier de mission vit au HQ »), § 4.2 (ligne `nunki slot` du tableau des verbes, « Ce que les listes disent », « L'état de `nunki` est persisté, et verrouillé », « Slots et branches », « Un slot est un clone et un miroir »), § 4.2 bis (ligne « clone local ») ; périmètre 3 ; décideur, 2026-12-17, Q2.7 a (« Un slot neuf par mission, créé au démarrage et détruit à l'archivage ») ; décideur, 2026-12-16, Q2.8 b (le forçage nommé et journalisé) ; décideur, 2026-12-17, Q2.13 (aucune sonde ne reste), Q2.16 (le travail non commité), Q2.19 et Q2.20 (les données d'un service au nom du slot, détruites sans forçage). *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-4 : le forçage qui ne couvre que la perte montrée. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après UC-24 : ce que devient l'archivage.

### UC-3 — Construire l'environnement d'un slot aux versions du projet

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1). Pendant une mission, nunki fait seul la reconstruction qu'un lancement demande (décideur, 2026-12-22, Q2.48 a).
- **Objectif** : Donner aux agents d'un slot la chaîne d'outils aux versions que le projet épingle, et ne lancer aucune mission sans version exacte.
- **Objectifs métier** : BO-10
- **Préconditions** : Le dépôt est orchestrable (UC-1). Le fragment de chaque stack déclarée dit où le dépôt épingle les versions de sa chaîne d'outils, et lesquelles sont requises.
- **Garanties en cas de succès** : L'environnement du projet porte, pour chaque version, la première version exacte que le dépôt épingle, ou la valeur par défaut du fragment pour une version facultative non épinglée. Il porte la trace des versions qu'il contient et l'empreinte de sa description. Le projet en garde un par jeu de versions que ses missions démarrées épinglent (BR-230). Un agent ne démarre que sur un environnement qui porte ce que la branche de sa mission épingle ; quand il ne le porte pas, nunki le reconstruit seul avant le lancement, sans attendre le décideur (BR-223).
- **Garanties minimales** : Aucun agent ne démarre sur un environnement qui ne porte pas ce que la branche de sa mission épingle. Une reconstruction refusée ne construit rien. Une reconstruction que nunki lance seul suit les mêmes règles que celle du décideur. Aucune version n'est devinée : ni d'un intervalle, ni d'un alias, ni d'un fichier hors de l'arbre. *Proposition IA*, à confirmer (H-11) : « Une construction d'environnement interrompue, rejouée, se termine, ou laisse l'environnement d'avant : jamais un environnement à moitié construit » ; SRC-1 ne le dit pas.
- **Priorité** : Must (décideur, 2026-12-15, Q2.6) — relâché, le code serait construit et jugé avec une autre version que celle du projet, sans que le vert le dise.
- **Scénario nominal** :
  1. Le décideur demande la construction de l'environnement du projet.
  2. Le système lit, pour chaque version que nomment les fragments, les sources que le fragment désigne dans le dépôt, dans l'ordre, et retient la première version exacte.
  3. Le système construit l'environnement à ces versions : la chaîne d'outils de la stack principale, complétée par celle des autres stacks, avec le pare-feu et la sonde.
  4. Le système inscrit sur l'environnement les versions qu'il porte et l'empreinte de sa description. Il dit, version par version, ce qu'il a épinglé et d'où, et ce qu'il a laissé à la valeur par défaut, avec la raison pour chaque source.
  5. Le décideur lance une mission.
  6. Le système compare l'environnement à ce que la branche de la mission épingle dans le slot, et lance l'agent quand ils concordent.
- **Extensions** :
  - 1a. Si le décideur nomme un slot, alors le système lit les versions dans l'arbre de ce slot, sur la branche de sa mission, au lieu du dépôt.
  - 1b. Si le décideur nomme un slot et qu'un autre geste tient le verrou de ce slot, alors le système refuse, et nomme ce geste.
  - 1c. Si le décideur nomme un slot et qu'un conteneur qui écrit l'arbre de ce slot est levé, alors le système refuse, nomme le conteneur, le slot et la mission dont l'état place un run dans le slot, dit comment arrêter ce conteneur, et ne construit rien.
  - 1d. Si le moteur de conteneurs ne répond pas, ou décrit un conteneur sans dire où et comment il monte l'arbre, alors le système refuse, dit pourquoi, et ne construit rien.
  - 2a. Si une source mène hors de l'arbre, n'est pas un fichier ordinaire, ou dépasse 64 Mio, alors elle ne donne rien, et la source suivante est essayée.
  - 2b. Si une source donne un intervalle ou un alias, ou, pour une version requise, un canal qui bouge, alors elle ne donne rien, et la source suivante est essayée.
  - 2c. Si aucune source ne donne de version exacte pour une version facultative, alors la valeur par défaut du fragment reste, et le système le dit.
  - 2d. Si aucune source ne donne de version exacte pour une version requise, alors le système construit quand même. Il dit chaque version requise non épinglée comme une erreur, dit que les lancements refusent tant qu'elle ne l'est pas, et finit en succès.
  - 2e. Si le fragment nomme une version que la description de l'environnement ne déclare pas, alors le système refuse, et nomme la procédure.
  - 2f. Si deux stacks lisent la même version, alors le système refuse.
  - 2g. Si le fragment d'une stack ne dit pas quelles versions sont requises, parce qu'il est antérieur à cette règle, alors le système ne devine rien : le contrôle est rouge, et tout lancement refuse avec la procédure.
  - 3a. Si la construction est interrompue (le décideur l'arrête, la machine se met en veille, le moteur de conteneurs s'arrête), alors l'environnement d'avant reste celui des lancements, qui le comparent comme avant à la branche de leur mission (*Proposition IA*, H-11).
  - 6a. Si une version requise n'a pas de version exacte, alors le système refuse le lancement, nomme chaque source essayée et pourquoi elle n'a rien donné, puis où épingler la version. Il ne reconstruit rien pour cela. Au démarrage, la mission reste non démarrée ; en cours de mission, c'est un problème majeur (BR-23, BR-180).
  - 6b. Si l'environnement ne porte pas ce que la branche de la mission épingle, alors le système ne lance pas l'agent sur cet environnement. Il le reconstruit seul depuis l'arbre du slot, le compare de nouveau, puis lance l'agent (BR-24, BR-223).
  - 6c. Si la description de l'environnement a changé depuis sa construction, ou si l'environnement n'existe pas, alors le système le reconstruit de même avant le lancement (BR-29, BR-223).
  - 6d. Si un autre slot du projet, dont la branche épingle autrement, lance un agent ensuite, et qu'aucun environnement n'est gardé pour cette version, alors le système reconstruit l'environnement pour ce slot avant de lancer, et le dit. S'il en garde un, à jour, rien n'est reconstruit (BR-230 ; UC-4).
  - 6e. Si deux lancements du projet demandent une reconstruction en même temps, alors une seule a lieu à la fois. L'autre attend son tour, sans humain, puis compare de nouveau (BR-299).
  - 6f. Si la reconstruction que nunki a lancée est interrompue, alors l'environnement d'avant reste, aucun agent n'est lancé, et la vérification suivante la refait, sans consommer de tentative, de volet ni de lot de correction (BR-302 ; *Proposition IA*, H-11).
  - 6g. Si la reconstruction que nunki a lancée est refusée, ou échoue sans que nunki sache la faire aboutir, alors aucun agent n'est lancé. Au démarrage, la mission reste non démarrée ; en cours de mission, c'est un problème majeur (BR-301, BR-180).

Source : SRC-1 § 3.2 (la règle d'agnosticité), § 4.1 (ligne « le conteneur »), § 4.2 (« Les fragments de stack », « Les versions sont celles du dépôt, pas celles du fragment », « Plusieurs stacks dans un projet », « Les fragments suivent nunki », dernier point : « Une image dit de quel Dockerfile elle vient ») ; périmètre 13 et 18 ; OD-15 (le conteneur qui reste levé après son run). SRC-1 § 4.2 refuse le lancement et attend la reconstruction de l'humain ; décideur, 2026-12-22, Q2.48 a : nunki reconstruit seul. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-230 : l'environnement gardé par jeu de versions.

### UC-4 — Changer la version épinglée d'une branche sans bloquer les autres slots

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Faire changer à une branche la version qu'elle épingle sans arrêter les missions des autres slots du même projet.
- **Objectifs métier** : BO-10
- **Préconditions** : Le dépôt est orchestrable (UC-1). Deux missions du projet au moins sont démarrées, chacune dans son slot (UC-2).
- **Garanties en cas de succès** : La branche porte sa nouvelle version épinglée, et sa mission avance sur un environnement qui la porte. Les missions des autres slots avancent sur les versions de leurs propres branches. Deux branches qui épinglent autrement gardent chacune leur environnement : passer de l'une à l'autre ne reconstruit rien.
- **Garanties minimales** : Aucun agent ne démarre sur un environnement qui ne porte pas ce que sa branche épingle (BR-24). Un agent déjà lancé garde l'environnement sur lequel il a démarré (BR-299). Une version qui ne peut pas être construite n'arrête que les missions dont la branche l'épingle.
- **Priorité** : Should (décideur, 2026-12-15, Q2.6) — relâché, l'environnement est reconstruit chaque fois que deux branches qui épinglent autrement se suivent : coûteux, mais visible. *Révisée le 2026-12-22* (décideur, Q2.48 a) : nunki reconstruit seul, et les autres slots ne restent plus bloqués.
- **Scénario nominal** :
  1. Le décideur cadre une mission dont un lot change la version épinglée par le projet, et la démarre (UC-10).
  2. Le codeur commite la nouvelle version sur la branche de la mission.
  3. Le système construit l'environnement de cette version avant le run suivant de la mission, et y lance l'agent (BR-223).
  4. Une autre mission du projet, dont la branche garde l'ancienne version, en vient à son run suivant. Le système la lance sur l'environnement de l'ancienne version, sans rien reconstruire (BR-230).
- **Extensions** :
  - 3a. Si l'environnement de la nouvelle version ne peut pas être construit, alors seule la mission qui l'épingle s'arrête, sur un problème majeur (BR-301, BR-180). Les autres continuent.
  - 3b. Si la construction est interrompue, alors les environnements déjà construits restent, et la vérification suivante la refait (BR-302 ; H-11).
  - 3c. Si une autre mission demande une construction au même moment, alors une seule a lieu à la fois, et l'autre attend son tour, sans humain (BR-299).
  - 4a. Si l'environnement de l'ancienne version n'est plus là, ou si sa description a changé, alors le système le reconstruit seul avant de lancer (BR-29, BR-223).
  - 4b. Si la première mission est fusionnée, alors les missions déjà démarrées gardent la version de leur branche, jusqu'à ce que la base y soit intégrée (BR-330, BR-206).

Source : périmètre 18 (axe 5 ; décideur, 2026-11-29, Q1.24 c) ; BO-10 ; décideur, 2026-12-22, Q2.48 a (nunki reconstruit seul). UC-3 (extension 6d) dit ce qui se passe sans ce cas. *Proposition IA* de l'analyste métier, lot H1 (2026-12-22) : garder un environnement par jeu de versions, au lieu d'un seul pour le projet.

### UC-5 — Répartir les missions entre ses abonnements

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Dire quel abonnement chaque mission dépense, et passer une mission à un autre abonnement entre deux runs sans attendre que la fenêtre du premier se rouvre.
- **Objectifs métier** : BO-1
- **Préconditions** : Le dépôt est orchestrable (UC-1). Le décideur a déclaré ses comptes (UC-1, extensions 1g et 2e), chacun avec le harnais qu'il authentifie et son jeton, hors de tout dépôt.
- **Garanties en cas de succès** : Chaque run part sur le compte que les règles du décideur désignent, et l'état de la mission dit lequel. Une mission passe à un autre compte entre deux runs, et repart sans attendre que la fenêtre du premier se rouvre. Ce que chaque run a consommé est rangé sous le compte qui l'a lancé.
- **Garanties minimales** : Un agent ne se connecte que par un abonnement du décideur, jamais par une clé d'API (C-1). Rien n'est lancé sur un compte absent, illisible, ou qui authentifie un autre harnais. Un run en cours ne change pas de compte. Le jeton d'un compte n'est ni montré, ni écrit dans un fichier que le système produit. Aucun compte n'est choisi hors des règles du décideur.
- **Priorité** : Should (décideur, 2026-12-15, Q2.6) — relâché, une mission attend la remise à zéro de la fenêtre de son abonnement : coûteux, mais visible.
- **Scénario nominal** :
  1. Le décideur demande quels comptes sont déclarés. Le système nomme chacun, son harnais, s'il est prêt, et la dernière mesure de ses fenêtres. Il ne montre aucun jeton.
  2. Le décideur nomme un compte dans la configuration du projet, ou dans le cadre d'une mission.
  3. Au lancement de chaque run, le système choisit le compte de la mission, et vérifie qu'il est prêt et qu'il authentifie le harnais (BR-231, BR-233).
  4. Une fenêtre de ce compte passe son seuil. Le système ne lance plus rien sur lui, et la mission attend (BR-98).
  5. Le décideur nomme un autre compte dans la configuration du projet.
  6. Le système lance le run suivant sur ce compte, sans attendre la remise à zéro du premier (BR-232).
- **Extensions** :
  - 2a. Si aucune règle ne nomme un compte et qu'un seul est déclaré, alors c'est lui, et le système ne demande rien (BR-231).
  - 2b. Si plusieurs comptes sont déclarés, et qu'aucune règle n'en désigne un, alors le démarrage est refusé, et nomme les comptes possibles ; en cours de mission, c'est un problème majeur (BR-231, BR-180).
  - 3a. Si le compte est absent, ou si son jeton manque ou ne se lit pas, ou s'il authentifie un autre harnais, alors rien n'est lancé. Au démarrage, la mission reste non démarrée ; en cours de mission, c'est un problème majeur (BR-233).
  - 4a. Si deux missions dépensent le même compte, alors elles partagent ses fenêtres et ses seuils : la mesure est jugée par compte (BR-98).
  - 4b. Si le décideur ne fait rien, alors la mission attend seule la remise à zéro, puis repart (BR-98). Personne n'est attendu. Que nunki change seul de compte plutôt que d'attendre reste ouvert (OD-49).
  - 5a. Si le cadre figé de la mission nomme son compte, alors la configuration du projet ne le change pas : seul un recadrage le change (BR-231 ; UC-11).
  - 5b. Si un run est en cours, alors il finit sur le compte qui l'a lancé (BR-232).
  - 6a. Si la mission attend un harnais en panne, et non une fenêtre, alors changer de compte ne lève pas cette attente (BR-232, BR-97).
  - 6b. Si une fenêtre du nouveau compte a aussi passé son seuil, alors la mission attend la remise à zéro de celle-là (BR-98).

Source : SRC-1 § 4.3 (« L'abonnement, et rien d'autre », « Plusieurs comptes, et la mission choisit »), § 7 ; périmètre 9 ; C-1, C-2, C-17. *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : les seuils de consommation valent pour le compte, pas pour la mission (SRC-2 « Nouveau dans ce brouillon » 8, § 4.5), ce que BR-98 écrit ; aucune OD liée. *Proposition IA* : la mesure des fenêtres dans la liste des comptes, et le refus quand aucune règle ne désigne un compte. Que nunki change seul de compte, d'après un ordre déclaré d'avance, n'a pas de source, et n'est pas écrit ici : c'est OD-49. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : où se déclare un compte.

### Règles métier

Les règles de UC-1 à UC-5, et celles que ces cas partagent avec UC-25. UC-1 applique aussi BR-36, BR-213 et BR-214, écrites avec d'autres cas. UC-4 applique aussi BR-24, BR-29, BR-223, BR-299, BR-301 et BR-302, écrites avec UC-3. UC-5 applique aussi BR-67, BR-96, BR-97 et BR-98, écrites avec UC-10 et UC-14. Une carte rouge (« → carte rouge ») est une question que la source ne tranche pas : elle attend sa décision ouverte.

### BR-1 — Un fichier existant du dépôt ne change qu'avec l'accord du décideur

- **Statut** : Validé
- **Règle** : Le système ne doit changer un fichier qui existe dans le dépôt d'un projet qu'avec l'accord du décideur, donné au moment même sur le changement qui lui est montré, et il doit dire ce qu'il a changé.
- **Critère de conformité** : après toute préparation, rejouée ou non, chaque fichier qui existait dans le dépôt avant elle existe encore. Il est identique, octet pour octet, sauf si le décideur a accepté le changement que le résumé nomme, après l'avoir vu, au moment où il s'écrit. Un oui donné d'avance, ou la demande de prendre toutes les propositions, n'est pas cet accord : le fichier reste tel quel, et le résumé montre le changement exact et le geste qui l'accepte. Ce geste, fait plus tard, est l'accord et l'écriture à la fois. Il porte sur le changement montré : si le fichier a changé depuis, il est refusé, et le changement est montré de nouveau. Un non donné d'avance vaut : il n'écrit rien dans le dépôt.
- **Exemples** :
  - BR-1.E1 (nominal) — Étant donné un dépôt qui a son propre fichier des règles, quand le décideur le rend orchestrable, alors ce fichier est gardé tel quel, et le résumé dit pourquoi.
  - BR-1.E2 (limite) — Étant donné un dépôt déjà orchestrable, quand le décideur rejoue la préparation, alors aucun fichier du dépôt ne change.
  - BR-1.E3 (limite) — Étant donné un fichier des règles que le décideur a vidé, quand il rejoue la préparation, alors le fichier vide est gardé : il existe, donc il est au projet.
  - BR-1.E4 (limite) — Étant donné un fichier des fins de ligne qui ne les fixe pas, quand le décideur accepte d'y ajouter la ligne, alors cette ligne est le seul changement, et le résumé la nomme.
  - BR-1.E5 (limite) — Étant donné ce même fichier, et un oui donné d'avance, quand la préparation tourne sans personne pour répondre, alors le fichier ne change pas, et le résumé montre la ligne qui serait ajoutée, et le geste qui l'accepte.
  - BR-1.E6 (échec) — Étant donné ce changement montré, puis le fichier modifié par quelqu'un, quand le décideur l'accepte, alors rien n'est écrit, et le changement est montré de nouveau.
- **Source** : C-11 (révisée le 2026-12-17 : « Il n'écrit dans un fichier existant du dépôt qu'avec l'accord du décideur, donné au moment même, et il dit ce qu'il a changé ») ; décideur, 2026-12-17, Q2.12 a ; SRC-1 § 1 (l'installeur abandonné), § 3.3 (règles 2 et 3). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-9 : C-11 tenue à la lettre, l'accord portant sur le changement montré.
- **Justification** : chaque règle de propriété de l'ancien installeur était « un endroit où détruire du travail en silence » (SRC-1 § 1). L'accord du décideur garde les deux protections de C-11 : rien ne change sans qu'il le voie, et aucun manifeste.
- **Priorité** : Must — un changement non vu dans le dépôt d'un projet est irrattrapable une fois commité, et passe inaperçu tant que personne ne relit le fichier.
- **Cas d'utilisation** : UC-1

### BR-2 — Le dépôt ne reçoit que les fichiers d'amorce absents

- **Statut** : Validé
- **Règle** : Quand le système initialise un dépôt, il doit n'y créer que les fichiers d'amorce qui y sont absents.
- **Critère de conformité** : après toute initialisation, chaque fichier créé dans le dépôt est l'un des trois fichiers d'amorce, et il y était absent avant elle.
- **Exemples** :
  - BR-2.E1 (nominal) — Étant donné un dépôt sans aucun fichier d'amorce, quand le décideur le rend orchestrable, alors le dépôt gagne les trois fichiers d'amorce, et rien d'autre.
  - BR-2.E2 (limite) — Étant donné un dépôt qui a déjà les trois fichiers d'amorce, quand le décideur le rend orchestrable, alors aucun fichier n'est créé dans le dépôt.
  - BR-2.E3 (limite) — Étant donné un dépôt dont le fichier des fins de ligne existe sans fixer les fins de ligne, quand le décideur le rend orchestrable, alors aucun fichier n'est créé à côté de lui : le système demande s'il faut y ajouter la ligne (BR-44).
- **Source** : SRC-1 § 3.3 (règle 4), § 3.4 (« le dépôt cible, où ne vont que » le fichier des règles, son import et un fichier des fins de ligne absent), § 4.2 (tableau des verbes, l'initialisation) ; C-11 (révisée le 2026-12-17) ; décideur, 2026-12-17, Q2.10 a (plus de fichier déposé à côté) ; périmètre 1.
- **Justification** : le dépôt est au projet. Ce que nunki tient pour un projet vit dans son home, hors du dépôt, pour ne jamais entrer dans son historique.
- **Priorité** : Must — une écriture de nunki dans le dépôt d'un projet est irrattrapable une fois commitée (SRC-1 § 3.3).
- **Cas d'utilisation** : UC-1

### BR-3 — Rien n'est écrit avant la confirmation

- **Statut** : Validé
- **Règle** : Le système ne doit rien écrire, ni dans le dépôt, ni dans un home, avant que le décideur ait confirmé ce que la configuration du projet déclarera.
- **Critère de conformité** : une initialisation qui s'arrête avant la confirmation laisse le dépôt et les homes tels qu'ils étaient.
- **Exemples** :
  - BR-3.E1 (nominal) — Étant donné un premier passage où le système pose ses questions, quand le décideur confirme, alors la configuration est écrite avec ses réponses.
  - BR-3.E2 (limite) — Étant donné la dernière question posée, quand le décideur interrompt l'initialisation, alors rien n'est écrit.
  - BR-3.E3 (échec) — Étant donné une réponse que le système ne lit à aucune de ses reprises, quand il renonce, alors rien n'est écrit, et il nomme la question.
- **Source** : SRC-1 § 4.2 (tableau des verbes, l'initialisation : « Rien n'est écrit avant la confirmation »).
- **Justification** : une proposition fausse ne doit pas devenir une configuration que l'initialisation ne réécrit plus (BR-4).
- **Priorité** : Must — relâchée, une détection fausse serait écrite dans une configuration que plus rien ne réécrit, sans que le décideur l'ait vue.
- **Cas d'utilisation** : UC-1

### BR-4 — La configuration du projet n'est jamais réécrite par l'initialisation

- **Statut** : Validé
- **Règle** : Si la configuration du projet existe, alors le système ne doit pas la réécrire en initialisant le dépôt.
- **Critère de conformité** : une initialisation rejouée ne pose aucune question, et laisse la configuration du projet identique, octet pour octet.
- **Exemples** :
  - BR-4.E1 (nominal) — Étant donné une configuration qui déclare la stack « rust », quand le décideur rejoue l'initialisation, alors la configuration ne change pas.
  - BR-4.E2 (limite) — Étant donné une configuration qui déclare « rust » seule, et un dépôt qui déclare aussi une application Next.js dans « frontend », quand le décideur rejoue l'initialisation, alors la configuration ne change pas, et le résumé signale la stack « next » non déclarée.
- **Source** : SRC-1 § 4.2 (tableau des verbes, l'initialisation : « il n'est jamais réécrit »).
- **Justification** : la configuration du projet est au décideur, qui l'a confirmée puis, peut-être, retouchée.
- **Priorité** : Must — une configuration réécrite perdrait en silence les retouches du décideur : ses chemins protégés, ses branches, ses délais.
- **Cas d'utilisation** : UC-1

### BR-5 — Une stack inconnue est refusée

- **Statut** : Validé
- **Règle** : Si le décideur nomme une stack que nunki ne connaît pas, alors le système doit refuser ce nom.
- **Critère de conformité** : aucune initialisation ne laisse, dans le home, de fragment pour une stack que nunki ne connaît pas.
- **Exemples** :
  - BR-5.E1 (nominal) — Étant donné la stack « python », quand le décideur la déclare, alors son fragment est écrit.
  - BR-5.E2 (échec) — Étant donné la stack « cobol », quand le décideur la déclare, alors l'initialisation refuse, et nomme les stacks que nunki connaît.
  - BR-5.E3 (échec) — Étant donné la stack « cobol » donnée d'avance, quand la préparation la refuse, alors aucun home n'est laissé pour le dépôt (BR-45).
- **Source** : SRC-1 § 4.2 (« Les fragments de stack » : « refuse un nom qu'il ne connaît pas plutôt que de laisser un répertoire vide qui se lit comme configuré »).
- **Justification** : un fragment vide se lirait comme une stack configurée.
- **Priorité** : Must — relâchée, une stack sans fragment passerait pour configurée, et rien ne jugerait ses missions.
- **Cas d'utilisation** : UC-1

### BR-6 — Un fichier de fragment n'est à nunki que s'il est intact

- **Statut** : Validé
- **Règle** : Le système doit tenir un fichier de fragment pour le sien seulement si ses octets sont ceux d'une version qu'il a livrée, sans rien enregistrer chez le projet pour en décider.
- **Critère de conformité** : un fichier de fragment dont les octets ne sont ceux d'aucune version livrée n'est jamais remplacé, et le home ne porte aucun registre de propriété.
- **Exemples** :
  - BR-6.E1 (nominal) — Étant donné un fichier de fragment écrit par une version plus ancienne de nunki et jamais touché, quand le système le juge, alors il est intact, donc à nunki.
  - BR-6.E2 (limite) — Étant donné le même fichier dont le projet a changé un seul octet, quand le système le juge, alors il est réécrit, donc au projet.
- **Source** : SRC-1 § 1 (l'installeur abandonné) ; SRC-1 § 4.2, « Les fragments suivent nunki » (« Un fichier n'est à nunki que si ses octets sont des octets que nunki a livrés », « Rien n'est enregistré chez le projet ») ; C-11.
- **Justification** : un registre lu sur disque pourrait revendiquer une retouche humaine. Une empreinte absente de la liste de ce que nunki a livré ne peut que faire garder le fichier.
- **Priorité** : Must — une règle de propriété fausse détruit en silence le travail du projet.
- **Cas d'utilisation** : UC-1

### BR-7 — Le rafraîchissement ne remplace qu'un fichier intact et ancien

- **Statut** : Validé
- **Règle** : Quand le décideur demande le rafraîchissement des fragments, le système doit remplacer chaque fichier de fragment intact et ancien, et lui seul.
- **Critère de conformité** : après un rafraîchissement, chaque fichier intact et ancien porte la version du jour, et chaque fichier réécrit est inchangé, avec la version du jour déposée à côté.
- **Exemples** :
  - BR-7.E1 (nominal) — Étant donné un script de batterie intact et ancien, quand le décideur demande le rafraîchissement, alors il est remplacé par la version du jour, et reste exécutable.
  - BR-7.E2 (limite) — Étant donné un script de batterie que le projet a calqué sur sa propre intégration continue, quand le décideur demande le rafraîchissement, alors il est gardé, et la version du jour est déposée à côté.
  - BR-7.E3 (limite) — Étant donné un fichier intact et ancien, quand le décideur rejoue l'initialisation sans demander le rafraîchissement, alors le fichier est gardé, et le résumé dit que le rafraîchissement le remplacerait.
- **Source** : SRC-1 § 4.2, « Les fragments suivent nunki » (« Intact et ancien », « Réécrit par le projet : il est au projet ») ; SRC-1 § 3.3 (règle 3).
- **Justification** : sans rafraîchissement, un correctif de nunki n'atteindrait aucun projet existant ; sans cette borne, le rafraîchissement effacerait les retouches du projet.
- **Priorité** : Must — un fichier réécrit qui serait remplacé perdrait en silence le travail du projet.
- **Cas d'utilisation** : UC-1

### BR-8 — Le rafraîchissement attend qu'aucun conteneur du projet ne tourne

- **Statut** : Validé
- **Règle** : Tant qu'un conteneur du projet tourne, le système doit refuser le rafraîchissement des fragments.
- **Critère de conformité** : un rafraîchissement demandé pendant qu'un conteneur du projet tourne ne change aucun fichier, et nomme ce qui tourne.
- **Exemples** :
  - BR-8.E1 (nominal) — Étant donné un projet dont aucun conteneur ne tourne, quand le décideur demande le rafraîchissement, alors il a lieu, et il tient le verrou de chaque slot du projet pendant qu'il écrit.
  - BR-8.E2 (échec) — Étant donné le run d'un codeur en cours dans le slot « s1 », quand le décideur demande le rafraîchissement, alors il est refusé, et aucun fichier ne change.
- **Source** : SRC-1 § 4.2, « Les fragments suivent nunki » (« Le rafraîchissement est refusé tant qu'un conteneur du projet tourne […] et tient tous les slots du projet pendant qu'il écrit »).
- **Justification** : les scripts d'une stack sont montés un à un dans les conteneurs ; un conteneur qui tourne garderait l'ancien, et jugerait un agent avec un script que personne ne voit.
- **Priorité** : Must — relâchée, un agent serait jugé par un script qui n'est plus celui du home, sans que rien ne le montre.
- **Cas d'utilisation** : UC-1

### BR-9 — Deux homes ne nomment jamais le même dépôt

- **Statut** : Validé
- **Règle** : Si deux homes nomment le même dépôt, alors le système doit refuser d'ouvrir son projet, et nommer les deux homes.
- **Critère de conformité** : aucun geste n'ouvre le projet d'un dépôt que deux homes nomment ; le refus nomme les deux homes.
- **Exemples** :
  - BR-9.E1 (nominal) — Étant donné un seul home qui nomme le dépôt « /a/api », quand le décideur ouvre le projet de « /a/api », alors il est ouvert.
  - BR-9.E2 (échec) — Étant donné deux homes qui nomment tous deux « /a/api », quand le décideur ouvre le projet de « /a/api », alors le système refuse, et nomme les deux homes.
  - BR-9.E3 (limite) — Étant donné un home qui nomme déjà « /a/api », quand le décideur prépare de nouveau « /a/api », alors ce home est gardé, et aucun second home n'est préparé.
- **Source** : décideur, 2026-12-17, Q2.9 (« Gardé : deux homes qui nomment le même dépôt sont refusés, et nommés ») ; SRC-1 § 4.1, ligne « le registre des sessions » (« C'est un index, jamais l'autorité »).
- **Justification** : deux homes pour un dépôt, ce sont deux HQ ; les missions de l'un seraient introuvables depuis l'autre.
- **Priorité** : Must — relâchée, les missions et le HQ d'un projet se partageraient entre deux homes, sans que rien ne le dise.
- **Cas d'utilisation** : UC-1

### BR-10 — Un home ne quitte pas un dépôt vivant

- **Statut** : Validé
- **Règle** : Quand le décideur rattache le home d'un projet à un nouveau chemin, le système doit refuser tant que l'ancien chemin abrite encore un dépôt.
- **Critère de conformité** : aucun rattachement ne réussit si l'ancien chemin du home contient un dépôt.
- **Exemples** :
  - BR-10.E1 (nominal) — Étant donné un home qui nomme « /a/api », et un dépôt déplacé de « /a/api » à « /c/api », quand le décideur rattache ce home à « /c/api », alors le home nomme « /c/api ».
  - BR-10.E2 (échec) — Étant donné un dépôt encore présent à « /a/api », quand le décideur rattache son home à « /c/api », alors le système refuse, et nomme « /a/api ».
- **Source** : SRC-1 § 4.1, ligne « le registre des sessions » (« en refusant tant que l'ancien chemin abrite encore un dépôt, qui est le projet de quelqu'un ») ; décideur, 2026-12-17, Q2.9.
- **Justification** : le dépôt de l'ancien chemin est le projet de quelqu'un ; lui prendre son HQ le priverait de ses missions.
- **Priorité** : Must — relâchée, un projet vivant perdrait son HQ et ses missions sans un mot.
- **Cas d'utilisation** : UC-1

### BR-42 — Le projet d'un dépôt se trouve en lisant les homes

- **Statut** : Validé
- **Règle** : Le système doit trouver le projet d'un dépôt en lisant les homes, dont chacun nomme son dépôt, sans tenir d'index à part.
- **Critère de conformité** : aucun fichier hors des homes ne dit quel dépôt sert un projet. Après deux préparations simultanées de deux dépôts, le système trouve chacun des deux projets par son dépôt.
- **Exemples** :
  - BR-42.E1 (nominal) — Étant donné un home qui nomme « /a/api », quand le décideur lance un geste dans « /a/api », alors le système trouve ce projet.
  - BR-42.E2 (limite) — Étant donné deux dépôts « /a/api » et « /b/web » préparés en même temps, quand la préparation finit, alors le système trouve chacun des deux projets par son dépôt.
  - BR-42.E3 (limite) — Étant donné un dépôt déplacé de « /a/api » à « /c/api », quand le décideur lance un geste dans « /c/api », alors aucun projet n'est trouvé, tant que son home n'y est pas rattaché (BR-10).
- **Source** : décideur, 2026-12-17, Q2.9 (« plus de registre des sessions » ; « en lisant les homes, qui nomment déjà leur dépôt ») ; SRC-1 § 4.1, ligne « le registre des sessions » (« C'est un index, jamais l'autorité »).
- **Justification** : le registre pouvait perdre une ligne quand deux préparations l'écrivaient en même temps, et la reconstruction que SRC-1 promettait n'existait pas. Les homes nomment déjà leur dépôt.
- **Priorité** : Must — relâchée, un projet pourrait se perdre, avec son HQ et ses missions, sans que rien ne le dise.
- **Cas d'utilisation** : UC-1

### BR-43 — Le décideur voit les projets que nunki connaît

- **Statut** : Validé
- **Règle** : Quand le décideur le demande, le système doit afficher chaque projet qu'il connaît, avec son identifiant et le dépôt que nomme son home.
- **Critère de conformité** : chaque home apparaît une fois. Un home dont la configuration ne se lit pas est nommé avec la raison, jamais omis.
- **Exemples** :
  - BR-43.E1 (nominal) — Étant donné deux homes, qui nomment « /a/api » et « /b/web », quand le décideur demande les projets, alors il lit deux lignes, chacune avec l'identifiant du projet et son dépôt.
  - BR-43.E2 (limite) — Étant donné un troisième home dont la configuration ne se lit pas, quand le décideur demande les projets, alors ce home est nommé, avec la raison.
- **Source** : décideur, 2026-12-17, Q2.9 (« ce besoin est tenu par une commande de nunki qui affiche les projets, l'identifiant et le dépôt de chacun, en lisant les homes ») ; SRC-3 § 4.
- **Justification** : le décideur avait demandé le registre « pour facilement retrouver qui est qui plutôt que de lire chaque dossier » (Q2.9).
- **Priorité** : Should — relâchée, le décideur lirait chaque dossier pour retrouver un projet : coûteux, mais visible.
- **Cas d'utilisation** : UC-1

### BR-44 — Les fins de ligne d'un fichier existant ne se fixent qu'avec l'accord du décideur

- **Statut** : Validé
- **Règle** : Si le fichier des fins de ligne existe sans fixer les fins de ligne, alors le système doit demander au décideur, pendant la préparation, s'il faut y ajouter la ligne qui les fixe.
- **Critère de conformité** : la question montre la ligne et l'endroit où elle s'ajoute. Sur un oui, la ligne qui fixe les fins de ligne est ajoutée en tête du fichier, le reste du fichier ne change pas, et le système nomme les fichiers du dépôt qui seront à convertir. Sur un non, rien n'est écrit dans le dépôt, et le refus est noté dans la configuration du projet. Sans réponse, rien n'est écrit. Un oui donné d'avance n'écrit rien non plus : l'accord se donne sur le changement montré, au moment où il s'écrit (BR-1). Un non donné d'avance vaut, et il est noté. Aucun fichier n'est déposé à côté, dans le dépôt.
- **Exemples** :
  - BR-44.E1 (nominal) — Étant donné un fichier des fins de ligne qui ne les fixe pas, quand le décideur répond oui, alors la ligne est la première du fichier, et le résumé nomme les fichiers à convertir.
  - BR-44.E2 (limite) — Étant donné le même fichier, quand le décideur répond non, alors le fichier ne change pas, la configuration du projet note son refus, et le contrôle suivant montre la ligne comme le choix du décideur, sans avertir (BR-56).
  - BR-44.E3 (nominal) — Étant donné le même fichier, quand personne n'est là pour répondre, avec ou sans oui donné d'avance, alors rien n'est écrit dans ce fichier, aucun choix n'est noté, et le contrôle montre la ligne en ambre, avec le geste qui l'accepte ou la refuse (BR-58).
  - BR-44.E4 (limite) — Étant donné un fichier des fins de ligne qui les fixe déjà, quand le décideur prépare le dépôt, alors aucune question n'est posée.
  - BR-44.E5 (limite) — Étant donné une configuration du projet déjà écrite, quand le décideur rejoue la préparation, alors la question n'est pas posée, la configuration n'est pas réécrite (BR-4), et le contrôle montre la ligne en ambre tant qu'aucun choix n'est noté (BR-58).
- **Source** : décideur, 2026-12-17, Q2.18 a ; décideur, 2026-12-17, Q2.10 a (« Si tu réponds oui, il ajoute la ligne en tête et te dit quels fichiers seront à convertir. C'est une exception à C-11, limitée à ce cas et à ton accord ») ; décideur, 2026-12-17, Q2.17 (« nunki note ton refus dans la configuration du projet. Le contrôle l'affiche ensuite comme ton choix, sans avertir ») ; Q2.12 a ; C-11 (révisée le 2026-12-17) ; SRC-1 § 3.3 (règle 4), § 4.2 bis (ligne « fins de ligne »). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-9 : le oui donné d'avance n'est pas l'accord que demande C-11.
- **Justification** : un fichier proposé à côté, dans le dépôt, était une écriture que C-11 excluait. Écrire dans le fichier même, sur l'accord du décideur donné au moment même, garde le dépôt sous son regard. Noter le refus évite de le redemander, et d'en avertir à chaque contrôle.
- **Priorité** : Must — relâchée, un fichier du projet changerait sans que le décideur l'ait vu, et le changement serait commité avec le reste.
- **Cas d'utilisation** : UC-1

### BR-45 — Une préparation qui ne finit pas ne laisse pas de home

- **Statut** : Validé
- **Règle** : Si une préparation est refusée ou interrompue, alors le système ne doit laisser aucun home qu'elle a commencé à préparer.
- **Critère de conformité** : après une préparation refusée ou interrompue d'un dépôt qu'aucun home ne nommait, aucun home ne nomme ce dépôt, et la liste des projets ne le montre pas. Un home qui existait avant elle reste.
- **Exemples** :
  - BR-45.E1 (nominal) — Étant donné un dépôt jamais préparé, quand la préparation finit, alors un home nomme le dépôt.
  - BR-45.E2 (échec) — Étant donné la stack « cobol » donnée d'avance, quand la préparation la refuse, alors aucun home ne nomme le dépôt.
  - BR-45.E3 (échec) — Étant donné une préparation que la veille de la machine interrompt pendant qu'elle écrit le home, quand le décideur liste les projets, alors aucun home ne nomme le dépôt, et la préparation rejouée repart des questions.
  - BR-45.E4 (limite) — Étant donné un dépôt déjà orchestrable, quand une préparation rejouée est interrompue, alors son home reste.
- **Source** : SRC-1 § 4.2 (tableau des verbes, l'initialisation : « Rien n'est écrit avant la confirmation »), « Les fragments de stack » (« plutôt que de laisser un répertoire vide qui se lit comme configuré »).
- **Justification** : *Proposition IA*, demandée par l'orchestrateur le 2026-12-17 comme garantie minimale. Un home inachevé se lirait comme un projet configuré, et la préparation rejouée le garderait.
- **Priorité** : Must — relâchée, un projet à moitié préparé passerait pour prêt, sans que rien ne le dise.
- **Cas d'utilisation** : UC-1

### BR-46 — Un fichier que la préparation écrit est entier ou absent

- **Statut** : Validé
- **Règle** : Le système doit écrire chaque fichier de la préparation en entier, ou pas du tout.
- **Critère de conformité** : après une préparation interrompue, chaque fichier qu'elle écrivait est absent, entier dans son ancienne version, ou entier dans la nouvelle ; jamais coupé.
- **Exemples** :
  - BR-46.E1 (nominal) — Étant donné une préparation qui finit, quand le décideur lit l'import du fichier des règles, alors il est entier.
  - BR-46.E2 (échec) — Étant donné une préparation interrompue pendant qu'elle écrit l'import du fichier des règles, quand le décideur regarde le dépôt, alors ce fichier est absent ou entier, et la préparation rejouée le crée entier s'il manque.
  - BR-46.E3 (limite) — Étant donné un rafraîchissement interrompu pendant qu'il remplace un fichier de fragment, quand le décideur regarde le home, alors ce fichier est l'ancien ou le nouveau, entier.
- **Source** : SRC-1 § 3.3 (règle 3), § 4.2, « Les fragments suivent nunki » ; C-11.
- **Justification** : *Proposition IA*, demandée par l'orchestrateur le 2026-12-17 comme garantie minimale. Un fichier d'amorce coupé serait gardé à la préparation suivante comme celui du décideur (BR-1), et rien ne le dirait.
- **Priorité** : Must — relâchée, un fichier coupé passerait pour un fichier du projet, en silence.
- **Cas d'utilisation** : UC-1

### BR-11 — Un slot ne partage rien de l'historique du dépôt

- **Statut** : Validé
- **Règle** : Quand le système crée un slot, il doit en faire un clone du dépôt qui ne partage aucun fichier de son historique avec lui.
- **Critère de conformité** : aucun fichier de l'historique du slot n'est un fichier de l'historique du dépôt ; changer l'un ne change pas l'autre.
- **Exemples** :
  - BR-11.E1 (nominal) — Étant donné un projet orchestrable, quand la mission « m1 » démarre, alors son slot a sa propre copie de l'historique, à côté du dépôt.
  - BR-11.E2 (échec) — Étant donné le slot de « m1 », quand un fichier de son historique est altéré, alors l'historique du dépôt reste intact.
- **Source** : SRC-1 § 3.2 (ligne « pousser, atteindre le dépôt principal » : un clone « sans liens durs »), § 4.2 bis (ligne « clone local ») ; décideur, 2026-12-17, Q2.7 a.
- **Justification** : un clone qui partage ses fichiers d'historique avec le dépôt laisse une écriture dans le conteneur corrompre l'historique de l'humain.
- **Priorité** : Must — une corruption de l'historique du dépôt est irrattrapable.
- **Cas d'utilisation** : UC-2

### BR-12 — Une mission démarrée occupe son slot jusqu'à son archivage

- **Statut** : Abandonné (2026-12-17, Q2.7 a : un slot neuf par mission, la question du slot occupé disparaît ; voir BR-47)
- **Règle** : Tant qu'une mission démarrée n'est pas archivée, le système doit la tenir pour l'occupante de son slot.
- **Critère de conformité** : la liste des slots nomme, pour chaque slot, chaque mission démarrée et non archivée qui l'a pour slot, et dit libre un slot qui n'en a aucune.
- **Exemples** :
  - BR-12.E1 (nominal) — Étant donné la mission « m1 » démarrée dans « s1 », quand le décideur liste les slots, alors « s1 » est occupé par « m1 ».
  - BR-12.E2 (limite) — Étant donné « m1 » vérifiée, ou rendue à l'arbitre humain, et non archivée, quand le décideur liste les slots, alors « s1 » est encore occupé par « m1 ».
  - BR-12.E3 (limite) — Étant donné « m1 » archivée, quand le décideur liste les slots, alors « s1 » est libre.
  - BR-12.E4 (limite) — Étant donné « s1 » occupé par « m1 », quand le décideur démarre une autre mission dans « s1 », alors SRC-1 ne dit pas si le démarrage est refusé, et le code l'accepte.
- **Source** : SRC-1 § 4.2, « Ce que les listes disent » (« une mission démarrée occupe son slot jusqu'à son archivage »), « Slots et branches » (« un slot par mission »).
- **Justification** : le slot porte l'arbre et la branche de sa mission jusqu'à ce qu'elle soit close ; deux missions dans un slot mêleraient leur travail.
- **Priorité** : Must — relâchée, deux missions partageraient un lieu de travail sans que rien ne le montre.
- **Cas d'utilisation** : UC-2

### BR-13 — Un slot qui porte du travail non rapatrié n'est pas détruit sans forçage

- **Statut** : Validé
- **Règle** : Si un slot porte du travail non rapatrié, alors le système doit refuser de le détruire, sauf si le décideur le force expressément.
- **Critère de conformité** : une destruction demandée sans forçage sur un slot dont un commit manque au dépôt ne détruit rien, et nomme la branche et le nombre de commits. Le forçage ne couvre que la perte montrée (BR-228).
- **Exemples** :
  - BR-13.E1 (nominal) — Étant donné le slot de « m1 », dont chaque commit est dans le dépôt, quand « m1 » est archivée, alors le slot est détruit.
  - BR-13.E2 (échec) — Étant donné le slot de « m1 », dont la branche « mission/m1 » porte 2 commits que le dépôt n'a pas, quand sa destruction est demandée sans forçage, alors elle est refusée, et nomme « mission/m1 » et les 2 commits.
  - BR-13.E3 (limite) — Étant donné le même slot, sa perte montrée et inchangée, quand le décideur force sa destruction, alors il est détruit, et la perte est nommée et journalisée (BR-50).
  - BR-13.E4 (limite) — Étant donné un slot dont chaque commit est dans le dépôt, mais dont l'arbre porte du travail non commité, quand sa destruction est demandée sans forçage, alors elle est refusée aussi (BR-55).
- **Source** : SRC-1 § 3.3 (règle 2 : « un slot […] n'est pas supprimé ni remis à zéro tant qu'il porte des commits non rapatriés ») ; décideur, 2026-12-17, Q2.7 a (« rien n'est détruit tant que les commits du slot ne sont pas rapatriés ») ; décideur, 2026-12-16, Q2.8 b (« Forcer reste possible »). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-4 : le renvoi à BR-228.
- **Justification** : un commit que le dépôt n'a pas est un travail que personne d'autre ne tient.
- **Priorité** : Must — le travail perdu est irrattrapable.
- **Cas d'utilisation** : UC-2, UC-24

### BR-55 — Un slot qui porte du travail non commité n'est pas détruit sans forçage

- **Statut** : Validé
- **Règle** : Si l'arbre d'un slot porte du travail non commité, alors le système doit refuser de le détruire, sauf si le décideur le force expressément.
- **Critère de conformité** : une destruction demandée sans forçage sur un slot dont l'arbre porte un fichier changé et non commité ne détruit rien, et nomme ces fichiers. Le forçage ne couvre que la perte montrée (BR-228).
- **Exemples** :
  - BR-55.E1 (nominal) — Étant donné le slot de « m1 », dont l'arbre ne porte aucun changement non commité, quand « m1 » est archivée, alors le slot est détruit.
  - BR-55.E2 (échec) — Étant donné le slot de « m1 », dont l'arbre porte 3 fichiers changés et non commités, quand sa destruction est demandée sans forçage, alors elle est refusée, et nomme les 3 fichiers.
  - BR-55.E3 (limite) — Étant donné le même slot, sa perte montrée et inchangée, quand le décideur force sa destruction, alors il est détruit, et les fichiers perdus sont nommés et journalisés (BR-50).
- **Source** : décideur, 2026-12-17, Q2.16 (« nunki refuse, sauf si tu forces. Dans ce cas, il nomme les fichiers perdus et le note au journal, comme pour les commits ») ; décideur, 2026-12-16, Q2.8 b ; SRC-1 § 3.3 (règle 2 : « Il ne supprime jamais un fichier qu'il n'a pas créé »). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-4 : le renvoi à BR-228.
- **Justification** : un fichier non commité n'existe que dans ce slot ; le détruire sans le dire le perdrait sans trace.
- **Priorité** : Must — le travail perdu est irrattrapable.
- **Cas d'utilisation** : UC-2, UC-24

### BR-14 — Rien n'est remis au propre sous un run en cours

- **Statut** : Abandonné (2026-12-17, Q2.7 a : plus de remise au propre ; un slot n'est détruit qu'à l'archivage de sa mission)
- **Règle** : Tant qu'un run ou une campagne de mutation est en cours dans un slot, le système doit refuser sa remise au propre.
- **Critère de conformité** : une remise au propre demandée pendant un run ou une campagne du slot ne retire aucun conteneur, aucun cache, et ne touche pas l'arbre.
- **Exemples** :
  - BR-14.E1 (nominal) — Étant donné « s1 » où rien ne tourne, quand le décideur demande sa remise au propre, alors elle a lieu.
  - BR-14.E2 (échec) — Étant donné une campagne de mutation en cours dans « s1 », quand le décideur demande sa remise au propre, alors elle est refusée, et dit qu'une campagne est en cours.
  - BR-14.E3 (échec) — Étant donné le run d'un intégrateur en cours dans « s1 », quand le décideur demande sa remise au propre, alors elle est refusée, et nomme la mission.
- **Source** : SRC-1 § 4.2, « Ce que les listes disent » (« tant qu'un run ou une campagne de mutation est en vol dans le slot »).
- **Justification** : retirer le conteneur d'un run en cours le terminerait sous la mission qui le porte.
- **Priorité** : Must — un run coupé par une remise au propre fausserait la mission, sans que sa cause apparaisse.
- **Cas d'utilisation** : UC-2

### BR-15 — Un état illisible n'est pas un état au repos

- **Statut** : Abandonné (2026-12-17, Q2.7 a : plus de remise au propre ; un slot ne sert qu'à sa mission)
- **Règle** : Si le système ne peut pas lire l'état d'une mission non archivée du projet, alors il doit refuser la remise au propre de tout slot du projet.
- **Critère de conformité** : tant que l'état d'une mission non archivée, le magasin d'état ou la liste des missions ne se lit pas, aucune remise au propre ne change quoi que ce soit, et chacune nomme ce qui ne se lit pas et la raison.
- **Exemples** :
  - BR-15.E1 (nominal) — Étant donné l'état de chaque mission non archivée lisible, et aucun qui place un run dans « s1 », quand le décideur demande la remise au propre de « s1 », alors elle a lieu.
  - BR-15.E2 (échec) — Étant donné l'état illisible de la mission « m2 », non archivée, quand le décideur demande la remise au propre de « s1 », alors elle est refusée, nomme l'état de « m2 », et dit comment passer.
  - BR-15.E3 (limite) — Étant donné l'état illisible d'une mission archivée, quand le décideur demande la remise au propre de « s1 », alors cet état n'est pas lu, et la remise au propre a lieu.
  - BR-15.E4 (limite) — Étant donné une mission cadrée et jamais démarrée, sans état, quand le décideur demande la remise au propre de « s1 », alors elle se lit comme rien en cours, et la remise au propre a lieu.
- **Source** : SRC-1 § 4.2, « Ce que les listes disent » (« Un état qui ne se lit pas n'est pas un état qui dit que rien ne tourne » ; « Une liste de missions qui ne se lit pas n'est pas une liste vide »).
- **Justification** : un état qui ne se lit pas ne peut pas dire si la mission tourne dans ce slot. La limite est écrite : il bloque la remise au propre de tous les slots du projet.
- **Priorité** : Must — relâchée, une remise au propre couperait un run qu'on n'a pas su voir.
- **Cas d'utilisation** : UC-2

### BR-16 — La remise au propre ne retire que les caches du slot

- **Statut** : Abandonné (2026-12-17, Q2.7 a : plus de remise au propre ; voir BR-49)
- **Règle** : Quand le système remet un slot au propre, il doit retirer les caches de ce slot, et eux seuls.
- **Critère de conformité** : après une remise au propre, aucun cache du slot ne reste, y compris ceux d'une mission dont le dossier et l'état ont disparu, et aucune donnée des services du projet n'est retirée.
- **Exemples** :
  - BR-16.E1 (nominal) — Étant donné « s1 » qui garde les caches des missions « m1 » et « m2 », quand le décideur le remet au propre, alors les deux sont retirés, et son clone reste.
  - BR-16.E2 (limite) — Étant donné un cache de « s1 » laissé par une mission dont le dossier a été supprimé à la main, quand le décideur remet « s1 » au propre, alors ce cache est retiré aussi.
  - BR-16.E3 (limite) — Étant donné une base de données de service du projet levée pour « s1 », quand le décideur remet « s1 » au propre, alors ses données sont gardées.
  - BR-16.E4 (échec) — Étant donné un cache que le moteur de conteneurs refuse de retirer, quand le décideur remet « s1 » au propre, alors ce cache est nommé avec la raison, et la remise au propre finit en échec.
- **Source** : SRC-1 § 3.3 (règle 2 : « nunki slot reset les retire, pour toutes les missions du slot »), § 4.2, « Ce que les listes disent ».
- **Justification** : un cache de compilation ou un état de harnais devenu mauvais survit à toutes les reconstructions ; seule la remise au propre l'atteint. Les données des services sont au projet.
- **Priorité** : Must — retirer les données des services du projet serait une perte irrattrapable.
- **Cas d'utilisation** : UC-2

### BR-17 — Un seul geste à la fois change l'état d'un slot

- **Statut** : Validé
- **Règle** : Tant qu'un geste qui change l'état d'un slot est en cours, le système doit refuser tout autre geste qui change l'état de ce slot.
- **Critère de conformité** : deux gestes qui changent l'état d'un même slot ne progressent jamais ensemble ; le second refuse et nomme le premier. Les gestes qui changent l'état d'un slot sont le démarrage de sa mission, son recadrage, la vérification, la reprise d'une mission rendue sur un problème majeur, l'abandon, l'archivage, la mise de côté d'un état illisible (BR-295), le rejeu d'une preuve (BR-262), la reconstruction de l'environnement pour ce slot, la destruction du slot, la livraison de la mission à la forge, sa fusion comprise, les décisions d'un humain sur la mission du slot (avis d'équivalence, survivant accepté tel quel, ratification, refus, retrait d'un avis, d'une levée ou d'une acceptation, levée d'un constat, renvoi au codeur), les décisions de nunki sur l'avis de l'agent arbitre, et le rafraîchissement des fragments, qui tient tous les slots. nunki écrit ses décisions en tenant déjà le slot (BR-178). La vérification ne tient le slot que le temps de lire, de juger, d'appliquer et de lancer. Un run d'agent ne le tient pas, celui de l'agent arbitre compris : un humain peut donc trancher pendant ce run. Ce qu'une autre règle refuse pendant un run reste refusé (BR-25, BR-246, BR-262, BR-265). Les gestes qui lisent, dont le contrôle, et les gestes sur un agent (consigne, retenue, gel, arrêt, et la reprise qui lève une retenue ou un gel, BR-136) ne sont jamais refusés pour lui.
- **Exemples** :
  - BR-17.E1 (nominal) — Étant donné aucun geste en cours sur le slot « s1 » de la mission « m1 », quand la vérification de « m1 » commence, alors elle tient « s1 » le temps de son travail.
  - BR-17.E2 (échec) — Étant donné une vérification en cours dans « s1 », quand la destruction de « s1 » est demandée, alors elle est refusée, et nomme la vérification.
  - BR-17.E3 (limite) — Étant donné une vérification en cours dans « s1 », quand le décideur contrôle le projet, alors le contrôle passe sans attendre.
  - BR-17.E4 (échec) — Étant donné une vérification en cours dans « s1 », quand le décideur reconstruit l'environnement pour « s1 », alors la reconstruction est refusée, nomme la vérification, et ne demande rien au moteur de conteneurs.
  - BR-17.E5 (échec) — Étant donné nunki qui demande la fusion de « m1 », dont le slot est « s1 », quand l'arbitre humain renvoie « m1 » au codeur, alors le renvoi est refusé, et nomme la livraison.
  - BR-17.E6 (limite) — Étant donné l'agent arbitre qui juge « m-7 » de « m1 », et aucune vérification en cours, quand « Alice » déclare « m-7 » équivalent, alors sa décision s'écrit, et l'avis ne s'y applique pas (BR-178).
- **Source** : SRC-1 § 4.2, « L'état de `nunki` est persisté, et verrouillé » (« Le verrou ne couvre que les verbes qui changent l'état »), « Les versions sont celles du dépôt » (la reconstruction pour un slot), « Les fragments suivent nunki » (le rafraîchissement) ; décideur, 2026-12-17, Q2.7 a ; décideur, 2026-12-21, Q2.31 a (les décisions d'un humain sur la mission). *Révisée le 2026-12-22* (décideur, Q2.34, Q2.36 a, Q2.38 a) : la fusion, le survivant accepté tel quel, et les décisions de nunki sur l'avis de l'agent arbitre. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-20 : le retrait d'une levée ou d'une acceptation (BR-227). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-246, UC-20, UC-21 et UC-24 : le recadrage, la reprise d'une mission rendue, l'abandon, l'archivage et le rejeu d'une preuve. *Révisée le 2026-12-22* (décideur, Q2.60 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la mise de côté d'un état. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique : un run d'agent ne tient pas le slot.
- **Justification** : deux gestes sur un slot, c'est deux agents dans un même arbre, ou un arbre détruit sous un agent. Un geste qui lit ne change rien, et ne doit jamais attendre.
- **Priorité** : Must — deux gestes concurrents sur un slot mêlent en silence deux travaux, ou coupent un run.
- **Cas d'utilisation** : UC-2, UC-3, UC-11, UC-20, UC-21, UC-24, UC-25

### BR-18 — Un verrou dont le détenteur a disparu se lève seul

- **Statut** : Validé
- **Règle** : Si le processus qui a pris le verrou d'un slot n'existe plus, alors le système doit tenir ce verrou pour libre.
- **Critère de conformité** : un verrou dont le détenteur nommé n'existe plus ne fait refuser aucun geste, et sa levée laisse une ligne au journal de nunki.
- **Exemples** :
  - BR-18.E1 (nominal) — Étant donné le verrou de « s1 » pris par une vérification arrêtée par une veille de la machine, quand le décideur relance la vérification, alors le verrou est repris, et le journal le dit.
  - BR-18.E2 (échec) — Étant donné le verrou de « s1 » tenu par une vérification qui tourne, quand la destruction de « s1 » est demandée, alors elle est refusée.
- **Source** : SRC-1 § 4.2, « L'état de `nunki` est persisté, et verrouillé » (« Un verrou orphelin se lève tout seul »).
- **Justification** : une vérification dure des heures, et doit survivre à la mort de la session HQ et à la veille de la machine. Un verrou orphelin bloquerait le slot pour toujours.
- **Priorité** : Should — relâchée, un slot resterait bloqué : coûteux, mais visible, puisque chaque refus nomme le verrou.
- **Cas d'utilisation** : UC-2

### BR-19 — Le silence du moteur de conteneurs n'est jamais une réponse

- **Statut** : Validé
- **Règle** : Si le moteur de conteneurs ne répond pas, ou répond sans ce qu'on lui demande, alors le système ne doit jamais lire sa réponse comme « aucun ».
- **Critère de conformité** : pour chaque question posée au moteur, une réponse absente ou incomplète mène à un refus, pour un geste qui change l'état, à une ligne non vérifiée, pour le contrôle, ou à une attente plafonnée, pour la vérification d'une mission (BR-283) ; jamais à « aucun conteneur », « aucun cache » ou « tenu ».
- **Exemples** :
  - BR-19.E1 (nominal) — Étant donné un moteur qui répond qu'aucun conteneur n'écrit l'arbre de « s1 », quand le décideur reconstruit l'environnement pour « s1 », alors la reconstruction a lieu.
  - BR-19.E2 (échec) — Étant donné un moteur qui ne répond pas, quand le décideur reconstruit l'environnement pour « s1 », alors la reconstruction est refusée, et dit que le moteur n'a pas répondu.
  - BR-19.E3 (échec) — Étant donné un moteur qui ne répond pas, quand le décideur contrôle le projet, alors la ligne des versions de chaque stack est non vérifiée.
  - BR-19.E4 (limite) — Étant donné un moteur qui refuse de retirer un cache encore monté, quand le slot « s1 » est détruit, alors ce cache est nommé avec le refus, et jamais dit absent.
  - BR-19.E5 (échec) — Étant donné un moteur qui ne dit pas ce qui tourne, quand le décideur demande le rafraîchissement des fragments, alors le rafraîchissement est refusé, et aucun fichier ne change.
- **Source** : SRC-1 § 4.2, « Les versions sont celles du dépôt » (« Un moteur qui ne répond pas […] est une réponse à part, jamais lue comme « aucun » » ; « « non vérifié » si l'image n'existe pas ou si le moteur ne répond pas »), « Ce que les listes disent » (« en distinguant « aucun volume de ce nom » d'un refus ») ; SRC-3 § 4 (« A check that cannot say "I do not know" will lie »). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : l'attente pendant une vérification.
- **Justification** : une question qui échoue pour une raison étrangère à son sujet doit avoir sa propre réponse ; sinon le système agit sur un « aucun » qu'il n'a pas constaté.
- **Priorité** : Must — un silence lu comme « aucun » laisse construire, retirer ou conclure sur une réponse fausse, sans que rien ne le montre.
- **Cas d'utilisation** : UC-1, UC-2, UC-3, UC-14, UC-25

### BR-47 — Chaque mission a un slot neuf, qui ne sert qu'à elle

- **Statut** : Validé
- **Règle** : Quand une mission démarre, le système doit lui créer un slot neuf, qui ne sert qu'à elle.
- **Critère de conformité** : chaque mission démarrée et non archivée a son slot, créé à son démarrage ; aucun slot ne sert à deux missions ; la liste des slots nomme, pour chacun, sa mission. Aucune mission ne travaille dans un slot dont la création n'a pas fini.
- **Exemples** :
  - BR-47.E1 (nominal) — Étant donné un projet orchestrable, quand la mission « m1 » démarre, alors un slot neuf est créé pour elle, et la liste des slots le dit.
  - BR-47.E2 (limite) — Étant donné un projet orchestrable, quand « m1 » et « m2 » démarrent en même temps, alors chacune a son propre slot neuf.
  - BR-47.E3 (limite) — Étant donné « m1 » vérifiée, ou rendue à l'arbitre humain, et non archivée, quand le décideur liste les slots, alors le slot de « m1 » existe encore, et ne sert qu'à elle.
  - BR-47.E4 (échec) — Étant donné une création de slot que la veille de la machine interrompt, quand « m1 » démarre, alors elle ne démarre pas dans ce slot inachevé ; le démarrage rejoué reprend où il s'est arrêté, et « m1 » finit avec un seul slot, entier (décideur, 2026-12-19, Q2.23 ; BR-86).
- **Source** : décideur, 2026-12-17, Q2.7 a (« Un slot neuf par mission, créé au démarrage et détruit à l'archivage. La question du slot occupé disparaît ») ; SRC-1 § 4.2, « Slots et branches » (« un slot par mission »).
- **Justification** : un slot détruit ne dépend d'aucune liste de nettoyage complète, alors que la remise au propre a dû être complétée quatre fois en décembre (Q2.7). Seule la copie du dépôt est refaite : l'environnement est au projet.
- **Priorité** : Must — relâchée, deux missions partageraient un lieu de travail et mêleraient leur travail sans que rien ne le montre.
- **Cas d'utilisation** : UC-2

### BR-48 — Rien dans un slot ne vient d'une autre mission

- **Statut** : Validé
- **Règle** : Le système ne doit rien mettre dans le slot d'une mission qui vienne d'une autre mission.
- **Critère de conformité** : à sa création, l'arbre du slot est un clone du dépôt tel qu'il est, ses caches sont vides, et aucun cache ni aucune donnée d'un autre slot n'y est monté. L'environnement du projet n'est pas une donnée d'une mission : il est au projet, et partagé par les slots dont la branche épingle les mêmes versions (BR-230).
- **Exemples** :
  - BR-48.E1 (nominal) — Étant donné « m1 » archivée, dont le slot gardait un cache de compilation et un état de harnais, quand « m2 » démarre, alors son slot n'a ni l'un ni l'autre.
  - BR-48.E2 (limite) — Étant donné un cache du slot de « m1 » que sa destruction n'a pas pu retirer, quand « m2 » démarre, alors ce cache n'est jamais monté dans le slot de « m2 ».
  - BR-48.E3 (limite) — Étant donné l'environnement construit pour le projet aux versions que la branche de « m2 » épingle, quand « m2 » démarre, alors son agent démarre sur cet environnement : il n'est à aucune mission.
- **Source** : décideur, 2026-12-17, Q2.7 a (« les images sont au projet et non au slot […], seule la copie du dépôt est refaite ») ; SRC-1 § 4.2, « Ce que les listes disent » (un cache devenu mauvais « survit à toutes les reconstructions d'image »). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-230 : le partage par jeu de versions.
- **Justification** : un cache ou un état de harnais laissé par une mission fausserait la suivante, et rien ne le montrerait.
- **Priorité** : Must — relâchée, une mission hériterait en silence de ce qu'une autre a laissé.
- **Cas d'utilisation** : UC-2

### BR-49 — Le slot d'une mission est détruit à son archivage

- **Statut** : Validé
- **Règle** : Quand une mission est archivée, le système doit détruire son slot : son clone, son miroir et ses caches.
- **Critère de conformité** : après l'archivage, ni le clone, ni le miroir, ni les caches du slot n'existent ; le dossier de la mission reste au HQ ; le système dit ce qu'il a détruit. Un cache que le moteur de conteneurs refuse de retirer est nommé avec la raison, et la destruction finit en échec.
- **Exemples** :
  - BR-49.E1 (nominal) — Étant donné « m1 », dont le slot ne porte aucun travail non rapatrié, quand le décideur l'archive, alors le slot, son miroir et ses caches n'existent plus, et le dossier de « m1 » reste au HQ.
  - BR-49.E2 (échec) — Étant donné un cache que le moteur refuse de retirer, quand le slot de « m1 » est détruit, alors ce cache est nommé avec la raison, la destruction finit en échec, et la rejouer la termine.
  - BR-49.E3 (limite) — Étant donné une destruction que la veille de la machine interrompt, quand le décideur la rejoue, alors elle se termine.
  - BR-49.E4 (nominal) — Étant donné un service du projet qui a gardé des données au nom du slot de « m1 », quand « m1 » est archivée, alors ces données sont détruites avec le slot, sans forçage (BR-57).
- **Source** : décideur, 2026-12-17, Q2.7 a ; SRC-1 § 4.1 (« Le dossier de mission vit au HQ »), § 4.2, « Un slot est un clone et un miroir » (la suppression d'un slot « emporte le miroir »).
- **Justification** : un slot détruit ne dépend d'aucune liste de nettoyage complète (Q2.7) : ce qu'il gardait part avec lui.
- **Priorité** : Should — relâchée, des slots finis resteraient sur le disque : coûteux, mais visible, et sans effet sur la mission suivante, qui a son slot neuf.
- **Cas d'utilisation** : UC-2, UC-24

### BR-57 — Les données d'un service au nom du slot partent avec lui, sans forçage

- **Statut** : Validé
- **Règle** : Quand le système détruit un slot, il doit aussi détruire les données qu'un service du projet a gardées au nom de ce slot, sans demander de forçage.
- **Critère de conformité** : après la destruction d'un slot, aucune donnée qu'un service gardait à son nom n'existe, et le compte rendu de la destruction les nomme. Ces données seules n'exigent jamais de forçage. Un slot créé plus tard sous le même nom n'en trouve aucune.
- **Exemples** :
  - BR-57.E1 (nominal) — Étant donné le slot de « m1 », dont aucun service ne garde de données à son nom, quand « m1 » est archivée, alors le slot est détruit sans forçage.
  - BR-57.E2 (nominal) — Étant donné un service « db » qui garde des données au nom du slot de « m1 », et un slot qui ne porte ni commit non rapatrié ni travail non commité, quand « m1 » est archivée, alors le slot et les données de « db » sont détruits sans forçage, et le système nomme ces données.
  - BR-57.E3 (limite) — Étant donné le même slot, dont l'arbre porte aussi 3 fichiers non commités, quand sa destruction est demandée sans forçage, alors elle est refusée pour ces fichiers seuls (BR-55), et les données de « db » restent avec le slot.
  - BR-57.E4 (limite) — Étant donné un slot détruit ainsi, quand un slot est créé plus tard sous le même nom, alors il ne trouve aucune donnée de « db » laissée par le premier.
- **Source** : décideur, 2026-12-17, Q2.19 a (« Elles sont détruites avec le slot. Sinon, un slot créé plus tard sous le même nom en hériterait, contre ta décision « une mission n'hérite de rien » »), dont la clause de forçage est révisée par Q2.20 a (« Les données d'un service sont détruites avec le slot sans forçage, et nunki les nomme dans son compte rendu. Le forçage reste exigé pour les commits non rapatriés et le travail non commité, qui sont le produit de la mission ») ; décideur, 2026-12-17, Q2.7 a.
- **Justification** : gardées, ces données passeraient à la mission suivante d'un slot du même nom ; détruites sans le dire, elles seraient perdues sans trace. Les exiger d'un forçage ferait du forçage un geste de routine pour tout projet qui a un service, et l'alerte ne dirait plus rien (Q2.20).
- **Priorité** : Must — relâchée, une mission hériterait en silence des données d'une autre, ou des données seraient perdues sans trace.
- **Cas d'utilisation** : UC-2, UC-24

### BR-53 — Un slot détruit ne laisse aucune sonde

- **Statut** : Validé
- **Règle** : Quand le système détruit un slot, il doit aussi retirer toute sonde levée pour ce slot.
- **Critère de conformité** : après la destruction d'un slot, aucune sonde levée pour lui n'existe, qu'un contrôle l'ait levée avant la destruction ou pendant. La façon de faire se décide en phase 6.
- **Exemples** :
  - BR-53.E1 (nominal) — Étant donné une sonde qu'un contrôle interrompu a laissée à côté du slot de « m1 », quand « m1 » est archivée, alors la sonde est retirée avec le slot.
  - BR-53.E2 (limite) — Étant donné un contrôle qui sonde le slot de « m1 », quand ce slot est détruit, alors aucune sonde n'en reste, et les lignes des sondes de ce contrôle sont non vérifiées cette fois-ci, jamais tenues (BR-51).
- **Source** : décideur, 2026-12-17, Q2.13 (« un slot détruit ne laisse aucune sonde. La façon de faire se décide en phase 6 ») ; SRC-1 § 4.2, « Les versions sont celles du dépôt » (la sonde « laissé[e] levé[e] par une sonde interrompue »).
- **Justification** : une sonde laissée après son slot garderait levé ce que plus rien ne nomme, et un contrôle en cours dirait tenu ce qu'il n'a pas pu finir.
- **Priorité** : Should — relâchée, des sondes orphelines resteraient levées : coûteux, mais visible.
- **Cas d'utilisation** : UC-2, UC-24, UC-25

### BR-50 — Un forçage nomme ce qu'il perd, et le journal le garde

- **Statut** : Validé
- **Règle** : Si le décideur force la destruction d'un slot qui porte du travail non rapatrié ou non commité, alors le système doit nommer ce qui est perdu, et en garder une ligne au journal du projet.
- **Critère de conformité** : chaque destruction forcée qui perd du travail nomme, avant de finir, la branche et le nombre de commits perdus, et les fichiers non commités perdus ; le journal du projet en garde une ligne qui les nomme. La perte nommée est celle qui a été montrée avant (BR-228).
- **Exemples** :
  - BR-50.E1 (nominal) — Étant donné le slot de « m1 », dont la branche « mission/m1 » porte 2 commits que le dépôt n'a pas, montrés et inchangés, quand le décideur force sa destruction, alors le système nomme « mission/m1 » et les 2 commits perdus, et le journal du projet en garde une ligne.
  - BR-50.E2 (échec) — Étant donné le même slot, quand sa destruction est demandée sans forçage, alors elle est refusée (BR-13).
  - BR-50.E3 (limite) — Étant donné un slot dont chaque commit est dans le dépôt et dont l'arbre ne porte aucun changement, quand le décideur force sa destruction, alors rien n'est perdu, et la destruction est celle de tout slot.
  - BR-50.E4 (nominal) — Étant donné le slot de « m1 », dont l'arbre porte 3 fichiers changés et non commités, montrés et inchangés, quand le décideur force sa destruction, alors le système nomme les 3 fichiers perdus, et le journal du projet en garde une ligne.
- **Source** : décideur, 2026-12-16, Q2.8 b (« Forcer reste possible, mais nunki nomme la branche et le nombre de commits perdus, et le note au journal ») ; décideur, 2026-12-17, Q2.16 (« il nomme les fichiers perdus et le note au journal, comme pour les commits ») ; SRC-1 § 3.3 (règle 2). Les données qu'un service garde au nom du slot n'en relèvent pas : elles partent sans forçage (décideur, 2026-12-17, Q2.20, BR-57). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-4 : le renvoi à BR-228.
- **Justification** : forcer reste un geste du décideur ; nommer la perte la rend visible au moment où elle a lieu, et le journal la garde pour qui la cherchera.
- **Priorité** : Must — relâchée, une perte de travail ne laisserait aucune trace.
- **Cas d'utilisation** : UC-2, UC-24

### BR-20 — Les versions sont celles du dépôt

- **Statut** : Validé
- **Règle** : Quand le dépôt épingle une version exacte, le système doit la donner à l'environnement, à la place de la valeur par défaut du fragment.
- **Critère de conformité** : pour chaque version qu'une source du dépôt donne exacte, l'environnement porte cette version, et la trace inscrite sur lui la nomme.
- **Exemples** :
  - BR-20.E1 (nominal) — Étant donné un fragment Rust qui porte par défaut le canal « stable », et un dépôt qui épingle « 1.89.0 », quand le décideur construit l'environnement, alors il porte « 1.89.0 ».
  - BR-20.E2 (limite) — Étant donné une version facultative que rien n'épingle dans le dépôt, quand le décideur construit l'environnement, alors la valeur par défaut du fragment reste, et le compte rendu le dit, avec la raison pour chaque source essayée.
  - BR-20.E3 (limite) — Étant donné un dépôt qui change sa version épinglée après l'initialisation, quand le décideur reconstruit l'environnement, alors la nouvelle version est prise : les versions se lisent à chaque reconstruction, jamais à l'initialisation.
- **Source** : SRC-1 § 4.2, « Les versions sont celles du dépôt, pas celles du fragment » (dont « Lu à `nunki slot rebuild`, jamais à `nunki init` ») ; BO-10 ; périmètre 18.
- **Justification** : une chaîne d'outils qui n'est pas celle du dépôt part chercher la bonne derrière un pare-feu qui ne nomme aucun de ses hôtes, et le projet est jugé sur une autre version que la sienne.
- **Priorité** : Must — un code jugé avec une autre version que celle du projet donne un vert qui ne le dit pas.
- **Cas d'utilisation** : UC-3

### BR-21 — Un intervalle ou un alias n'est pas une version

- **Statut** : Validé
- **Règle** : Si une source donne un intervalle ou un alias, alors le système doit la tenir pour une source qui ne donne rien, et essayer la suivante.
- **Critère de conformité** : aucune version portée par l'environnement ne vient d'une source qui donnait un intervalle ou un alias.
- **Exemples** :
  - BR-21.E1 (nominal) — Étant donné une source qui donne « 22 », quand le système lit la version de Node, alors il retient « 22 ».
  - BR-21.E2 (échec) — Étant donné une première source qui donne « >=20 », et une seconde qui donne « 22 », quand le système lit la version de Node, alors il écarte la première, avec la raison, et retient « 22 ».
  - BR-21.E3 (échec) — Étant donné une source qui donne « ^3.12 », ou l'alias « lts/iron », quand le système la lit, alors elle ne donne rien.
- **Source** : SRC-1 § 4.2, « Les versions sont celles du dépôt » (« un intervalle (`>=20`, `^3.12`) ou un alias (`lts/iron`) est refusé, puisque le traduire en étiquette d'image serait deviner »).
- **Justification** : traduire un intervalle en version, c'est deviner une version que personne n'a choisie.
- **Priorité** : Must — une version devinée change à chaque reconstruction, sans que personne l'ait voulu.
- **Cas d'utilisation** : UC-3

### BR-22 — Une version requise ne nomme pas un canal qui bouge

- **Statut** : Validé
- **Règle** : Si la valeur lue pour une version requise ne porte aucun chiffre avant son premier tiret, alors le système doit la refuser comme un canal qui bouge, sauf si ce canal est suivi d'une date écrite AAAA-MM-JJ.
- **Critère de conformité** : la valeur est coupée à son premier tiret. Elle est une version si sa première partie contient un chiffre. Sinon, elle n'est acceptée que si la suite commence par une date de la forme AAAA-MM-JJ, seule ou suivie d'un tiret.
- **Exemples** :
  - BR-22.E1 (nominal) — Étant donné « 1.99 », « 22 », « 3.12 » ou « 1.89.0-x86_64-unknown-linux-gnu », quand le système lit une version requise, alors c'est une version.
  - BR-22.E2 (échec) — Étant donné « stable », « beta », « nightly », « lts » ou « latest », quand le système lit une version requise, alors elle est refusée comme un canal, avec la raison, et la source suivante est essayée.
  - BR-22.E3 (échec) — Étant donné « stable-x86_64-unknown-linux-gnu » ou « lts-iron », quand le système lit une version requise, alors elle est refusée comme le canal seul.
  - BR-22.E4 (limite) — Étant donné « nightly-2026-11-01 » ou « nightly-2026-11-01-x86_64-unknown-linux-gnu », quand le système lit une version requise, alors c'est un canal daté, accepté.
  - BR-22.E5 (limite) — Étant donné « nightly-2026-02-30 », quand le système lit une version requise, alors elle est acceptée : la forme de la date est exacte, et l'existence du jour n'est pas vérifiée.
- **Source** : SRC-1 § 4.2, « Les versions sont celles du dépôt » (« Une version requise contient un chiffre avant son premier tiret »).
- **Justification** : un canal bouge ; l'environnement construit aujourd'hui ne porterait plus la même version demain. La règle porte sur la forme de la valeur, pour qu'aucun canal ni aucune plateforme ne soit nommé par le cœur.
- **Priorité** : Must — une version qui bouge rend le vert d'hier faux aujourd'hui, en silence.
- **Cas d'utilisation** : UC-3

### BR-23 — Une version requise sans version exacte bloque tout lancement

- **Statut** : Validé
- **Règle** : Si aucune source ne donne de version exacte pour une version requise, alors le système doit refuser tout lancement d'agent dans le projet.
- **Critère de conformité** : tant qu'une version requise n'a pas de version exacte, chaque lancement refuse, et nomme chaque source essayée, pourquoi elle n'a rien donné, et où épingler la version. Ce contrôle passe avant toute reconstruction que nunki lance seul (BR-223) : la refaire ne donnerait pas la version. Au démarrage, la mission reste non démarrée (BR-86). En cours de mission, c'est un problème majeur, du quatrième cas : nunki ne choisit jamais une version à la place du projet (BR-180). Ni tentative, ni volet, ni lot de correction n'est consommé.
- **Exemples** :
  - BR-23.E1 (nominal) — Étant donné un projet Rust qui épingle sa version requise, quand le décideur démarre une mission, alors l'agent est lancé.
  - BR-23.E2 (échec) — Étant donné un projet Python dont aucune source ne donne de version exacte, quand le décideur démarre une mission, alors le lancement est refusé, et dit où épingler la version de Python.
  - BR-23.E3 (limite) — Étant donné un fragment qui dit ne requérir aucune version, quand le décideur démarre une mission, alors rien n'est à épingler, et l'agent est lancé.
  - BR-23.E4 (limite) — Étant donné un fragment antérieur à la règle, qui ne dit pas quelles versions sont requises, quand le décideur démarre une mission, alors le lancement est refusé, avec la procédure : le système ne devine pas.
  - BR-23.E5 (limite) — Étant donné la même version requise non épinglée, quand le décideur reconstruit l'environnement, alors la reconstruction finit en succès, et dit la version manquante comme une erreur.
  - BR-23.E6 (échec) — Étant donné « m1 » démarrée, et un commit du codeur qui retire l'épingle de la version requise, quand la vérification en vient au run suivant de « m1 », alors aucun agent n'est lancé, rien n'est reconstruit, et c'est un problème majeur qui nomme la version et où l'épingler.
- **Source** : SRC-1 § 4.2, « Les versions sont celles du dépôt » (« Rien d'exact pour un argument requis : rouge, et lancement refusé », « `nunki slot rebuild` construit quand même », « Un fragment antérieur à la règle est rouge, jamais deviné »). *Révisée le 2026-12-22* (décideur, Q2.48 a, Q2.37 a) : le refus reste, et c'est un problème majeur en cours de mission. *Proposition IA* pour le quatrième cas.
- **Justification** : le projet ne doit pas tourner sur une chaîne d'outils que personne n'a choisie et qui change à chaque reconstruction. La reconstruction réussit quand même : dite en échec, elle serait relancée pour rien.
- **Priorité** : Must — un agent lancé sans version exacte produit un résultat qu'aucune version précise ne justifie.
- **Cas d'utilisation** : UC-3

### BR-24 — Un lancement compare l'environnement à la branche de sa mission

- **Statut** : Validé
- **Règle** : Si l'environnement ne porte pas ce que la branche de la mission épingle dans le slot, alors le système ne doit pas y lancer d'agent.
- **Critère de conformité** : aucun agent ne démarre quand une version que la branche de sa mission épingle diffère de celle que porte l'environnement. Ce refus n'attend pas un humain : nunki reconstruit l'environnement seul, compare de nouveau, puis lance (BR-223).
- **Exemples** :
  - BR-24.E1 (nominal) — Étant donné un environnement qui porte « 1.89.0 », et la branche de « m1 » qui épingle « 1.89.0 », quand la vérification lance le run suivant de « m1 », alors l'agent démarre.
  - BR-24.E2 (échec) — Étant donné un environnement qui porte « 1.89.0 », et un commit du codeur qui épingle « 1.90.0 » sur la branche de « m1 », quand la vérification en vient au run suivant de « m1 », alors aucun agent n'est lancé sur « 1.89.0 » : nunki reconstruit l'environnement, et l'agent démarre sur « 1.90.0 ».
  - BR-24.E3 (limite) — Étant donné l'environnement reconstruit pour « s1 », où la branche épingle « 1.90.0 », et « s2 » dont la branche épingle « 1.89.0 », et aucun environnement gardé pour cette version (BR-230), quand « s2 » en vient à son run suivant, alors nunki reconstruit l'environnement pour « s2 » avant de lancer, et le dit.
- **Source** : SRC-1 § 4.2, « Les versions sont celles du dépôt » (« Un lancement compare l'image à ce que la branche du slot épingle », « Deux gardes »). *Révisée le 2026-12-22* (décideur, Q2.48 a) : la garde reste, et nunki reconstruit seul au lieu d'attendre un humain. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-230 : le cas où aucun environnement n'est gardé.
- **Justification** : la base ou un commit du codeur a pu changer une version depuis la construction ; le premier outil du run se perdrait dans un téléchargement refusé.
- **Priorité** : Must — un agent lancé sur d'autres versions que celles de sa branche serait jugé sur un environnement qui n'est pas le sien.
- **Cas d'utilisation** : UC-3

### BR-223 — nunki reconstruit seul l'environnement qu'un lancement demande

- **Statut** : Validé
- **Règle** : Quand le lancement d'un agent demande un environnement que le projet n'a pas, le système doit le reconstruire lui-même, puis lancer l'agent.
- **Critère de conformité** : un lancement demande une reconstruction quand aucun environnement gardé du projet (BR-230) ne porte ce que la branche de la mission épingle (BR-24), quand la description de celui qui le porte a changé (BR-29), ou quand il n'existe pas. Le système ne reconstruit que pour un lancement qu'il peut faire : ni pour une mission retenue ou arrêtée (BR-119, BR-181), ni pendant une attente (BR-98), ni à une limite atteinte (BR-99), ni sans version exacte pour une version requise (BR-23). Il reconstruit sous le verrou que la vérification ou le démarrage tient déjà sur le slot (BR-17). Après la reconstruction, il compare une fois de plus ; un écart qui reste est un échec (BR-301). Un moteur de conteneurs qui ne répond pas suit BR-19 et BR-283 : rien n'est construit ni lancé. Voir aussi : une reconstruction à la fois (BR-299), les conteneurs laissés levés (BR-300), l'interruption (BR-302) et la trace (BR-303).
- **Exemples** :
  - BR-223.E1 (nominal) — Étant donné un environnement qui porte « 1.89.0 », et un commit du codeur de « m1 » qui épingle « 1.90.0 », quand la vérification en vient au run suivant de « m1 », alors nunki arrête le conteneur du run fini, reconstruit l'environnement, et lance l'agent sur « 1.90.0 », sans appeler personne.
  - BR-223.E6 (limite) — Étant donné « m1 » retenue, dont la branche épingle une version qu'aucun environnement gardé ne porte, quand la vérification passe, alors rien n'est reconstruit, et aucun agent n'est lancé.
- **Source** : décideur, 2026-12-22, Q2.48 a (« nunki reconstruit l'environnement seul ») ; Q2.34 ; Q2.37 a. SRC-1 § 4.2 (« Un lancement compare l'image à ce que la branche du slot épingle ») attendait `nunki slot rebuild` d'un humain : la règle s'en écarte par Q2.48 a. *Proposition IA* : une seule reconstruction à la fois, les conteneurs laissés levés arrêtés d'abord, les essais bornés, dont la valeur n'a pas de source, et la reconstruction gardée dans l'état. H-11 pour l'interruption ; OD-15 pour le conteneur laissé levé. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-230 : un environnement gardé et à jour ne se reconstruit pas. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : le moteur muet pendant une vérification. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique : la règle est coupée ; la reconstruction unique, les conteneurs laissés levés, l'échec, l'interruption et la trace vont à BR-299 à BR-303, avec leurs exemples.
- **Justification** : un codeur qui change une version fait un geste ordinaire. Attendre un humain pour reconstruire laisserait la mission arrêtée hors d'un problème majeur (BR-179).
- **Priorité** : Must — relâchée, une mission attendrait en silence une reconstruction que personne ne sait devoir faire (BO-1).
- **Cas d'utilisation** : UC-3, UC-10, UC-14

### BR-299 — Une seule reconstruction a lieu à la fois dans un projet

- **Statut** : Validé
- **Règle** : Tant qu'une reconstruction que nunki a lancée n'a pas servi à lancer son agent, le système ne doit en commencer aucune autre dans le projet.
- **Critère de conformité** : aucune autre reconstruction ne passe donc entre elle et le départ de l'agent qu'elle sert ; une reconstruction qui échoue ou s'interrompt rend son tour. Un lancement qui attend son tour n'attend personne d'autre, et compare de nouveau quand ce tour vient. Un agent déjà lancé, dans un autre slot, garde l'environnement sur lequel il a démarré.
- **Exemples** :
  - BR-299.E1 (nominal) — Étant donné « m1 » et « m2 », dont les branches épinglent autrement, et aucun environnement gardé pour ces versions, leurs runs suivants dus au même moment, quand leurs moniteurs vérifient, alors l'une reconstruit et lance son agent, puis l'autre reconstruit et lance le sien.
  - BR-299.E2 (limite) — Étant donné « m2 » qui attend son tour, et la reconstruction faite pour « m1 » qui porte aussi ce que « m2 » épingle, quand le tour de « m2 » vient, alors rien n'est reconstruit pour elle, et son agent est lancé.
  - BR-299.E3 (limite) — Étant donné un agent de « m1 » déjà lancé sur « 1.90.0 », quand nunki reconstruit l'environnement à « 1.89.0 » pour « m2 », alors l'agent de « m1 » continue sur « 1.90.0 ».
- **Source** : reprise de BR-223, coupée. *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique.
- **Justification** : deux reconstructions mêlées feraient partir un agent sur l'environnement de l'autre.
- **Priorité** : Must — relâchée, un agent partirait sur les versions d'une autre mission, et son résultat ne vaudrait rien, sans que rien ne le montre.
- **Cas d'utilisation** : UC-3, UC-4, UC-14

### BR-300 — Avant de reconstruire, nunki arrête les conteneurs que la mission a laissés levés

- **Statut** : Validé
- **Règle** : Quand nunki reconstruit seul l'environnement pour un slot, le système doit d'abord arrêter le conteneur que le run fini de la mission a laissé levé, et celui qu'une sonde interrompue a laissé à côté du slot.
- **Critère de conformité** : le système attend la fin d'un contrôle en cours ; s'il ne sait pas si le contrôle tourne encore, il n'arrête pas la sonde. Tout autre conteneur qui écrit l'arbre fait refuser, comme pour le décideur (BR-25).
- **Exemples** :
  - BR-300.E1 (nominal) — Étant donné le conteneur du run fini de « m1 » resté levé dans « s1 », quand nunki reconstruit l'environnement pour « s1 », alors ce conteneur est arrêté d'abord, et la reconstruction a lieu.
  - BR-300.E2 (échec) — Étant donné un autre conteneur, que nunki n'a pas laissé, qui monte l'arbre de « s1 » en écriture, quand nunki veut reconstruire pour « s1 », alors il ne l'arrête pas, la reconstruction est refusée, et le refus nomme ce conteneur.
  - BR-300.E3 (limite) — Étant donné le conteneur d'une sonde à côté de « s1 », et nunki qui ne sait pas si son contrôle tourne encore, quand il veut reconstruire pour « s1 », alors la sonde n'est pas arrêtée.
- **Source** : reprise de BR-223, coupée. *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique. OD-15 pour le conteneur laissé levé.
- **Justification** : le conteneur d'un run fini n'a plus rien à faire. Sans cet arrêt, BR-25 refuserait chaque reconstruction en cours de mission.
- **Priorité** : Must — relâchée, nunki arrêterait un travail qui n'est pas le sien, ou lirait un arbre qu'un processus change encore, sans que rien ne le montre.
- **Cas d'utilisation** : UC-3, UC-14, UC-25

### BR-301 — Une reconstruction qui n'aboutit pas a des essais bornés, puis arrête la mission

- **Statut** : Validé
- **Règle** : Quand une reconstruction que nunki a lancée échoue jusqu'à la borne des essais, ou est refusée, le système doit arrêter la mission sur un problème majeur, sans lancer d'agent.
- **Critère de conformité** : une construction qui échoue est réessayée jusqu'à [seuil à fixer] (OD-46) ; un refus (BR-25, BR-28, BR-31) ne l'est pas. Le problème majeur est du quatrième cas (BR-180). Au démarrage, la mission n'est pas rendue : elle reste non démarrée, et le refus dit pourquoi (BR-86). Ni tentative, ni volet, ni lot de correction n'est consommé.
- **Exemples** :
  - BR-301.E1 (échec) — Étant donné une reconstruction que nunki a lancée pour « m1 », et qui échoue jusqu'à la borne des essais, quand le dernier essai échoue, alors aucun agent n'est lancé, « m1 » est rendue sur un problème majeur, et aucune tentative n'est consommée.
  - BR-301.E2 (échec) — Étant donné une mission « m1 » non démarrée, et une reconstruction que le démarrage demande et qui est refusée, quand le décideur la démarre, alors le démarrage est refusé avec la raison, et « m1 » reste non démarrée.
  - BR-301.E3 (nominal) — Étant donné une reconstruction que nunki a lancée pour « m1 », et dont le premier essai échoue, quand l'essai suivant aboutit avant la borne, alors l'agent est lancé, et « m1 » n'est pas arrêtée.
- **Source** : reprise de BR-223, coupée. *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique. Décideur, 2026-12-22, Q2.48 a. La borne des essais n'a pas de source.
- **Justification** : réessayer sans fin attendrait en silence ; lancer quand même mettrait l'agent sur de mauvaises versions.
- **Priorité** : Must — relâchée, la mission resterait en attente d'un environnement qui ne vient pas, sans que personne le sache (BO-1).
- **Cas d'utilisation** : UC-3, UC-4, UC-10, UC-14

### BR-302 — Une reconstruction interrompue laisse l'environnement d'avant, et se refait

- **Statut** : Validé
- **Règle** : Si une reconstruction que nunki a lancée est interrompue, alors le système doit laisser l'environnement d'avant en entier, et la refaire à la vérification suivante.
- **Critère de conformité** : aucun agent n'est lancé entre l'interruption et la reconstruction refaite. Une interruption n'est ni un essai échoué (BR-301), ni une tentative, ni un volet, ni un lot de correction.
- **Exemples** :
  - BR-302.E1 (nominal) — Étant donné une reconstruction que la veille de la machine interrompt, quand la vérification reprend, alors elle est refaite, et aucun agent n'a démarré entre-temps.
  - BR-302.E2 (limite) — Étant donné cette même interruption, quand un autre slot du projet, dont la branche épingle les versions de l'environnement d'avant, lance un agent, alors cet environnement sert encore, entier.
- **Source** : reprise de BR-223, coupée. *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique. H-11 pour l'environnement laissé entier.
- **Justification** : une machine qui s'endort est ordinaire. Un environnement à moitié construit ferait échouer un run sans rapport avec la mission.
- **Priorité** : Must — relâchée, un agent partirait sur un environnement à moitié construit, sans que rien ne le montre.
- **Cas d'utilisation** : UC-3, UC-4, UC-14

### BR-303 — Chaque reconstruction faite par nunki laisse une trace

- **Statut** : Validé
- **Règle** : Quand nunki a reconstruit seul un environnement, le système doit le garder dans l'état de la mission qui l'a demandé.
- **Critère de conformité** : l'état garde les versions d'avant et d'après, la cause et la date. Le suivi de la mission les montre. Une reconstruction n'est pas notifiée (BR-210).
- **Exemples** :
  - BR-303.E1 (nominal) — Étant donné « m1 » dont l'environnement a été reconstruit de « 1.89.0 » à « 1.90.0 », quand on suit « m1 », alors le suivi montre les deux versions et la cause.
  - BR-303.E2 (limite) — Étant donné cette reconstruction réussie, quand l'agent est lancé, alors aucune notification n'est partie.
- **Source** : reprise de BR-223, coupée. *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique.
- **Justification** : une chaîne d'outils qui change sans que rien le dise rend incompréhensible ce que l'agent voit ensuite.
- **Priorité** : Should — relâchée, le décideur chercherait pourquoi les versions ont changé : coûteux, mais visible sur l'environnement, qui porte ses versions.
- **Cas d'utilisation** : UC-3, UC-14, UC-15

### BR-25 — Pas de reconstruction pour un slot sous un conteneur qui écrit son arbre

- **Statut** : Validé
- **Règle** : Tant qu'un conteneur qui écrit l'arbre d'un slot est levé, le système doit refuser de reconstruire l'environnement pour ce slot.
- **Critère de conformité** : une reconstruction pour un slot ne lit rien dans l'arbre tant qu'un conteneur du slot, ou d'une sonde du slot, le monte en écriture ; elle refuse, nomme le conteneur et le slot, nomme la mission dont l'état place un run dans le slot, dit comment arrêter ce conteneur, et ne construit rien. Une reconstruction que nunki lance seul arrête d'abord les conteneurs que dit BR-300 ; la règle tient ensuite telle quelle.
- **Exemples** :
  - BR-25.E1 (nominal) — Étant donné « s1 » sans conteneur levé, quand le décideur reconstruit l'environnement pour « s1 », alors il est construit depuis l'arbre de « s1 ».
  - BR-25.E2 (échec) — Étant donné le conteneur qu'un run fini de « m1 » a laissé levé dans « s1 », quand le décideur reconstruit l'environnement pour « s1 », alors la reconstruction est refusée, nomme ce conteneur et « m1 », et ne construit rien.
  - BR-25.E3 (limite) — Étant donné un conteneur de « s1 » qui ne monte en écriture qu'un cache placé dans l'arbre, quand le décideur reconstruit l'environnement pour « s1 », alors ce cache n'est pas l'arbre, et la reconstruction a lieu.
  - BR-25.E4 (échec) — Étant donné le conteneur d'une sonde interrompue, resté levé à côté de « s1 », quand le décideur reconstruit l'environnement pour « s1 », alors la reconstruction est refusée.
- **Source** : SRC-1 § 4.2, « Les versions sont celles du dépôt » (« `nunki slot rebuild --slot <nom>` tient le verrou du slot, et refuse tant qu'un conteneur qui écrit l'arbre du slot est levé ») ; OD-15. *Révisée le 2026-12-22* (décideur, Q2.48 a) : la reconstruction par nunki.
- **Justification** : un processus laissé dans un conteneur qui monte l'arbre en écriture pourrait l'écrire pendant que l'hôte le lit. Le moteur, et non le journal du run, dit ce qui est levé.
- **Priorité** : Must — l'hôte construirait sur un arbre qu'un processus change sous lui, sans que rien ne le montre.
- **Cas d'utilisation** : UC-3

### BR-26 — Une source qui mène hors de l'arbre ne donne rien

- **Statut** : Validé
- **Règle** : Si une source de version mène hors de l'arbre, une fois chaque lien suivi, alors le système doit l'écarter sans lire ni nommer sa cible.
- **Critère de conformité** : aucun fichier hors de l'arbre n'est lu pour une version ; la raison du refus nomme le chemin de la source dans le dépôt, jamais celui de sa cible.
- **Exemples** :
  - BR-26.E1 (nominal) — Étant donné une source de « frontend » qui mène au fichier de version de la racine du dépôt, quand le système la lit, alors le lien est suivi : il reste dans l'arbre, c'est un choix du dépôt.
  - BR-26.E2 (échec) — Étant donné une source qui mène à un fichier hors de l'arbre, quand le système la lit, alors elle ne donne rien, la raison nomme la source, et la source suivante est essayée.
- **Source** : SRC-1 § 4.2, « Les versions sont celles du dépôt » (« Une source qui mène hors de l'arbre ne donne rien »).
- **Justification** : l'arbre est celui que les agents écrivent ; un lien posé par un agent ne doit pas faire lire à l'hôte un fichier qui est le sien.
- **Priorité** : Must — l'hôte lirait, et pourrait montrer, un fichier qui n'est pas au projet.
- **Cas d'utilisation** : UC-3

### BR-27 — Une source qui n'est pas un fichier ordinaire, ou trop grande, ne donne rien

- **Statut** : Validé
- **Règle** : Si une source de version n'est pas un fichier ordinaire, ou dépasse 64 Mio, alors le système doit la tenir pour une source qui ne donne rien, sans l'ouvrir.
- **Critère de conformité** : le système demande ce qu'est la source avant de l'ouvrir, et ne lit jamais plus de 64 Mio et un octet d'une source.
- **Exemples** :
  - BR-27.E1 (nominal) — Étant donné un fichier de verrouillage ordinaire de 183 116 octets, quand le système le lit, alors il en tire la version.
  - BR-27.E2 (limite) — Étant donné une source ordinaire d'exactement 64 Mio, quand le système la lit, alors elle est lue.
  - BR-27.E3 (échec) — Étant donné une source ordinaire de 64 Mio et un octet, quand le système la lit, alors elle ne donne rien, avec la raison, et la source suivante est essayée.
  - BR-27.E4 (échec) — Étant donné un fichier spécial ou un répertoire à la place de la source, quand le système la lit, alors elle ne donne rien, sans bloquer, et la raison dit ce qu'elle est.
- **Source** : SRC-1 § 4.2, « Les versions sont celles du dépôt » (« Une source qui n'est pas un fichier ordinaire, ou trop grande, ne donne rien » ; « jamais plus de 64 Mio et un octet lus, et un fichier plus grand ne donne rien » ; le plus grand fichier de verrouillage mesuré : 183 116 octets).
- **Justification** : ouvrir une file nommée bloque jusqu'à ce qu'on y écrive ; une source sans borne ferait lire à l'hôte ce qu'un agent y a mis.
- **Priorité** : Should — relâchée, une reconstruction ou un contrôle resterait bloqué : coûteux, mais visible.
- **Cas d'utilisation** : UC-3

### BR-28 — Une version que la description de l'environnement ne déclare pas est refusée

- **Statut** : Validé
- **Règle** : Si le fragment fait lire une version que la description de l'environnement ne déclare pas, alors le système doit refuser la reconstruction.
- **Critère de conformité** : aucune reconstruction ne réussit quand une version lue n'a pas sa place dans la description ; le refus nomme la version et la procédure.
- **Exemples** :
  - BR-28.E1 (nominal) — Étant donné un fragment dont chaque version lue est déclarée par la description, quand le décideur reconstruit l'environnement, alors la reconstruction a lieu.
  - BR-28.E2 (échec) — Étant donné un fragment écrit avant que les versions ne soient lues, dont la description ne déclare pas la version que le dépôt épingle, quand le décideur reconstruit l'environnement, alors la reconstruction est refusée, et nomme la procédure.
- **Source** : SRC-1 § 4.2, « Les versions sont celles du dépôt » (« Un argument que le Dockerfile ne déclare pas est refusé »).
- **Justification** : le moteur abandonnerait la version avec un avertissement que personne ne lit, et l'environnement garderait sa valeur par défaut : l'échec même que la règle des versions empêche.
- **Priorité** : Must — l'environnement porterait une autre version que celle épinglée, en silence.
- **Cas d'utilisation** : UC-3

### BR-29 — Un environnement dont la description a changé n'est plus lancé

- **Statut** : Validé
- **Règle** : Si la description de l'environnement a changé depuis sa construction, alors le système doit refuser tout lancement d'agent sur cet environnement.
- **Critère de conformité** : l'empreinte de la description inscrite sur l'environnement est comparée à celle du jour à chaque lancement ; une différence empêche de lancer sur cet environnement. nunki le reconstruit alors seul, puis lance (BR-223).
- **Exemples** :
  - BR-29.E1 (nominal) — Étant donné un environnement construit depuis la description du jour, quand le décideur démarre une mission, alors l'agent est lancé.
  - BR-29.E2 (échec) — Étant donné un rafraîchissement des fragments fait après la construction, quand le décideur démarre une mission, alors aucun agent n'est lancé avant que nunki ait reconstruit l'environnement.
  - BR-29.E3 (échec) — Étant donné un ajout du projet à son environnement retouché après la construction, et une reconstruction qui échoue sans que nunki sache la faire aboutir, quand le décideur démarre une mission, alors le démarrage est refusé, et aucun agent n'est lancé.
- **Source** : SRC-1 § 4.2, « Les fragments suivent nunki » (« Une image dit de quel Dockerfile elle vient »). *Révisée le 2026-12-22* (décideur, Q2.48 a) : nunki reconstruit seul au lieu d'attendre un humain.
- **Justification** : le nom d'un environnement ne dit pas de quelle description il vient ; seule l'empreinte le dit.
- **Priorité** : Must — un agent serait lancé sur un environnement qui ne correspond plus à sa description, sans que le nom le montre.
- **Cas d'utilisation** : UC-3, UC-25

### BR-30 — Le contrôle compare l'environnement à ce que le dépôt épingle

- **Statut** : Validé
- **Règle** : Si une version que le dépôt épingle diffère de celle que porte l'environnement, alors le système doit rendre ambre, au contrôle, la ligne des versions de la stack.
- **Critère de conformité** : la ligne des versions d'une stack est ambre quand une version diffère, ou quand l'environnement a été construit avant que nunki n'y inscrive ses versions : elle nomme l'écart, et dit que nunki reconstruira au prochain lancement (BR-223). Elle est rouge quand une version requise n'a pas de version exacte, car tout lancement est alors refusé (BR-23). Elle est non vérifiée quand l'environnement n'existe pas ou que le moteur de conteneurs ne répond pas ; elle n'est tenue que si chaque version concorde. Quand le projet garde plusieurs environnements (BR-230), le contrôle regarde celui que le dépôt épingle : la ligne est ambre si aucun ne porte toutes ces versions.
- **Exemples** :
  - BR-30.E1 (nominal) — Étant donné un environnement qui porte ce que le dépôt épingle, quand le décideur contrôle le projet, alors la ligne des versions est tenue.
  - BR-30.E2 (limite) — Étant donné un dépôt qui épingle « 22 » pour Node, et un environnement qui porte « 20 », quand le décideur contrôle le projet, alors la ligne est ambre, et nomme l'écart.
  - BR-30.E3 (limite) — Étant donné un environnement construit avant que nunki n'inscrive ses versions, quand le décideur contrôle le projet, alors la ligne est ambre.
  - BR-30.E4 (limite) — Étant donné un projet dont l'environnement n'a jamais été construit, quand le décideur contrôle le projet, alors la ligne est non vérifiée.
  - BR-30.E5 (échec) — Étant donné une version requise qu'aucune source ne donne exacte, quand le décideur contrôle le projet, alors la ligne est rouge, et nomme chaque source essayée, pourquoi elle n'a rien donné, puis où épingler.
- **Source** : SRC-1 § 4.2, « Les versions sont celles du dépôt » (« Deux gardes », « Rien d'exact pour un argument requis : rouge »). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-230 : lequel des environnements gardés est comparé. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique : un écart n'est plus rouge, puisque nunki le lève seul au lancement (BR-223) ; SRC-1 § 4.2 le disait rouge.
- **Justification** : le contrôle est la garde qui voit l'écart avant le lancement ; un environnement sans trace ne peut rien prouver.
- **Priorité** : Must — un écart de versions non signalé laisse croire que le projet est jugé à ses propres versions.
- **Cas d'utilisation** : UC-3, UC-25

### BR-31 — Une version lue par deux stacks est refusée

- **Statut** : Validé
- **Règle** : Si deux stacks d'un projet lisent la même version, alors le système doit refuser la reconstruction.
- **Critère de conformité** : aucun environnement n'est construit quand une même version est lue par deux stacks ; le refus nomme la version et les deux stacks.
- **Exemples** :
  - BR-31.E1 (nominal) — Étant donné une stack Rust à la racine, et une stack Next.js dans « frontend », qui lisent chacune leurs propres versions, quand le décideur construit l'environnement, alors il porte les versions des deux.
  - BR-31.E2 (échec) — Étant donné deux stacks qui lisent toutes deux la version de Node, quand le décideur construit l'environnement, alors la reconstruction est refusée.
- **Source** : SRC-1 § 4.2, « Plusieurs stacks dans un projet » (« Un argument lu par deux stacks est refusé : une valeur l'emporterait pour les deux »).
- **Justification** : l'environnement d'un projet est unique ; une valeur l'emporterait pour les deux stacks, et l'une serait construite à la version de l'autre.
- **Priorité** : Must — une stack porterait la version de l'autre, en silence.
- **Cas d'utilisation** : UC-3

### BR-228 — Un forçage ne couvre que la perte montrée

- **Statut** : Validé
- **Règle** : Si ce que la destruction d'un slot ferait perdre a grandi ou changé depuis que le système l'a montré, alors le système doit refuser le forçage, et montrer de nouveau la perte.
- **Critère de conformité** : la perte est faite des commits non rapatriés et du travail non commité. Elle se compare par ce qu'elle contient, et non par son seul compte : un autre commit, un fichier de plus ou un autre contenu du même fichier est un changement. La comparaison se fait en tenant le slot, juste avant de détruire. Un forçage demandé sans que la perte ait été montrée ne couvre rien : le système la montre, et refuse. S'il n'y a rien à perdre, il n'y a rien à montrer, et la destruction est celle de tout slot (BR-50). Une perte qui a seulement diminué est couverte. Le décideur est reconnu à son nom déclaré (BR-289). Ce qui a été montré comme non lu est couvert comme tel : le journal du projet dit que la perte n'était pas connue ; si elle se lit depuis, c'est un changement. Un refus ne détruit rien. Les données qu'un service garde au nom du slot sont montrées avec la perte, mais n'en font pas partie : qu'elles changent ne refuse jamais une destruction (BR-57 ; Q2.20).
- **Exemples** :
  - BR-228.E1 (nominal) — Étant donné le slot de « m1 » et ses 2 commits non rapatriés, montrés au décideur, quand il force la destruction et que rien n'a changé, alors le slot est détruit, et la perte est nommée et journalisée (BR-50).
  - BR-228.E2 (échec) — Étant donné ces 2 commits montrés, puis un troisième commit dans le slot, quand le décideur force, alors rien n'est détruit, et le système montre les 3 commits.
  - BR-228.E3 (limite) — Étant donné un fichier non commité montré, puis son contenu changé, quand le décideur force, alors le forçage est refusé, bien que la liste des fichiers soit la même.
  - BR-228.E4 (limite) — Étant donné ces 2 commits montrés, et les données du service « db » qui ont changé depuis, quand le décideur force, alors le slot est détruit, et les données de « db » sont nommées.
- **Source** : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-4, comme BR-74 et BR-146. Décideur, 2026-12-16, Q2.8 b et 2026-12-17, Q2.16 (forcer reste possible, la perte nommée) ; 2026-12-17, Q2.20 a (les données d'un service partent sans forçage). *Révisée le 2026-12-22* (décideur, Q2.62 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : le nom déclaré du décideur.
- **Justification** : le décideur accepte de perdre ce qu'il a lu. Un travail arrivé après sa lecture, il ne sait pas qu'il le perd.
- **Priorité** : Must — relâchée, un travail que le décideur ignorait serait détruit sous son ordre : irrattrapable.
- **Cas d'utilisation** : UC-2, UC-24

### BR-230 — Un environnement construit pour une branche ne remplace pas celui d'une autre

- **Statut** : Validé
- **Règle** : Tant qu'une mission démarrée d'un projet épingle un jeu de versions, le système doit garder l'environnement construit pour ce jeu de versions quand il en construit un autre.
- **Critère de conformité** : deux missions dont les branches épinglent autrement avancent en alternance sans qu'aucune construction ait lieu, une fois chaque environnement construit. Le lancement compare toujours l'environnement à la branche (BR-24), et à la description du jour (BR-29) : un environnement gardé qui n'est plus à jour n'est pas lancé, il est reconstruit (BR-223). Un environnement qu'aucune mission démarrée n'épingle peut être retiré ; le retirer n'arrête personne, puisque nunki sait le reconstruire. Deux branches qui épinglent les mêmes versions partagent le même environnement.
- **Exemples** :
  - BR-230.E1 (nominal) — Étant donné « m1 » dont la branche épingle « 1.90.0 », « m2 » dont la branche épingle « 1.89.0 », et les deux environnements construits, quand « m2 » puis « m1 » en viennent à leur run suivant, alors chacune est lancée sur sa version, et rien n'est reconstruit.
  - BR-230.E2 (limite) — Étant donné ces deux environnements, puis la description de l'environnement changée, quand « m2 » en vient à son run suivant, alors celui de « 1.89.0 » est reconstruit avant le lancement.
  - BR-230.E3 (échec) — Étant donné « m1 » dont la branche épingle une version qui ne peut pas être construite, quand sa reconstruction échoue, alors l'environnement de « 1.89.0 » reste, et « m2 » est lancée dessus.
- **Source** : BO-10 ; périmètre 18 ; décideur, 2026-11-29, Q1.24 c. *Proposition IA* de l'analyste métier, lot H1 (2026-12-22) : le moyen de ne plus reconstruire à chaque alternance.
- **Justification** : nunki reconstruit seul (BR-223), et plus personne n'est bloqué. Mais deux missions en parallèle se feraient reconstruire leur environnement à chaque run, et chacune attendrait l'autre.
- **Priorité** : Should — relâchée, BR-24 et BR-223 tiennent encore : l'environnement est reconstruit à chaque alternance, ce qui coûte du temps, et se voit au suivi.
- **Cas d'utilisation** : UC-4

### BR-231 — Le compte d'un run est celui que la règle la plus précise désigne

- **Statut** : Validé
- **Règle** : Au lancement d'un run, le système doit prendre le compte que nomme le cadre figé de la mission, sinon celui de la configuration du projet, sinon le compte par défaut du décideur.
- **Critère de conformité** : quand aucune règle ne nomme un compte et qu'un seul est déclaré, c'est lui. Quand plusieurs le sont et qu'aucune règle n'en désigne un, le lancement est refusé, et nomme les comptes déclarés : le système n'en choisit jamais un lui-même. Au démarrage, la mission reste non démarrée (BR-86) ; en cours de mission, c'est un problème majeur, sans tentative consommée (BR-180). Un compte que le cadre nomme est figé avec lui, et seul un recadrage le change (UC-11). Un compte que le cadre ne nomme pas est cherché de nouveau à chaque lancement. L'état de la mission garde, pour chaque run, le compte et la règle qui l'a désigné.
- **Exemples** :
  - BR-231.E1 (nominal) — Étant donné les comptes « perso » et « pro », et « pro » nommé par la configuration du projet, quand un run de « m1 », dont le cadre ne nomme aucun compte, est lancé, alors il part sur « pro ».
  - BR-231.E2 (limite) — Étant donné la même configuration, et « m2 » dont le cadre nomme « perso », quand un run de « m2 » est lancé, alors il part sur « perso ».
  - BR-231.E3 (échec) — Étant donné deux comptes déclarés, et aucune règle qui en désigne un, quand le décideur démarre « m1 », alors le démarrage est refusé, nomme les deux comptes, et « m1 » reste non démarrée.
  - BR-231.E4 (limite) — Étant donné « m1 » démarrée, et un second compte déclaré depuis, sans règle qui en désigne un, quand le run suivant de « m1 » est dû, alors rien n'est lancé, et c'est un problème majeur qui nomme les deux comptes.
- **Source** : SRC-1 § 4.3 (« le choix se fait par ordre de précision — l'en-tête de la mission, puis `nunki.yaml`, puis le `default:` de l'index ; et quand il n'existe qu'un compte, c'est la réponse et non une question ») ; périmètre 9. *Proposition IA* : le refus quand aucune règle n'en désigne un. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique : le même cas en cours de mission.
- **Justification** : le décideur dit d'avance quelle mission dépense quel abonnement. Un choix fait par nunki dépenserait une fenêtre qu'il gardait pour autre chose.
- **Priorité** : Should — relâchée, une mission dépense un autre abonnement que prévu : coûteux, mais visible au suivi.
- **Cas d'utilisation** : UC-5

### BR-232 — Un changement de compte vaut au run suivant, sans attendre la fenêtre du premier

- **Statut** : Validé
- **Règle** : Quand le compte désigné pour une mission change, le système doit lancer sur le nouveau compte le premier run qui suit, et laisser le run en cours sur le sien.
- **Critère de conformité** : une mission qui attendait la remise à zéro d'une fenêtre du premier compte repart sans l'attendre, et sans autre geste, si aucune fenêtre du nouveau n'a passé son seuil (BR-98). Le run en cours finit sur le compte qui l'a lancé, et sa consommation est rangée sous ce compte. Le changement ne lève que l'attente d'une fenêtre : l'attente d'un harnais en panne reste entière (BR-97). Il ne consomme ni tentative, ni volet, ni lot de correction, et ne change aucun plafond du cadre (BR-67).
- **Exemples** :
  - BR-232.E1 (nominal) — Étant donné « m1 » qui attend la remise à zéro d'une fenêtre de « perso », quand le décideur nomme « pro » dans la configuration du projet, alors le run suivant de « m1 » part sur « pro » avant cette remise à zéro.
  - BR-232.E2 (limite) — Étant donné un run de « m1 » en cours sur « perso », quand le décideur nomme « pro », alors ce run finit sur « perso », sa consommation est rangée sous « perso », et le run suivant part sur « pro ».
  - BR-232.E3 (échec) — Étant donné « m1 » qui attend un harnais en panne, quand le décideur nomme « pro », alors l'attente du harnais ne change pas.
- **Source** : SRC-1 § 4.3 (« basculer une mission d'un compte à l'autre entre deux runs, sans attendre la remise à zéro de la fenêtre du premier » ; « Un run en cours garde le compte qui l'a lancé » ; « La bascule lève l'attente d'une fenêtre, pas celle du harnais ») ; C-2.
- **Justification** : c'est ce que plusieurs abonnements apportent à BO-1 : une fenêtre fermée ne ferme pas la mission.
- **Priorité** : Should — relâchée, la mission attend la remise à zéro, puis repart seule : du temps perdu, mais visible.
- **Cas d'utilisation** : UC-5

### BR-233 — Rien n'est lancé sur un compte qui ne peut pas servir

- **Statut** : Validé
- **Règle** : Si le compte désigné pour un run est absent, n'a pas de jeton lisible, ou authentifie un autre harnais, alors le système ne doit pas lancer le run.
- **Critère de conformité** : le contrôle passe avant qu'un conteneur soit levé. Le refus nomme le compte, la raison et ce qui la lève, sans rien montrer du jeton. Le système n'essaie aucun autre compte à la place. Au démarrage, la mission reste non démarrée (BR-86). En cours de mission, c'est une panne que nunki ne sait pas lever seul, donc un problème majeur, sans tentative consommée, comme une authentification refusée (BR-96, BR-180). Le contrôle du projet le dit aussi (UC-25).
- **Exemples** :
  - BR-233.E1 (nominal) — Étant donné « pro », qui authentifie le harnais du projet et dont le jeton se lit, quand un run part sur « pro », alors il est lancé.
  - BR-233.E2 (échec) — Étant donné « autre », qui authentifie un autre harnais, nommé par le cadre de « m1 », quand le décideur démarre « m1 », alors le démarrage est refusé, nomme « autre » et les deux harnais, et rien n'est levé.
  - BR-233.E3 (limite) — Étant donné « m1 » démarrée, et le compte « pro » retiré depuis, quand le run suivant est dû, alors rien n'est lancé, et c'est un problème majeur qui nomme « pro ».
- **Source** : SRC-1 § 4.3 (« `nunki` refuse avant de lever quoi que ce soit » ; « `nunki check` vérifie que le compte nommé existe, qu'il authentifie bien le harnais du projet ») ; BR-96. *Proposition IA* : le compte qui disparaît en cours de mission.
- **Justification** : un run lancé sur un mauvais compte échouerait là où personne n'est là pour lire l'erreur.
- **Priorité** : Should — relâchée, le run échoue à la connexion, et la mission s'arrête quand même, plus tard (BR-96).
- **Cas d'utilisation** : UC-5, UC-25

### BR-234 — Aucun secret que le décideur confie à nunki n'est montré ni écrit

- **Statut** : Validé
- **Règle** : Le système ne doit ni montrer le jeton d'un compte, le jeton du projet ou un secret du canal de notification, ni l'écrire dans un fichier qu'il produit.
- **Critère de conformité** : aucune sortie du système, aucun journal, aucun état de mission et aucun fichier qu'il produit ne porte un tel secret, même en partie. Le système ne le demande jamais comme une réponse : il dit où le décideur le pose lui-même, hors du dépôt, puis s'il est là et qui peut le lire. La configuration du projet nomme le canal, et non son secret. La liste des comptes se lit sans lire un seul jeton. Le jeton n'est dans aucun dépôt. Un jeton que d'autres que son propriétaire peuvent lire, ou qui est dans le dépôt du projet, est rouge au contrôle, sans que sa valeur soit montrée (UC-25). Ce que doit tenir l'environnement d'un agent relève de la phase 9.
- **Exemples** :
  - BR-234.E1 (nominal) — Étant donné les comptes « perso » et « pro », quand le décideur les liste, alors il lit leur nom, leur harnais et s'ils sont prêts, et aucun jeton.
  - BR-234.E2 (limite) — Étant donné un run de « m1 » que le harnais refuse d'authentifier, quand le système rend l'erreur, alors elle nomme le compte, et aucun jeton n'y paraît.
  - BR-234.E3 (échec) — Étant donné le jeton de « pro » dans un fichier que d'autres peuvent lire, quand le décideur contrôle le projet, alors la ligne de « pro » est rouge, et ne montre pas le jeton.
  - BR-234.E4 (limite) — Étant donné un canal dont l'envoi demande un secret, quand le décideur le déclare, alors le système dit où poser ce secret, et la configuration du projet ne le porte pas.
- **Source** : SRC-1 § 4.3 (« le jeton n'est écrit dans aucun fichier que `nunki` produit » ; les jetons « dans des fichiers à part, un par compte, pour que l'index se lise sans lire les secrets » ; « son fichier est hors du dépôt et […] n'est pas lisible par d'autres ») ; C-1. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : le jeton du projet et le secret du canal, à côté du jeton d'un compte.
- **Justification** : un jeton d'abonnement donne le compte entier. Une fois écrit dans un journal ou une transcription, il ne se reprend pas.
- **Priorité** : Must — relâchée, un secret sort sans que rien ne le montre, et le mal ne se rattrape pas.
- **Cas d'utilisation** : UC-1, UC-5, UC-25

### BR-289 — Un geste réservé au décideur demande son nom déclaré

- **Statut** : Validé
- **Règle** : Si le nom de celui qui demande un geste réservé au décideur n'est pas le nom du décideur déclaré pour le projet, alors le système doit refuser le geste.
- **Critère de conformité** : le nom du décideur se déclare à la préparation du projet (UC-1). Il est gardé dans le home, hors du dépôt et hors de portée des agents. Le système peut proposer le nom sous lequel il connaît celui qui prépare ; il ne garde que ce qui a été confirmé. Les gestes réservés sont ceux que les autres règles donnent au décideur seul : valider la spécification (BR-239), valider un cadre en démarrant une mission (BR-68), déclarer les règles d'avance et la livraison (BR-235), déclarer ou changer un compte (BR-231) ou le canal de notification (BR-213), approuver des services ou en retirer l'approbation (BR-77, BR-87), en déclarer un partagé (BR-117), ordonner un push (BR-157), recadrer, sauf ce que BR-286 laisse à l'arbitre humain, couper le moniteur ou lever la coupure (BR-118), rejouer une preuve (BR-262), déclarer un faux positif de secret, sauf ce que BR-278 laisse à l'arbitre humain, déclarer une dépendance à conserver (BR-278), accepter le risque d'un avis de vulnérabilité (BR-296), archiver une mission (BR-265), forcer la perte d'un slot (BR-13, BR-55, BR-228), mettre de côté un état illisible (BR-295), rafraîchir les fragments (BR-7), mesurer la dette de mutation (BR-271) et changer le nom du décideur (BR-290). Si une autre règle réserve un geste de plus, il en est aussi. Préparer le dépôt ne demande pas ce nom, puisque c'est là qu'il se déclare : le canal et les comptes déclarés avec lui valent. Suivre, contrôler et construire l'environnement ne le demandent pas non plus : ils ne décident de rien. Laisser ou retirer une consigne non plus : la session HQ le fait d'elle-même, et la consigne porte son auteur (BR-129, BR-226). Le nom de celui qui demande vient des mêmes sources que celui de qui cadre (BR-64). La session HQ fait le geste sur l'ordre du décideur, et à son nom. Le refus nomme le geste, le décideur déclaré, et ne change rien. Sans nom déclaré, chaque geste réservé est refusé, et le refus dit comment le déclarer. Le système ne prend jamais un autre nom à sa place, pas même celui de qui cadre. Un nom déclaré qui ne se lit pas fait refuser aussi, avec sa propre raison : il se répare hors de nunki (BR-290). Une mission déjà démarrée continue : seul le geste réservé qu'elle demanderait attend.
- **Exemples** :
  - BR-289.E1 (nominal) — Étant donné « Arnaud », décideur déclaré, quand il ordonne le push de « m1 », alors le contrôle du nom passe, et l'ordre est gardé à son nom.
  - BR-289.E2 (échec) — Étant donné « Arnaud », décideur déclaré, quand « Lea » ordonne le push de « m1 », alors le push est refusé, dit qu'il revient à « Arnaud », et rien n'est envoyé.
  - BR-289.E3 (limite) — Étant donné un projet préparé sans nom de décideur, quand « Arnaud » démarre « m1 », alors le démarrage est refusé, dit comment déclarer ce nom, et « m1 » reste non démarrée.
  - BR-289.E4 (échec) — Étant donné « Arnaud », décideur déclaré, et « m1 » dont la livraison a fini à la pull request, quand « Lea » archive « m1 », alors l'archivage est refusé, dit qu'il revient à « Arnaud », et le slot de « m1 » reste.
- **Source** : décideur, 2026-12-22, Q2.62 a (« le nom déclaré à la préparation du projet (UC-1), gardé hors du dépôt »). H-14 tient toujours : l'identité est celle que la personne déclare elle-même. *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la liste des gestes, le nom absent, et le nom qui ne se lit pas. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique : la liste couvre chaque geste que les autres règles donnent au décideur seul, et dit ce qui reste libre. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot P (2026-12-22), d’après la seconde relecture critique : la consigne, qui n'est pas réservée. *Révisée le 2026-12-23* (décideur, Q2.94 a) : les gestes d'un plan sont retirés.
- **Justification** : des gestes sont réservés au décideur. Sans son nom, le système ne sait ni à qui les réserver, ni qui dire attendu (BR-121).
- **Priorité** : Must — relâchée, un autre que le décideur pousserait ou accepterait un risque à sa place : irrattrapable une fois publié.
- **Cas d'utilisation** : UC-1, UC-5, UC-6, UC-8, UC-9, UC-10, UC-11, UC-12, UC-21, UC-22, UC-24, UC-26, UC-28

### BR-290 — Le nom du décideur ne change que sur son ordre

- **Statut** : Validé
- **Règle** : Quand un nom de décideur est déjà déclaré, le système ne doit le remplacer que sur l'ordre du décideur qu'il nomme.
- **Critère de conformité** : l'ancien nom, le nouveau et la date sont écrits au journal du projet. Le changement vaut dès le geste réservé suivant, dans toutes les missions. Ce qui a été fait sous l'ancien nom garde son auteur, et reste valable. L'arbitre humain d'une mission démarrée ne change pas : il est dans son cadre figé, et un recadrage le change (UC-11). Un nom absent se déclare en refaisant le geste de la préparation qui le déclare (UC-1, 1g) ; ce geste n'est possible que si aucun nom n'est déclaré. Le journal du projet garde alors le nom, qui l'a déclaré et quand ; ce nom reste celui que la personne se donne (H-14). Un nom qui ne se lit pas n'est pas un nom absent : le geste est refusé, et le nom se répare hors de nunki. Un changement interrompu est fait en entier ou pas du tout.
- **Exemples** :
  - BR-290.E1 (nominal) — Étant donné « Arnaud », décideur déclaré, quand il déclare « Lea » à sa place, alors « Lea » est le décideur du projet, et le journal garde les deux noms et la date.
  - BR-290.E2 (échec) — Étant donné « Arnaud », décideur déclaré, quand « Lea » se déclare décideur du projet, alors c'est refusé, et le nom ne change pas.
  - BR-290.E3 (limite) — Étant donné des services approuvés par « Arnaud », puis « Lea » déclarée décideur, quand « m1 » lève ces services, alors l'approbation tient, au nom d'« Arnaud ».
  - BR-290.E4 (nominal) — Étant donné un projet préparé sans nom de décideur, quand « Arnaud » refait le geste qui le déclare, alors « Arnaud » est le décideur, et le journal garde son nom et la date.
  - BR-290.E5 (échec) — Étant donné un nom de décideur déclaré, mais qui ne se lit pas, quand « Lea » refait ce geste, alors il est refusé, dit que le nom ne se lit pas, et rien n'est remplacé.
- **Source** : *Proposition IA* de l'analyste métier, lot L (2026-12-22), d'après Q2.62 a (décideur, 2026-12-22). H-14. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique : le geste ne se refait que sans nom déclaré, et laisse une trace.
- **Justification** : un nom qui changerait sans trace ferait douter de tout ce que le décideur a approuvé.
- **Priorité** : Must — relâchée, les gestes réservés passeraient à un autre sans que le décideur l'ait voulu, ni que rien le montre.
- **Cas d'utilisation** : UC-1

### Exigences d'interaction

### IR-1 — Comprendre un refus, et savoir le lever

- **Statut** : Validé
- **Exigence** : Quand le système refuse un geste, l'utilisateur doit pouvoir savoir, du refus seul, ce qui l'empêche et ce qui le lèverait.
- **Critère de conformité** : le refus dit quatre choses : le geste refusé, sa raison, si quelque chose a changé, et ce qui le lève. Il dit si lever le refus demande de corriger, de décider ou seulement d'attendre, et à qui cela revient. Quand plusieurs raisons sont déjà connues, il les dit toutes : l'utilisateur ne les découvre pas une à une. Quand le système n'a pas pu tout regarder, il dit ce qu'il n'a pas regardé. L'utilisateur n'a besoin ni d'un journal, ni de sa mémoire, ni d'une source extérieure.
- **Exemples** :
  - IR-1.E1 (nominal) — Étant donné un projet sans canal de notification, et « m1 » dont le rendu des services n'est pas approuvé, quand le décideur démarre « m1 », alors le refus dit les deux raisons, ce qui lève chacune, et que « m1 » reste non démarrée.
  - IR-1.E2 (limite) — Étant donné une vérification qui tient le slot de « m1 », quand le décideur ordonne de pousser « m1 », alors le refus nomme ce geste, et dit que ce refus-là se lève en attendant sa fin, sans rien corriger.
  - IR-1.E3 (échec) — Étant donné un moteur de conteneurs qui ne répond pas, quand le décideur demande la destruction d'un slot, alors le refus dit que le système ne sait pas ce qui tourne, et non que quelque chose tourne.
- **Source** : `01-scoping.md`, « Contexte d'usage » (« le geste suivant que chaque verbe nomme » ; SH-11 n'a que les sorties et la documentation de nunki). S'appuie sur BR-17, BR-19, BR-59, BR-69, BR-75, BR-139, BR-161 et BR-214. *Proposition IA* : toutes les raisons connues en une fois, et la nature de ce qui lève le refus.
- **Justification** : chaque règle dit la raison de son refus. Aucune ne dit ce que vit la personne qui en rencontre plusieurs à la suite, ni la différence entre attendre et corriger. L'assistant IA, lui, rejoue sans fin un geste que seul un humain peut débloquer.
- **Priorité** : Should — relâchée, l'utilisateur perd du temps à chercher, mais le refus se voit.
- **Cas d'utilisation** : UC-1, UC-2, UC-3, UC-5, UC-6, UC-8, UC-9, UC-10, UC-11, UC-12, UC-14, UC-17, UC-18, UC-19, UC-20, UC-21, UC-22, UC-24, UC-26, UC-27, UC-28

### IR-2 — Savoir qu'un geste long avance, et si l'on peut partir

- **Statut** : Validé
- **Exigence** : Tant qu'un geste qu'il a lancé dure, l'utilisateur doit pouvoir savoir ce que le système fait, que ce travail avance encore, et s'il peut partir sans l'arrêter.
- **Critère de conformité** : le système dit chaque étape quand elle commence, et quand elle finit. Le premier signe vient en moins de [seuil à fixer] (OD-47). Une étape qui dure est redite en cours au moins toutes les [seuil à fixer] (OD-47) ; si le système ne sait pas si elle avance, il le dit. Une attente du tour d'un autre geste est dite comme une attente, avec ce qu'elle attend. Dès le début, l'utilisateur sait si le geste s'arrête quand il quitte son terminal. Aucune durée restante n'est annoncée sans une mesure qui la fonde.
- **Exemples** :
  - IR-2.E1 (nominal) — Étant donné la construction de l'environnement d'un projet à deux stacks, quand le décideur la suit, alors il sait quelle chaîne d'outils se construit, et ce qui reste à construire.
  - IR-2.E2 (limite) — Étant donné un démarrage qui attend qu'une autre reconstruction du projet finisse, quand le décideur le suit, alors il lit une attente et sa cause, et non un travail en cours.
  - IR-2.E3 (échec) — Étant donné une étape dont le système ne reçoit plus rien, quand le décideur regarde, alors il lit que le système ne sait pas si elle avance.
- **Source** : guide, phase 2 § 4 (« Doit-il parfois attendre ? ») ; `01-scoping.md`, « Contexte d'usage » (SH-1 est interrompu, SH-2 perd son contexte). S'appuie sur BR-19, BR-223 et BR-299. *Proposition IA* : aucune source ne décrit l'attente d'un geste. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après OD-47 : le renvoi à la décision ouverte.
- **Justification** : un geste muet se confond avec un geste bloqué, et on l'arrête à tort. Le délai avant le premier signe, et le rythme des suivants, ne sont fixés par personne (OD-47).
- **Priorité** : Should — relâchée, un geste sain est arrêté à tort : c'est coûteux, et visible.
- **Cas d'utilisation** : UC-1, UC-2, UC-3, UC-8, UC-10, UC-22, UC-25, UC-26

### IR-3 — Savoir ce qui reste d'un geste interrompu

- **Statut** : Validé
- **Exigence** : Quand un geste a été interrompu, l'utilisateur doit pouvoir savoir ce qui a été fait, ce qui ne l'a pas été, et si le rejouer suffit.
- **Critère de conformité** : quand l'utilisateur interrompt lui-même, le système répond ces trois points avant de rendre la main. Quand rien n'a pu être dit sur le moment, le premier geste qui rencontre la suite de l'interruption les dit. Un geste rejoué distingue ce qu'il trouve déjà fait de ce qu'il fait. L'interruption n'est jamais présentée comme un refus, ni comme un échec du projet.
- **Exemples** :
  - IR-3.E1 (nominal) — Étant donné une construction de l'environnement que le décideur arrête, quand le système rend la main, alors il dit que l'environnement d'avant reste en place, et que rejouer refait la construction.
  - IR-3.E2 (limite) — Étant donné une machine qui s'est éteinte pendant un démarrage, quand le décideur rejoue ce démarrage, alors il apprend ce qui était déjà fait, ce qui vient de l'être, et que « m1 » n'a qu'un slot et qu'un codeur.
  - IR-3.E3 (limite) — Étant donné un push interrompu après l'envoi du commit, quand le décideur le rejoue, alors il lit que le commit était déjà sur la forge, et que seule la pull request vient d'être ouverte.
- **Source** : guide, phase 2 § 4 (« Que se passe-t-il si l'acteur abandonne au milieu ? ») ; UC-1 (3b, 5b), UC-2 (2b, 7b), UC-3 (3a), UC-8 (3b), UC-10 (7b), UC-12 (7b), UC-22 (8a), UC-25 (5c). S'appuie sur BR-45, BR-46, BR-61, BR-81, BR-86 et BR-165. *Proposition IA*.
- **Justification** : ces règles garantissent que rien ne reste à moitié. Si la personne ne le sait pas, elle répare à la main ce qui n'est pas cassé, ou n'ose pas rejouer.
- **Priorité** : Should — relâchée, la garantie tient encore, mais l'utilisateur défait un état sain.
- **Cas d'utilisation** : UC-1, UC-2, UC-3, UC-6, UC-7, UC-8, UC-9, UC-10, UC-11, UC-12, UC-20, UC-22, UC-24, UC-25, UC-26, UC-27

### IR-4 — Connaître toute la perte avant de forcer une destruction

- **Statut** : Validé
- **Exigence** : Quand un slot ne peut être détruit qu'en forçant, le décideur doit pouvoir connaître, avant de forcer, tout ce que la destruction fera perdre.
- **Critère de conformité** : une seule lecture donne les commits non rapatriés, le travail non commité, et les données que les services gardent au nom du slot. Elle dit ce qui restera, dont le dossier de la mission, et que la perte ne se défait pas. Elle dit aussi comment garder ce travail. Ce qui n'a pas pu être lu est dit non lu, jamais « rien à perdre ». Le système n'ouvre pour cela aucun dialogue.
- **Exemples** :
  - IR-4.E1 (nominal) — Étant donné le slot de « m1 », qui porte deux commits non rapatriés et un fichier non commité, quand sa destruction est refusée, alors le décideur lit les deux pertes ensemble, et comment garder ce travail.
  - IR-4.E2 (limite) — Étant donné un slot qui porte un commit non rapatrié, et où le service « db » garde des données, quand le décideur lit la perte, alors les données de « db » y sont nommées avec le commit, bien qu'elles seules n'auraient demandé aucun forçage.
  - IR-4.E3 (échec) — Étant donné un slot dont l'arbre ne se lit pas, quand le décideur demande ce que la destruction emporte, alors il lit que la perte n'est pas connue.
- **Source** : décideur, 2026-12-16, Q2.8 b ; 2026-12-17, Q2.16 et Q2.20. S'appuie sur BR-13, BR-50, BR-55, BR-57 et BR-228. *Proposition IA* : une perte entière, connue d'une seule lecture avant le geste. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après BR-228 : le renvoi à la règle.
- **Justification** : les règles refusent pour chaque sorte de travail, et nomment la perte quand le forçage a lieu. Le décideur choisit avant : il lui faut le total à ce moment-là.
- **Priorité** : Must — relâchée, un travail que le décideur ignorait est perdu : c'est irrattrapable.
- **Cas d'utilisation** : UC-2, UC-24

### IR-5 — Savoir d'où vient chaque valeur proposée

- **Statut** : Validé
- **Exigence** : Quand le système propose des valeurs à valider, le décideur doit pouvoir savoir d'où vient chacune.
- **Critère de conformité** : chaque valeur proposée dit son origine : lue dans le dépôt, et où ; reprise de la configuration du projet ; donnée par le décideur ; ou valeur par défaut de nunki. Ce que le système a cherché sans le trouver est dit aussi.
- **Exemples** :
  - IR-5.E1 (nominal) — Étant donné un dépôt qui déclare une stack Rust et une stack Python, quand le système propose la configuration, alors le décideur lit quel fichier a fait proposer chaque stack.
  - IR-5.E2 (limite) — Étant donné un cadrage où le décideur ne demande aucun niveau d'exigence, et une configuration qui n'en dit rien, quand il relit le cadre, alors il lit que le niveau est le plus exigeant par défaut, et non par son choix.
  - IR-5.E3 (échec) — Étant donné un dépôt dont le système ne reconnaît pas la forge, quand il propose la configuration, alors le décideur lit que la forge a été cherchée et non trouvée, et non qu'il n'y en a pas.
- **Source** : UC-1 (étape 2), UC-10 (étape 2). S'appuie sur BR-3, BR-64, BR-67 et BR-68. *Proposition IA* : l'origine de chaque valeur.
- **Justification** : une proposition juste d'apparence est validée sans être lue. Son origine montre où regarder : une valeur lue dans le dépôt et une valeur par défaut n'appellent pas la même attention.
- **Priorité** : Should — relâchée, une valeur fausse est validée ; elle se corrige ensuite dans la configuration ou par un recadrage.
- **Cas d'utilisation** : UC-1, UC-6, UC-7, UC-9, UC-10

### IR-24 — Corriger une réponse sans refaire les autres

- **Statut** : Validé
- **Exigence** : Tant qu'il n'a pas validé, le décideur doit pouvoir corriger une valeur proposée ou une réponse donnée, sans refaire les autres.
- **Critère de conformité** : corriger une valeur garde les autres. Si la correction en change une autre, le système dit laquelle. Une réponse qui ne se lit pas est redemandée avec ce qui n'a pas été compris et ce qui est accepté. Avant de valider, le décideur peut relire l'ensemble, corrections comprises.
- **Exemples** :
  - IR-24.E1 (nominal) — Étant donné une configuration proposée avec deux stacks, quand le décideur corrige le répertoire de la seconde, alors la première reste telle quelle, et il relit l'ensemble avant de confirmer.
  - IR-24.E2 (limite) — Étant donné la dernière question de la préparation, quand le décideur s'aperçoit que sa première réponse est fausse, alors il la corrige avant de confirmer, sans recommencer.
  - IR-24.E3 (échec) — Étant donné une réponse que le système ne lit pas, quand il la redemande, alors il dit ce qu'il accepte, et les réponses déjà données restent.
- **Source** : UC-1 (étape 3, extension 3a), UC-10 (étape 3) ; guide, phase 2 § 4 (« Quelles erreurs de saisie ou de manipulation sont probables »). S'appuie sur BR-3 et BR-68. *Proposition IA* : le retour sur une réponse déjà donnée.
- **Justification** : rien n'est écrit avant la confirmation (BR-3) : c'est le moment où une erreur ne coûte rien. S'il faut tout refaire pour une faute, on valide avec la faute.
- **Priorité** : Should — relâchée, le décideur recommence, ou corrige ensuite la configuration à la main.
- **Cas d'utilisation** : UC-1, UC-6, UC-9, UC-10, UC-11

### IR-6 — Savoir ce qui manque encore avant de pouvoir démarrer une mission

- **Statut** : Validé
- **Exigence** : Quand un geste de préparation réussit, le décideur doit pouvoir savoir ce qui empêche encore de démarrer une mission.
- **Critère de conformité** : un geste réussi ne se lit jamais comme « tout est prêt » quand le système sait qu'un démarrage serait refusé. Chaque manque connu est dit, avec le geste qui le lève. Ce que le geste n'a pas regardé est dit non regardé, avec la manière de le contrôler. Un manque qui n'empêche pas de démarrer, mais arrêtera la livraison plus tard, est dit à part.
- **Exemples** :
  - IR-6.E1 (nominal) — Étant donné un dépôt qui vient d'être préparé, sans canal de notification ni jeton du projet, quand le décideur lit le résumé, alors il sait qu'aucune mission ne démarrera sans canal, et que rien ne partira vers la forge sans jeton.
  - IR-6.E2 (limite) — Étant donné une construction finie en succès, avec une version requise non épinglée, quand le décideur lit le résultat, alors il sait que l'environnement est construit et que tout lancement sera refusé.
  - IR-6.E3 (limite) — Étant donné une préparation qui n'a pas interrogé la forge, quand le décideur lit le résumé, alors la protection des branches y est dite non regardée, et non en règle.
- **Source** : UC-3 (2d : « finit en succès » alors que les lancements refusent) ; `01-scoping.md`, « Contexte d'usage » (SH-11). S'appuie sur BR-23, BR-36, BR-59, BR-75, BR-214 et BR-289. *Proposition IA* : la vue d'ensemble de ce qui manque.
- **Justification** : chaque condition est refusée au démarrage, là où elle est due. Un développeur extérieur les découvrirait alors une par une, au moment où il veut lancer sa première mission.
- **Priorité** : Should — relâchée, le démarrage refuse encore : c'est un détour, et il se voit.
- **Cas d'utilisation** : UC-1, UC-3, UC-6, UC-8, UC-9, UC-12, UC-25

### IR-7 — Lire le même sens sans couleur, sans symbole et sans souris

- **Statut** : Validé
- **Exigence** : L'utilisateur doit pouvoir tirer de chaque réponse le même sens et faire chaque geste, qu'il lise à l'écran, écoute un lecteur d'écran ou relise une sortie redirigée.
- **Critère de conformité** : chaque état, chaque gravité et chaque issue est dit par un mot ; ni une couleur, ni un symbole, ni une disposition ne porte seul un sens. Lue mot à mot, dans l'ordre, une réponse garde son sens : chaque valeur est rattachée à ce qu'elle qualifie. Une sortie redirigée ne perd aucun fait, et garde l'état final de chaque étape. Tout geste se fait au clavier. Une progression ne fait pas relire à un lecteur d'écran ce qui n'a pas changé.
- **Exemples** :
  - IR-7.E1 (nominal) — Étant donné un contrôle qui rend une ligne rouge, une ambre et une non vérifiée, quand un lecteur d'écran le lit, alors chaque ligne dit son état en un mot, avec ce qu'elle contrôle.
  - IR-7.E2 (limite) — Étant donné une construction dont la sortie est redirigée vers un fichier, quand l'utilisateur relit ce fichier, alors il y trouve chaque étape et son issue, comme à l'écran.
  - IR-7.E3 (échec) — Étant donné un terminal qui ne rend aucune couleur, quand le décideur suit une mission dont l'état est inconnu, alors il lit « inconnu », et rien ne laisse croire qu'elle va bien.
- **Source** : `01-scoping.md`, « Contexte d'usage » (la ligne de commande et les fichiers sont l'interface ; l'assistant IA lit les sorties). *Proposition IA* : aucune source ne parle d'accessibilité.
- **Justification** : un sens porté par la seule couleur disparaît pour une personne qui ne la perçoit pas, et pour l'assistant IA, qui ne lit que le texte. Aucun des deux ne sait alors qu'il lui manque quelque chose.
- **Priorité** : Must — relâchée, un rouge ou un inconnu se lit comme un état sain : l'erreur est silencieuse.
- **Cas d'utilisation** : UC-1, UC-2, UC-3, UC-8, UC-10, UC-12, UC-14, UC-15, UC-16, UC-17, UC-18, UC-19, UC-20, UC-21, UC-22, UC-23, UC-24, UC-25, UC-26, UC-27, UC-28

### IR-8 — Connaître l'issue d'un geste sans interpréter une phrase

- **Statut** : Validé
- **Exigence** : Quand un geste finit, l'assistant IA doit pouvoir en établir l'issue de façon sûre, sans interpréter le texte destiné à l'humain.
- **Critère de conformité** : les issues qui n'appellent pas la même suite se distinguent sans lire une phrase : fait ; refusé, et rien n'a changé ; échoué ; fait en partie ; inconnu ou incomplet ; interrompu. Une même issue se reconnaît de la même manière d'un geste à l'autre. Elle dit toujours la même chose que le texte. Une phrase reformulée d'une version à l'autre ne change pas l'issue.
- **Exemples** :
  - IR-8.E1 (nominal) — Étant donné une vérification que la session HQ demande pendant qu'une autre tient le slot, quand le système la refuse, alors l'assistant établit un refus, et non un échec de la mission.
  - IR-8.E2 (limite) — Étant donné un push dont la pull request n'a pas pu être ouverte, quand le geste finit, alors l'assistant établit que l'envoi est fait et qu'un reste est à faire : ni un succès complet, ni un échec.
  - IR-8.E3 (échec) — Étant donné une spécification dont un fichier ne se lit pas, quand la validation finit, alors l'assistant établit « non validée », distinct de « invalide ».
- **Source** : `01-scoping.md`, « Contexte d'usage » (« les codes de sortie » ; SH-2). S'appuie sur BR-51, BR-61, BR-124 et BR-165, qui le font chacune pour un geste. *Proposition IA* : le même besoin pour tous les gestes.
- **Justification** : l'assistant enchaîne les gestes sur leur issue. S'il doit la deviner dans une phrase, il annonce au décideur un succès qui n'en est pas un.
- **Priorité** : Must — relâchée, un « inconnu » ou un « fait en partie » est rapporté comme un succès : l'erreur est silencieuse.
- **Cas d'utilisation** : UC-1, UC-2, UC-3, UC-8, UC-10, UC-11, UC-12, UC-14, UC-15, UC-17, UC-18, UC-19, UC-20, UC-21, UC-22, UC-24, UC-25, UC-26, UC-27, UC-28

### IR-9 — Faire chaque geste sans que personne réponde à une question

- **Statut** : Validé
- **Exigence** : Quand personne ne peut répondre à une question, l'utilisateur doit pouvoir faire le même geste en donnant d'avance tout ce qu'il demande, sauf l'accord de changer un fichier qui existe dans le dépôt.
- **Critère de conformité** : pour chaque question qu'un geste peut poser, l'utilisateur sait d'avance comment y répondre. Sans personne pour répondre, le geste n'attend jamais. S'il lui manque une réponse dont il ne peut pas se passer, il s'arrête sans rien changer, et nomme chaque réponse manquante. S'il continue sans une réponse, il dit laquelle, et ce qu'il a retenu à la place. Une réponse qui engage un humain n'est jamais supposée. Une décision qui porte sur une chose montrée nomme ce qui a été montré : répondre d'avance n'approuve jamais ce que personne n'a vu. L'accord de changer un fichier qui existe dans le dépôt ne se donne jamais d'avance (C-11) : le geste finit sans y toucher, montre le changement exact, et nomme le geste qui l'accepte ensuite.
- **Exemples** :
  - IR-9.E1 (nominal) — Étant donné la session HQ qui prépare un dépôt sur l'ordre du décideur, avec toutes les réponses données d'avance, quand elle fait le geste, alors aucune question n'est posée, et le résumé dit les réponses retenues et, s'il y en a, le changement d'un fichier existant qui attend l'accord du décideur.
  - IR-9.E2 (limite) — Étant donné le même geste, avec un fichier des fins de ligne qui ne les fixe pas, et un oui donné d'avance, quand il finit, alors ce fichier n'a pas changé, et le résumé dit que ce choix reste à faire.
  - IR-9.E3 (échec) — Étant donné une approbation de services demandée sans que le système sache nommer l'humain, quand la session HQ la demande, alors le geste s'arrête, et dit ce qui manque, sans attendre.
- **Source** : UC-1 (2a, 2b) ; `01-scoping.md`, « Contexte d'usage » (SH-2). S'appuie sur BR-1, BR-44, BR-74, BR-88, BR-139, BR-146 et BR-157. *Proposition IA* : le même besoin pour tous ces gestes. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après C-11 et BR-1 : l'exigence est restreinte, et C-11 reste telle quelle.
- **Justification** : l'assistant IA ne voit pas toujours qu'une question attend. Un geste qui l'attend paraît travailler, alors qu'il ne finira jamais.
- **Priorité** : Should — relâchée, un geste reste suspendu : c'est coûteux, et visible au bout d'un temps.
- **Cas d'utilisation** : UC-1, UC-2, UC-5, UC-6, UC-10, UC-11, UC-12, UC-17, UC-18, UC-19, UC-20, UC-21, UC-22, UC-24, UC-26, UC-27, UC-28

### Critères d'acceptation

Sauf quand un scénario dit autre chose, démarrer une mission y veut dire valider le cadre que le système a montré, inchangé depuis (BR-68).

### AC-1 — Initialiser n'ajoute au dépôt que les fichiers d'amorce absents

- **Statut** : Validé
- **Vérifie** : UC-1, BR-1, BR-2

```gherkin
@AC-1
Scenario: Making a repository orchestrable adds only the absent starter files
  Given a repository that has its own rules file
    And the repository has neither the rules import nor the line-endings file
  When the human makes the repository orchestrable and confirms the proposals
  Then the repository gains the rules import and the line-endings file
    And the rules file is unchanged, byte for byte
    And no other file of the repository is created, changed or removed
    And the project's home holds its configuration, its HQ and one fragment per declared stack
```

### AC-2 — Une initialisation interrompue avant la confirmation n'écrit rien

- **Statut** : Validé
- **Vérifie** : UC-1, BR-3

```gherkin
@AC-2
Scenario: An initialization interrupted before confirmation writes nothing
  Given a repository that has never been made orchestrable
    And the human has answered every question but the last
  When the human interrupts the initialization
  Then the repository is unchanged
    And no home names the repository
```

### AC-3 — Une réponse illisible à chaque reprise arrête l'initialisation sans rien écrire

- **Statut** : Validé
- **Vérifie** : UC-1, BR-3

```gherkin
@AC-3
Scenario: An answer that cannot be read at any asking stops the initialization and writes nothing
  Given a repository that has never been made orchestrable
  When the human gives, at every asking, an answer to the stacks question that cannot be read
  Then the initialization stops, naming the question
    And the repository is unchanged
    And no home names the repository
```

### AC-4 — Une initialisation rejouée garde la configuration du projet

- **Statut** : Validé
- **Vérifie** : UC-1, BR-4

```gherkin
@AC-4
Scenario: Initializing again keeps the configuration and points out an undeclared stack
  Given a project whose configuration declares the stack "rust" only
    And the repository also declares a Next.js application in "frontend"
  When the human makes the repository orchestrable again
  Then no question is asked
    And the project's configuration is unchanged, byte for byte
    And the summary points out the stack "next" in "frontend" as not declared
```

### AC-5 — Une stack inconnue donnée d'avance est refusée sans laisser de home

- **Statut** : Validé
- **Vérifie** : UC-1, BR-5, BR-45

```gherkin
@AC-5
Scenario: A stack nunki does not know, given ahead, is refused and leaves no home
  Given a repository that has never been made orchestrable
  When the human makes it orchestrable with the stack "cobol" given ahead
  Then the preparation is refused, naming "cobol" and the stacks nunki knows
    And no fragment is written for "cobol"
    And no home names the repository
```

### AC-6 — Le rafraîchissement remplace un fichier intact et garde un fichier réécrit

- **Statut** : Validé
- **Vérifie** : UC-1, BR-6, BR-7

```gherkin
@AC-6
Scenario: A refresh replaces an untouched older fragment file and keeps an edited one
  Given a project with no container running
    And its Rust battery script is the text an older nunki shipped, untouched
    And its Rust security script was edited by the project
  When the human asks to refresh the fragments
  Then the battery script carries today's text and is still executable
    And the security script is unchanged, byte for byte
    And today's security script is deposited beside it
```

### AC-7 — Le rafraîchissement est refusé tant qu'un conteneur du projet tourne

- **Statut** : Validé
- **Vérifie** : UC-1, BR-8

```gherkin
@AC-7
Scenario: A refresh is refused while a container of the project runs
  Given a coder's run in progress in the slot "s1"
    And an untouched older fragment file in the project's home
  When the human asks to refresh the fragments
  Then the refresh is refused, saying that a container of the project is running
    And no fragment file is changed
```

### AC-8 — Un moteur muet fait refuser le rafraîchissement

- **Statut** : Validé
- **Vérifie** : UC-1, BR-19

```gherkin
@AC-8
Scenario: A refresh is refused when the engine cannot say what is running
  Given the container engine does not say which containers of the project are running
    And an untouched older fragment file in the project's home
  When the human asks to refresh the fragments
  Then the refresh is refused, saying that the engine did not answer
    And no fragment file is changed
```

### AC-528 — La préparation dit ce qui manque, sans montrer aucun secret

- **Statut** : Validé
- **Vérifie** : UC-1, BR-214, BR-234

```gherkin
@AC-528
Scenario: The preparation says what is still missing and never shows a secret
  Given a repository prepared without a notification channel
    And a project token in place, readable by its owner alone
    And no account declared
  When the decider reads the summary
  Then it says that no mission can start without a channel, and how to declare one
    And it says that no account is declared, and where to put its token
    And it says that the project token is in place, without showing any part of it
```

### AC-9 — Un home ne quitte pas un dépôt encore présent

- **Statut** : Validé
- **Vérifie** : UC-1, BR-10

```gherkin
@AC-9
Scenario: A project's home is not moved away from a repository that is still there
  Given a project whose home names the repository at "/a/api"
    And a repository is still at "/a/api"
  When the human attaches that home to "/c/api"
  Then the request is refused, naming "/a/api"
    And the home still names "/a/api"
```

### AC-10 — Deux homes qui nomment le même dépôt sont refusés

- **Statut** : Validé
- **Vérifie** : UC-1, BR-9

```gherkin
@AC-10
Scenario: Two homes that name the same repository are refused
  Given two project homes whose configurations both name "/a/api"
  When the human opens the project at "/a/api"
  Then the project is refused, naming both homes
```

### AC-49 — Sur l'accord du décideur, la ligne des fins de ligne est ajoutée en tête

- **Statut** : Validé
- **Vérifie** : UC-1, BR-44, BR-1

```gherkin
@AC-49
Scenario: With the human's agreement, the line that fixes line endings is added at the top of the existing file
  Given a repository whose line-endings file exists and does not fix line endings
  When the human makes the repository orchestrable and agrees to add the line
  Then the line that fixes line endings is the first line of that file
    And the rest of that file is unchanged
    And the summary names the files that will need converting
    And no file is deposited beside it
```

### AC-50 — Sans l'accord du décideur, le fichier des fins de ligne reste tel quel et le refus est noté

- **Statut** : Validé
- **Vérifie** : UC-1, BR-44

```gherkin
@AC-50
Scenario: Without the human's agreement, the existing line-endings file is left as it is and the refusal is recorded
  Given a repository whose line-endings file exists and does not fix line endings
  When the human makes the repository orchestrable and declines to add the line
  Then the line-endings file is unchanged, byte for byte
    And no file is deposited beside it
    And the project's configuration records that the human declined the line
```

### AC-51 — Le décideur voit chaque projet, son identifiant et son dépôt

- **Statut** : Validé
- **Vérifie** : UC-1, BR-43

```gherkin
@AC-51
Scenario: The human sees each project with its identifier and its repository
  Given two homes that name "/a/api" and "/b/web"
    And a third home whose configuration cannot be read
  When the human asks which projects nunki knows
  Then each of the first two is shown with its project's identifier and its repository
    And the third home is shown with the reason it cannot be read
```

### AC-52 — Deux dépôts préparés en même temps sont trouvés tous les deux

- **Statut** : Validé
- **Vérifie** : UC-1, BR-42

```gherkin
@AC-52
Scenario: Two repositories prepared at the same time are both found afterwards
  Given two repositories "/a/api" and "/b/web" that no home names
  When the human prepares both at the same time
  Then the project of "/a/api" is found by its repository
    And the project of "/b/web" is found by its repository
```

### AC-53 — Une préparation interrompue ne laisse pas de fichier à moitié écrit

- **Statut** : Validé
- **Vérifie** : UC-1, BR-46

```gherkin
@AC-53
Scenario: A preparation interrupted while it writes leaves no half-written file
  Given a repository without the rules import
  When the preparation is interrupted while it writes the rules import
  Then the rules import is either absent or whole
```

### AC-11 — Une mission qui démarre reçoit un slot neuf, un clone isolé

- **Statut** : Validé
- **Vérifie** : UC-2, BR-11, BR-47

```gherkin
@AC-11
Scenario: A mission that starts gets a new slot, an isolated clone
  Given an orchestrable project
  When the human starts the mission "m1"
  Then a new slot is created for "m1", beside the repository
    And that slot shares no history file with the repository
    And the list of slots says that this slot serves "m1"
```

### AC-12 — Un nom de slot déjà pris est refusé

- **Statut** : Abandonné (2026-12-17, Q2.7 a : le décideur ne nomme plus de slot ; un slot neuf est créé pour chaque mission)
- **Vérifie** : UC-2

```gherkin
@AC-12
Scenario: A slot name already taken is refused
  Given the slot "s1" in the project
  When the human adds a slot named "s1"
  Then the request is refused, naming "s1"
    And the slot "s1" is unchanged
```

### AC-13 — Une mission vérifiée et non archivée garde son slot

- **Statut** : Validé
- **Vérifie** : UC-2, BR-47

```gherkin
@AC-13
Scenario: A verified mission that is not archived keeps its own slot
  Given the mission "m1" verified and not archived
  When the human lists the slots
  Then the slot of "m1" still exists and serves "m1" only
```

### AC-14 — Un slot qui porte du travail non rapatrié n'est pas remis au propre

- **Statut** : Abandonné (2026-12-17, Q2.7 a : plus de remise au propre ; voir AC-15)
- **Vérifie** : UC-2, BR-13

```gherkin
@AC-14
Scenario: A slot carrying work the repository lacks is not reset
  Given the slot "s1" on the branch "mission/m1"
    And the branch carries 2 commits that the repository does not have
  When the human asks to reset the slot "s1"
  Then the reset is refused, naming the branch "mission/m1" and the 2 commits
    And the tree, the containers and the caches of "s1" are unchanged
```

### AC-15 — Un slot qui porte du travail non rapatrié n'est pas détruit sans forçage

- **Statut** : Validé
- **Vérifie** : UC-2, BR-13

```gherkin
@AC-15
Scenario: A slot carrying work the repository lacks is not destroyed without forcing
  Given the slot of the mission "m1" on the branch "mission/m1"
    And the branch carries 2 commits that the repository does not have
  When the destruction of that slot is asked without forcing
  Then the destruction is refused, naming the branch "mission/m1" and the 2 commits
    And the clone of that slot, its mirror and its caches are still there
```

### AC-16 — Un slot n'est pas remis au propre pendant une campagne

- **Statut** : Abandonné (2026-12-17, Q2.7 a : plus de remise au propre)
- **Vérifie** : UC-2, BR-14

```gherkin
@AC-16
Scenario: A slot is not reset while a mutation campaign runs in it
  Given a mutation campaign in flight in the slot "s1"
  When the human asks to reset the slot "s1"
  Then the reset is refused, saying that a campaign is in flight
    And the tree, the containers and the caches of "s1" are unchanged
```

### AC-17 — Un état illisible arrête la remise au propre

- **Statut** : Abandonné (2026-12-17, Q2.7 a : plus de remise au propre)
- **Vérifie** : UC-2, BR-15

```gherkin
@AC-17
Scenario: A mission state that cannot be read stops the reset
  Given the mission "m2", not archived, whose state cannot be read
    And the slot "s1", where no run is known to be in flight
  When the human asks to reset the slot "s1"
  Then the reset is refused, naming the state of "m2" and the reason
    And it says how to repair or set aside that state
    And the tree, the containers and the caches of "s1" are unchanged
```

### AC-18 — La remise au propre retire les caches du slot et garde son clone

- **Statut** : Abandonné (2026-12-17, Q2.7 a : plus de remise au propre ; voir AC-56)
- **Vérifie** : UC-2, BR-16

```gherkin
@AC-18
Scenario: Resetting a slot removes its caches and keeps its clone and the services' data
  Given the slot "s1" with no run in flight and no work the repository lacks
    And "s1" holds caches for the missions "m1" and "m2"
    And a service of the project keeps its data for "s1"
  When the human resets the slot "s1"
  Then the clone of "s1" is still there
    And the caches of "m1" and "m2" are removed
    And the data of the project's service is kept
```

### AC-19 — Un cache que le moteur refuse de retirer fait échouer la destruction

- **Statut** : Validé
- **Vérifie** : UC-2, BR-49, BR-19

```gherkin
@AC-19
Scenario: A cache the engine refuses to remove makes the destruction fail and is named
  Given the slot of the mission "m1", which carries no work the repository lacks
    And the container engine refuses to remove a cache of that slot
  When the human archives the mission "m1"
  Then the destruction of the slot ends in failure
    And it names that cache with the reason the engine gave
    And it never says that this cache was removed
```

### AC-20 — Un slot n'est pas détruit pendant qu'une vérification le tient

- **Statut** : Validé
- **Vérifie** : UC-2, BR-17

```gherkin
@AC-20
Scenario: A slot is not destroyed while a verification holds it
  Given a verification of the mission "m1" in progress in its slot "s1"
  When the destruction of "s1" is asked
  Then the destruction is refused, naming the verification of "m1"
    And the clone, the mirror and the caches of "s1" are unchanged
```

### AC-21 — Un verrou orphelin se lève seul

- **Statut** : Validé
- **Vérifie** : UC-2, BR-18

```gherkin
@AC-21
Scenario: A lock whose holder is gone is released
  Given the lock of the slot "s1" taken by a verification whose process no longer exists
  When the human runs the verification of the mission "m1" again
  Then the verification takes the lock of "s1"
    And nunki's journal has a line saying the orphan lock was released
```

### AC-54 — Deux missions qui démarrent en même temps ont deux slots

- **Statut** : Validé
- **Vérifie** : UC-2, BR-47

```gherkin
@AC-54
Scenario: Two missions that start at the same time get two different slots
  Given an orchestrable project
  When the human starts the missions "m1" and "m2" at the same time
  Then "m1" and "m2" each have a new slot of their own
    And no agent of one works in the slot of the other
```

### AC-55 — Rien dans un slot neuf ne vient d'une mission précédente

- **Statut** : Validé
- **Vérifie** : UC-2, BR-48

```gherkin
@AC-55
Scenario: Nothing in a new slot comes from an earlier mission
  Given the mission "m1" archived, whose slot held a build cache and a harness state
  When the human starts the mission "m2"
  Then the slot of "m2" holds no cache and no harness state of "m1"
    And its tree is a clone of the repository as it is now
```

### AC-56 — Archiver une mission détruit son slot et garde son dossier

- **Statut** : Validé
- **Vérifie** : UC-2, BR-49

```gherkin
@AC-56
Scenario: Archiving a mission destroys its slot and keeps its folder
  Given the mission "m1", whose slot carries no work the repository lacks
  When the human archives the mission "m1"
  Then the clone of its slot, its mirror and its caches no longer exist
    And the folder of "m1" is still in the HQ
    And the summary says what was destroyed
```

### AC-57 — Une destruction forcée nomme ce qu'elle perd et laisse une ligne au journal

- **Statut** : Validé
- **Vérifie** : UC-2, BR-50

```gherkin
@AC-57
Scenario: A forced destruction names what it loses and leaves a journal line
  Given the slot of the mission "m1" on the branch "mission/m1"
    And the branch carries 2 commits that the repository does not have
    And that loss was shown to the human and has not changed since
  When the human forces the destruction of that slot
  Then the slot no longer exists
    And the system names the branch "mission/m1" and the 2 commits lost
    And the project's journal has a line naming them
```

### AC-60 — Une mission ne démarre pas dans un slot inachevé

- **Statut** : Validé
- **Vérifie** : UC-2, BR-47

```gherkin
@AC-60
Scenario: A mission does not start in a slot whose creation did not finish
  Given the creation of the slot for the mission "m1" was interrupted by the machine going to sleep
  When the human starts the mission "m1" again
  Then no agent of "m1" works in the unfinished slot
    And "m1" starts in a whole new slot
```

### AC-61 — Un moteur muet fait refuser la destruction d'un slot

- **Statut** : Validé
- **Vérifie** : UC-2, BR-19

```gherkin
@AC-61
Scenario: A slot is not destroyed when the engine does not answer
  Given the slot of the mission "m1", which carries no work the repository lacks
    And the container engine does not answer
  When the human archives the mission "m1"
  Then the destruction of the slot is refused, saying that the engine did not answer
    And the clone of that slot, its mirror and its caches are still there
```

### AC-62 — Une destruction interrompue se termine quand on la rejoue

- **Statut** : Validé
- **Vérifie** : UC-2, BR-49

```gherkin
@AC-62
Scenario: An interrupted destruction finishes when it is replayed
  Given the destruction of the slot of the mission "m1" was interrupted by the machine going to sleep
  When the human replays that destruction
  Then the clone of that slot, its mirror and its caches no longer exist
    And the folder of "m1" is still in the HQ
```

### AC-64 — Un slot détruit pendant qu'un contrôle le sonde ne laisse aucune sonde

- **Statut** : Validé
- **Vérifie** : UC-2, UC-25, BR-53, BR-51

```gherkin
@AC-64
Scenario: A slot destroyed while a check probes it leaves no probe behind
  Given a check of the project probing the slot of the mission "m1"
  When the mission "m1" is archived and its slot is destroyed
  Then no probe raised for that slot remains
    And the check reports its probe lines as not verified this time
```

### AC-68 — Un slot qui porte du travail non commité n'est pas détruit sans forçage

- **Statut** : Validé
- **Vérifie** : UC-2, BR-55

```gherkin
@AC-68
Scenario: A slot carrying uncommitted work is not destroyed without forcing
  Given the slot of the mission "m1" whose tree carries 3 changed files that are not committed
  When the destruction of that slot is asked without forcing
  Then the destruction is refused, naming the 3 files
    And the clone of that slot, its mirror and its caches are still there
```

### AC-69 — Une destruction forcée nomme les fichiers non commités perdus

- **Statut** : Validé
- **Vérifie** : UC-2, BR-50

```gherkin
@AC-69
Scenario: A forced destruction names the uncommitted files it loses and leaves a journal line
  Given the slot of the mission "m1" whose tree carries 3 changed files that are not committed
    And that loss was shown to the human and has not changed since
  When the human forces the destruction of that slot
  Then the slot no longer exists
    And the system names the 3 files lost
    And the project's journal has a line naming them
```

### AC-72 — Un slot dont un service garde des données à son nom est détruit avec elles, sans forçage

- **Statut** : Validé
- **Vérifie** : UC-2, BR-57, BR-49

```gherkin
@AC-72
Scenario: A slot is destroyed with the data a service kept under its name, without forcing
  Given a project service "db" that keeps data under the name of the slot of the mission "m1"
    And the slot of "m1" carries no unfetched commit and no uncommitted work
  When the human archives the mission "m1" without forcing
  Then the slot and the data of "db" kept under its name no longer exist
    And the system names the data destroyed
    And a slot created later under the same name finds none of that data
```

### AC-73 — Une destruction refusée pour du travail non commité garde les données d'un service

- **Statut** : Validé
- **Vérifie** : UC-2, BR-57, BR-55

```gherkin
@AC-73
Scenario: A destruction refused for uncommitted work keeps the data of a service
  Given a project service "db" that keeps data under the name of the slot of the mission "m1"
    And the work tree of that slot carries 3 uncommitted files
  When the destruction of that slot is asked without forcing
  Then the destruction is refused, naming the 3 files
    And the data of "db" kept under the slot's name are still there
```

### AC-22 — L'environnement porte la version que le dépôt épingle

- **Statut** : Validé
- **Vérifie** : UC-3, BR-20

```gherkin
@AC-22
Scenario: The environment carries the version the repository pins
  Given a Rust project whose fragment defaults to the channel "stable"
    And the repository pins the toolchain version "1.89.0"
  When the human builds the project's environment
  Then the environment carries the toolchain version "1.89.0"
    And the report says that "1.89.0" was pinned, and from which file of the repository
```

### AC-23 — Un intervalle n'est pas une version

- **Statut** : Validé
- **Vérifie** : UC-3, BR-21

```gherkin
@AC-23
Scenario: A range is not a version, and the next source is tried
  Given a Next.js project whose first source for the Node version gives ">=20"
    And its second source for the Node version gives "22"
  When the human builds the project's environment
  Then the environment carries the Node version "22"
    And the report says why the first source gave nothing
```

### AC-24 — Une source qui mène hors de l'arbre ne donne rien

- **Statut** : Validé
- **Vérifie** : UC-3, BR-26

```gherkin
@AC-24
Scenario: A version source that leads outside the tree gives nothing
  Given a Node version source of the repository that leads to a file outside the tree
    And the next source gives "22"
  When the human builds the project's environment
  Then the environment carries the Node version "22"
    And the report names the first source as leading outside the tree
    And it never names the file that source leads to
```

### AC-25 — Une source de plus de 64 Mio ne donne rien

- **Statut** : Validé
- **Vérifie** : UC-3, BR-27

```gherkin
@AC-25
Scenario: A version source over 64 MiB gives nothing
  Given a regular version source of 64 MiB and one byte
    And the next source gives an exact version
  When the human builds the project's environment
  Then the report says that the first source is too large and gave nothing
    And the environment carries the version of the next source
```

### AC-26 — Une version requise qui nomme un canal ne permet aucun lancement

- **Statut** : Validé
- **Vérifie** : UC-3, BR-22, BR-23

```gherkin
@AC-26
Scenario: A required version that names a moving channel stops the launch
  Given a Rust project whose toolchain version is required
    And the only source of the repository gives the channel "stable"
  When the human starts the mission "m1"
  Then the launch is refused
    And the refusal says that "stable" is a channel that moves
    And it says where to pin an exact version
```

### AC-27 — Une version requise non épinglée laisse la reconstruction réussir

- **Statut** : Validé
- **Vérifie** : UC-3, BR-23

```gherkin
@AC-27
Scenario: A required version left unpinned lets the build succeed and says it as an error
  Given a Python project whose Python version is required
    And no source of the repository gives an exact Python version
  When the human builds the project's environment
  Then the build ends in success
    And the report names the Python version as an error
    And it says that every launch refuses until that version is pinned
```

### AC-28 — Un fragment qui ne dit pas ses versions requises bloque tout lancement

- **Statut** : Validé
- **Vérifie** : UC-3, BR-23

```gherkin
@AC-28
Scenario: A fragment that does not say which versions it requires stops every launch
  Given a stack whose fragment predates the rule and does not say which versions it requires
  When the human starts the mission "m1"
  Then the launch is refused, naming the procedure to follow
    And no agent container is started for "m1"
```

### AC-29 — Une version que la description de l'environnement ne déclare pas est refusée

- **Statut** : Validé
- **Vérifie** : UC-3, BR-28

```gherkin
@AC-29
Scenario: A version the environment description does not declare is refused
  Given a fragment that reads a version its environment description does not declare
  When the human builds the project's environment
  Then the build is refused, naming that version and the procedure to follow
    And nothing is built
```

### AC-30 — Une version lue par deux stacks est refusée

- **Statut** : Validé
- **Vérifie** : UC-3, BR-31

```gherkin
@AC-30
Scenario: A version read by two stacks is refused
  Given two stacks of the project that both read the Node version
  When the human builds the project's environment
  Then the build is refused, naming the Node version and the two stacks
    And nothing is built
```

### AC-31 — Un environnement qui ne porte pas ce que la branche épingle est reconstruit avant le lancement

- **Statut** : Validé
- **Vérifie** : UC-3, UC-14, BR-24, BR-223

```gherkin
@AC-31
Scenario: An environment that does not carry what the mission's branch pins is rebuilt by nunki before the launch
  Given an environment built with the toolchain version "1.89.0"
    And the branch of the mission "m1" in the slot "s1" pins "1.90.0"
  When the verification comes to the next run of "m1"
  Then no agent is launched on the version "1.89.0"
    And nunki rebuilds the environment for "s1" with the version "1.90.0"
    And the agent is launched on the rebuilt environment
    And no human is awaited
```

### AC-32 — Un autre slot dont la branche épingle autrement fait reconstruire à son lancement

- **Statut** : Validé
- **Vérifie** : UC-3, BR-24, BR-223, BR-299, BR-303

```gherkin
@AC-32
Scenario: Another slot whose branch pins otherwise gets the environment rebuilt at its next launch
  Given the environment rebuilt for the slot "s1", whose branch pins "1.90.0"
    And the branch of the mission "m2" in the slot "s2" pins "1.89.0"
    And no environment kept for "1.89.0"
    And an agent of "m1" already launched on "1.90.0"
  When the verification comes to the next run of "m2"
  Then nunki rebuilds the environment with "1.89.0", then launches the agent of "m2"
    And the agent of "m1" keeps the environment it started on
    And the status of "m2" says that its environment was rebuilt, and why
```

### AC-33 — Un environnement dont la description a changé est reconstruit avant tout lancement

- **Statut** : Validé
- **Vérifie** : UC-3, BR-29, BR-223

```gherkin
@AC-33
Scenario: No agent is launched on an environment whose description changed since the build
  Given an environment built from an earlier description
    And the fragments were refreshed after the build
  When the human starts the mission "m1"
  Then no agent is launched on that environment
    And nunki rebuilds it from the present description, then launches the agent
```

### AC-34 — La reconstruction pour un slot est refusée sous un conteneur qui écrit son arbre

- **Statut** : Validé
- **Vérifie** : UC-3, BR-25

```gherkin
@AC-34
Scenario: The environment is not rebuilt for a slot while a container writes its tree
  Given a container left up in the slot "s1" by a finished run of the mission "m1"
    And that container writes the tree of "s1"
  When the human rebuilds the environment for the slot "s1"
  Then the rebuild is refused, naming the container, the slot "s1" and the mission "m1"
    And it says how to stop that container
    And nothing is built
```

### AC-35 — La reconstruction pour un slot est refusée pendant qu'une vérification le tient

- **Statut** : Validé
- **Vérifie** : UC-3, BR-17

```gherkin
@AC-35
Scenario: The environment is not rebuilt for a slot while a verification holds it
  Given a verification of the mission "m1" in progress in the slot "s1"
  When the human rebuilds the environment for the slot "s1"
  Then the rebuild is refused, naming the verification of "m1"
    And nothing is built
```

### AC-36 — Un moteur muet fait refuser la reconstruction

- **Statut** : Validé
- **Vérifie** : UC-3, BR-19

```gherkin
@AC-36
Scenario: An engine that does not answer is never read as no container
  Given the container engine does not answer
  When the human rebuilds the environment for the slot "s1"
  Then the rebuild is refused, saying that the engine did not answer
    And nothing is built
```

### AC-394 — Une reconstruction que nunki ne sait pas faire aboutir est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-3, UC-14, BR-301, BR-180

```gherkin
@AC-394
Scenario: A rebuild nunki cannot bring to its end is a major problem that spends nothing
  Given the mission "m1" started, whose next run needs the environment rebuilt
    And a rebuild that fails at every try up to its bound
  When the last try fails
  Then "m1" is handed back to the human arbiter on a major problem that names the rebuild and its reason
    And no agent is launched
    And no attempt and no volet is consumed
```

### AC-395 — Une reconstruction interrompue est refaite, sans agent lancé entre-temps

- **Statut** : Validé
- **Vérifie** : UC-3, UC-14, BR-302

```gherkin
@AC-395
Scenario: A rebuild launched by nunki and interrupted is done again by the next verification
  Given a rebuild that nunki launched for "m1", interrupted by the machine going to sleep
  When the verification of "m1" resumes
  Then the environment from before the rebuild was left whole
    And no agent was launched on another version than the branch of "m1" pins
    And the rebuild is done again, then the agent is launched
    And no attempt is consumed
```

### AC-396 — Deux lancements qui demandent une reconstruction passent l'un après l'autre

- **Statut** : Validé
- **Vérifie** : UC-3, BR-299

```gherkin
@AC-396
Scenario: Two launches that need different environments rebuild one after the other
  Given the missions "m1" and "m2" of one project, whose branches pin different versions
    And no environment kept for either set of versions
    And the next run of each due at the same time
  When their monitors verify them at the same time
  Then only one rebuild runs at a time
    And no other rebuild comes between a rebuild and the launch it serves
    And each agent starts on the version its own branch pins
```

### AC-397 — Le conteneur du run fini n'empêche pas nunki de reconstruire

- **Statut** : Validé
- **Vérifie** : UC-3, BR-300, BR-25

```gherkin
@AC-397
Scenario: The container left up by the finished run is stopped before nunki rebuilds
  Given the container of the finished run of "m1" left up in the slot "s1"
    And the next run of "m1" that needs the environment rebuilt for "s1"
  When nunki rebuilds the environment
  Then that container is stopped before the tree of "s1" is read
    And the rebuild takes place
```

### AC-398 — Une version requise désépinglée en cours de mission est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-3, UC-14, BR-23, BR-180

```gherkin
@AC-398
Scenario: A required version left unpinned during a mission is a major problem, and nothing is guessed
  Given the mission "m1" started
    And a commit of its coder that leaves a required version without an exact version
  When the verification comes to the next run of "m1"
  Then no agent is launched and nothing is rebuilt
    And "m1" is handed back to the human arbiter on a major problem that names the version and where to pin it
    And no attempt and no volet is consumed
```

### AC-399 — Une reconstruction refusée laisse la mission non démarrée

- **Statut** : Validé
- **Vérifie** : UC-10, UC-3, BR-301, BR-86

```gherkin
@AC-399
Scenario: A rebuild refused at the start of a mission leaves the mission not started
  Given the mission "m1" not started, whose start needs the environment rebuilt
    And a rebuild that is refused
  When the decider starts "m1"
  Then the start is refused with the reason
    And "m1" is not started
```

### AC-432 — Un forçage est refusé quand la perte a grandi

- **Statut** : Validé
- **Vérifie** : UC-2, BR-228, BR-13

```gherkin
@AC-432
Scenario: Forcing a destruction is refused when the loss has grown since it was shown
  Given the slot of the mission "m1", whose 2 commits missing from the repository were shown to the human
    And a third commit made in that slot since
  When the human forces the destruction of that slot
  Then the destruction is refused, showing the 3 commits
    And the clone of that slot, its mirror and its caches are still there
```

### AC-433 — Des données de service qui changent ne refusent pas la destruction

- **Statut** : Validé
- **Vérifie** : UC-2, BR-228, BR-57

```gherkin
@AC-433
Scenario: Service data that changed since the loss was shown does not refuse the destruction
  Given the slot of the mission "m1", whose 2 commits missing from the repository were shown to the human
    And data of the project service "db", kept under the slot's name, that changed since
  When the human forces the destruction of that slot
  Then the slot and the data of "db" no longer exist
    And the system names the 2 commits lost and the data of "db"
```

### AC-434 — Un oui donné d'avance ne change pas un fichier existant

- **Statut** : Validé
- **Vérifie** : UC-1, BR-1, BR-44

```gherkin
@AC-434
Scenario: A yes given in advance does not change an existing file of the repository
  Given a repository whose line-endings file exists and does not fix line endings
    And a yes given in advance to add the line that fixes them
  When the repository is made orchestrable with nobody to answer
  Then the line-endings file is unchanged, byte for byte
    And the summary shows the exact change and names the gesture that accepts it
```

### AC-435 — L'accord ne vaut plus quand le fichier a changé depuis

- **Statut** : Validé
- **Vérifie** : UC-1, BR-1

```gherkin
@AC-435
Scenario: Accepting a change is refused when the file changed since it was shown
  Given a change to the line-endings file shown to the human
    And that file modified since
  When the human accepts the change that was shown
  Then nothing is written in the repository
    And the change is shown again on the present file
```

### AC-438 — Deux branches qui épinglent autrement avancent sans reconstruction

- **Statut** : Validé
- **Vérifie** : UC-4, BR-230

```gherkin
@AC-438
Scenario: Two branches with different pinned versions advance without a rebuild
  Given the branch of "m1" pins "1.90.0" and the branch of "m2" pins "1.89.0"
    And the environments for "1.90.0" and "1.89.0" are both built and up to date
  When the next run of "m2" is launched, then the next run of "m1"
  Then "m2" runs on "1.89.0" and "m1" runs on "1.90.0"
    And no environment is rebuilt
```

### AC-439 — Une version qui ne se construit pas n'arrête que sa mission

- **Statut** : Validé
- **Vérifie** : UC-4, BR-301, BR-230

```gherkin
@AC-439
Scenario: A version that cannot be built stops only the mission that pins it
  Given the branch of "m1" pins a version whose environment cannot be built
    And the environment for the version pinned by the branch of "m2" is built and up to date
  When the build for "m1" has failed up to its bound of tries
  Then "m1" is handed over on a major problem
    And the next run of "m2" is launched on its own version
```

### AC-440 — Le compte nommé par le cadre prime sur celui du projet

- **Statut** : Validé
- **Vérifie** : UC-5, BR-231

```gherkin
@AC-440
Scenario: The account named by the framing wins over the one named by the project
  Given the accounts "perso" and "pro" are declared
    And the project's configuration names "pro"
    And the frozen framing of "m1" names "perso"
    And the frozen framing of "m2" names no account
  When a run of "m1" and a run of "m2" are launched
  Then the run of "m1" uses "perso"
    And the run of "m2" uses "pro"
```

### AC-441 — Sans règle qui désigne un compte, le démarrage est refusé

- **Statut** : Validé
- **Vérifie** : UC-5, BR-231

```gherkin
@AC-441
Scenario: A start is refused when several accounts exist and no rule names one
  Given the accounts "perso" and "pro" are declared, with no default
    And neither the project's configuration nor the framing of "m1" names an account
  When the human starts "m1"
  Then the start is refused, naming "perso" and "pro"
    And "m1" is not started
```

### AC-557 — Sans règle qui désigne un compte, une mission démarrée est rendue

- **Statut** : Validé
- **Vérifie** : UC-5, UC-14, BR-231, BR-180

```gherkin
@AC-557
Scenario: A started mission met by several accounts and no rule is handed over
  Given "m1" started when only the account "perso" was declared
    And the account "pro" declared since, with no default
    And no rule that names an account for "m1"
  When the next run of "m1" is due
  Then no run is launched
    And "m1" is handed over on a major problem that names "perso" and "pro"
    And no attempt is consumed
```

### AC-442 — Changer de compte lève l'attente d'une fenêtre

- **Statut** : Validé
- **Vérifie** : UC-5, BR-232

```gherkin
@AC-442
Scenario: Changing the account lifts the wait for a window
  Given "m1", whose framing names no account, waits for a window of "perso" to reset
    And no window of "pro" has passed its threshold
  When the human names "pro" in the project's configuration
  Then the next run of "m1" is launched on "pro" before the window of "perso" resets
    And no attempt of "m1" is consumed
```

### AC-443 — Un run en cours garde son compte

- **Statut** : Validé
- **Vérifie** : UC-5, BR-232

```gherkin
@AC-443
Scenario: A run in progress keeps the account that launched it
  Given a run of "m1" in progress on "perso"
  When the human names "pro" in the project's configuration
  Then that run ends on "perso"
    And its consumption is recorded under "perso"
```

### AC-444 — Un compte d'un autre harnais ne lance rien

- **Statut** : Validé
- **Vérifie** : UC-5, BR-233

```gherkin
@AC-444
Scenario: An account for another harness launches nothing
  Given the account "other" authenticates another harness than the project's
    And the framing of "m1" names "other"
  When the human starts "m1"
  Then the start is refused, naming "other" and both harnesses
    And no container is started for "m1"
```

### AC-445 — Un compte retiré en cours de mission est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-5, BR-233

```gherkin
@AC-445
Scenario: An account removed during a mission is a major problem
  Given "m1" started, whose runs use the account "pro"
    And "pro" is no longer declared, while the project's configuration still names it
  When the next run of "m1" is due
  Then no run is launched, on "pro" or on any other account
    And "m1" is handed over on a major problem that names "pro"
    And no attempt is consumed
```

### AC-446 — La liste des comptes ne montre aucun jeton

- **Statut** : Validé
- **Vérifie** : UC-5, BR-234

```gherkin
@AC-446
Scenario: The list of accounts shows no token
  Given the accounts "perso" and "pro" are declared, each with its token
  When the human lists the accounts
  Then each account is named with its harness and whether it is ready
    And no part of any token is shown
```

### AC-529 — Un geste réservé au décideur est refusé à un autre

- **Statut** : Validé
- **Vérifie** : UC-1, UC-22, BR-289

```gherkin
@AC-529
Scenario: A gesture reserved to the decider is refused to anybody else
  Given a project whose declared decider is "Arnaud"
    And the verified mission "m1"
  When "Lea" orders the push of "m1"
  Then the push is refused, saying that it is up to "Arnaud"
    And nothing is sent to the forge
```

### AC-553 — L'archivage est refusé à un autre que le décideur

- **Statut** : Validé
- **Vérifie** : UC-24, BR-289, BR-265

```gherkin
@AC-553
Scenario: Archiving a mission is refused to anybody but the decider
  Given a project whose declared decider is "Arnaud"
    And "m1" whose delivery ended at its open pull request
  When "Lea" archives "m1"
  Then the archiving is refused, saying that it is up to "Arnaud"
    And the slot of "m1" is still there
```

### AC-530 — Sans nom de décideur, aucune mission ne démarre

- **Statut** : Validé
- **Vérifie** : UC-1, UC-10, BR-289

```gherkin
@AC-530
Scenario: Without a declared decider, a mission does not start and no name is made up
  Given a project prepared without the name of its decider
    And the framed mission "m1"
  When "Arnaud" starts "m1"
  Then the start is refused, saying how to declare the decider
    And "m1" is still not started
    And no name of a decider is recorded
```

### AC-531 — Le nom du décideur change sur son ordre, avec une trace

- **Statut** : Validé
- **Vérifie** : UC-1, BR-290

```gherkin
@AC-531
Scenario: The decider hands the role over and the journal keeps both names
  Given a project whose declared decider is "Arnaud"
    And the rendering "a1b2" approved by "Arnaud"
  When "Arnaud" declares "Lea" as the decider
  Then the declared decider is "Lea"
    And the project journal keeps "Arnaud", "Lea" and the date
    And "a1b2" is still approved, by "Arnaud"
```

### AC-532 — Un autre que le décideur ne prend pas sa place

- **Statut** : Validé
- **Vérifie** : UC-1, BR-290

```gherkin
@AC-532
Scenario: Somebody else cannot replace the declared decider
  Given a project whose declared decider is "Arnaud"
  When "Lea" declares "Lea" as the decider
  Then the change is refused
    And the declared decider is still "Arnaud"
```

### AC-551 — Un nom absent se déclare après coup, avec une trace

- **Statut** : Validé
- **Vérifie** : UC-1, BR-290

```gherkin
@AC-551
Scenario: A missing decider is declared later, and the journal keeps a trace
  Given a project prepared without the name of its decider
  When "Arnaud" declares "Arnaud" as the decider
  Then the declared decider is "Arnaud"
    And the project journal keeps the name, who declared it and the date
```

### AC-552 — Un nom illisible n'est pas un nom absent

- **Statut** : Validé
- **Vérifie** : UC-1, BR-290, BR-289

```gherkin
@AC-552
Scenario: A decider name that cannot be read is not replaced as if it were missing
  Given a project whose declared decider cannot be read
  When "Lea" declares "Lea" as the decider
  Then the declaration is refused, saying that the declared name cannot be read
    And no name is recorded in its place
```
