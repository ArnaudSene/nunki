## Cadrer, lancer, suivre et piloter une mission

### Cas d'utilisation

### UC-10 — Cadrer une mission et faire valider son cadre

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Fixer la forme, le niveau d'exigence, le découpage en lots, les limites et l'arbitre humain d'une mission, puis les figer par sa validation.
- **Objectifs métier** : BO-4
- **Préconditions** : Le dépôt est orchestrable (UC-1).
- **Garanties en cas de succès** : La mission a son dossier au HQ, hors du dépôt, et un cadre que le décideur a validé. Ce cadre est figé dans l'état de nunki : la forme, le niveau d'exigence, le seuil de mutation, ce que la mission réalise et son ticket, s'il y en a un, la branche de la fonctionnalité et la base, les lots dans leur ordre avec les critères de chacun, et ceux laissés dehors, les trois limites (BR-67), le niveau de gravité et la limite des survivants acceptés tels quels, ou leur absence (BR-236), la livraison déclarée au moment du démarrage (BR-237), le modèle et le compte s'ils sont nommés, l'arbitre humain, et la spécification figée ou l'absence de spécification (UC-8). Pendant la mission, nunki ne lit que ce cadre figé. La mission a son slot neuf (UC-2), la branche de la fonctionnalité et celle du premier lot (BR-329), et le premier run du codeur part sur ce cadre.
- **Garanties minimales** : Aucune mission ne démarre sur un cadre que le décideur n'a pas validé, ni sur un cadre qui a changé depuis qu'il l'a relu (BR-68), ni sur un cadre que le système refuse, ni dans un projet sans canal de notification (BR-214). Un refus dit pourquoi, et laisse la mission non démarrée. Une mission ne démarre qu'une fois. Cadrer n'écrit rien dans le dépôt (C-11). Un démarrage se fait en entier ou pas du tout : la mission est non démarrée, ou démarrée avec son cadre figé, son slot et son premier run, jamais entre les deux (décideur, 2026-12-19, Q2.23).
- **Priorité** : Must (décideur, 2026-12-15, Q2.6) — le cadre validé est ce qui borne une mission ; relâché, une mission partirait sur un cadre que personne n'a validé (BO-4).
- **Scénario nominal** :
  1. Le décideur demande de cadrer une mission, qui porte un ticket entier : son identifiant, ce qu'elle réalise (des cas d'utilisation de la spécification, ou des critères nommés un à un), le ticket de la forge s'il y en a un, la branche de la fonctionnalité et sa base.
  2. Le système crée le dossier de la mission au HQ, avec un cadre proposé : la forme déclarée, le niveau d'exigence demandé, sinon celui de la configuration du projet, sinon le plus exigeant, les limites et la politique de risque de la configuration du projet, une valeur par défaut pour une limite que rien ne déclare, et pour arbitre humain celui qui cadre.
  3. Le décideur fait découper la mission en lots (UC-9). Il relit le cadre, et le complète : les lots, la forme, les limites, le modèle et le compte. Le système lui dit, quand le projet a déjà des missions finies, ce qu'elles ont consommé (IR-27). Il lui montre le cadre complet, avec le découpage et les remarques de l'agent code reviewer (IR-25), et il le relit.
  4. Le décideur valide le cadre et le découpage qui lui ont été montrés, en une fois, en démarrant la mission. Hors d'un problème majeur, c'est le dernier geste attendu de lui.
  5. Le système vérifie que le cadre se lit, qu'il a au moins un lot, et que son niveau d'exigence admet sa forme. Il valide la spécification dont part la mission (UC-8). Si la mission lèvera des services, il vérifie que leur rendu est approuvé (UC-12). Il vérifie que le projet a déclaré un canal de notification (BR-214), et que l'arbitre humain a accès au HQ (BR-291).
  6. Le système fige le cadre dans son état, avec son arbitre humain.
  7. Le système crée le slot neuf de la mission (UC-2), la branche de la fonctionnalité et celle du premier lot (BR-329), et lance le premier run du codeur sur ce lot.
- **Extensions** :
  - 1a. Si l'identifiant est celui d'une mission du projet qui n'est pas archivée, alors le système refuse, et nomme cette mission. Si deux cadrages du même identifiant ont lieu en même temps, alors un seul crée la mission, et l'autre est refusé.
  - 1b. Si le décideur nomme l'arbitre humain, alors le cadre porte ce nom à la place de celui qui cadre. Le système vérifie que cette personne a accès au HQ, et le cadre montré le dit (BR-291).
  - 1c. Si l'identité que le décideur a déclarée ne se lit pas, et qu'il ne nomme pas l'arbitre humain, alors le système refuse de cadrer. Il nomme l'identité déclarée et la raison.
  - 2a. Si le niveau d'exigence est le prototype, et que le cadre déclare des services, une surface exposée ou l'agent security, alors le système refuse, et dit pourquoi. Le même refus vaut au démarrage et au recadrage (BR-66).
  - 2b. Si le cadre d'une mission qui n'est pas un prototype déclare absent l'agent code reviewer ou l'agent QA, alors le système refuse, et dit pourquoi. Le même refus vaut au démarrage et au recadrage (BR-323).
  - 3a. Si le décideur ne valide jamais le cadre, alors rien n'est figé, aucun slot n'est créé, et la mission s'archive telle quelle, sans raison à donner (UC-24 ; BR-265).
  - 4a. Si plusieurs tickets sont prêts, alors le décideur valide et démarre chaque mission, une par une. Valider le cadre et démarrer la mission sont un seul geste (décideur, 2026-12-22, Q2.56 a). Elles avancent ensuite côte à côte.
  - 4b. Si le cadre a changé depuis que le décideur l'a relu, ou ne lui a jamais été montré, alors le système refuse de démarrer. Il dit ce qui a changé, et montre le cadre présent. Rien n'est figé (BR-68).
  - 5a. Si le cadre ne se lit pas, alors le système refuse de démarrer, et nomme ce qui ne se lit pas.
  - 5b. Si le cadre n'a aucun lot, ou si un critère de la fonctionnalité n'est ni dans un lot ni nommé hors du découpage, alors le système refuse de démarrer (BR-69, BR-241).
  - 5c. Si la spécification dont part la mission ne passe pas le contrat de spec, alors le système refuse de démarrer (UC-8, extension 6a). De même si un élément que la mission cite n'est pas « Validé » (BR-313).
  - 5d. Si la mission lèvera des services dont le rendu n'est pas approuvé, alors le système ne démarre rien, et montre ce rendu (UC-12).
  - 5e. Si la mission est déjà démarrée, alors le système refuse de la démarrer de nouveau, et rien ne change. Changer son cadre passe par le recadrage (UC-11).
  - 5f. Si deux démarrages de la même mission ont lieu en même temps, alors un seul la démarre. L'autre est refusé : il ne fige rien, ne crée aucun slot et ne lance aucun run.
  - 5g. Si le projet n'a pas de spécification, alors la mission démarre quand même. Son cadre figé note cette absence, la mission la montre, et nunki ne la mène pas plus loin que la pull request (décideur, 2026-12-19, Q2.22).
  - 5h. Si le projet n'a déclaré aucun canal de notification, alors le système refuse de démarrer, et dit comment en déclarer un. Une configuration qui ne se lit pas fait refuser aussi, et le refus le dit : ce n'est jamais lu comme une absence de canal (BR-214 ; décideur, 2026-12-22, Q2.51 b).
  - 5i. Si l'arbitre humain que le cadre nomme n'a pas accès au HQ, ou si le système ne peut pas l'établir, alors le système refuse de démarrer, nomme cette personne, et dit les deux remèdes (BR-291 ; décideur, 2026-12-22, Q2.53 a).
  - 5j. Si le nom du décideur n'est pas déclaré, ou si celui qui valide n'est pas le décideur, alors le système refuse de démarrer, et dit pourquoi (BR-289 ; décideur, 2026-12-22, Q2.62 a).
  - 6a. Si le dossier de la mission change après la validation, alors le système n'en tient pas compte : seul le cadre figé compte.
  - 7a. Si le moteur de conteneurs ne répond pas, alors le système refuse de démarrer, dit pourquoi, et la mission reste non démarrée (BR-19).
  - 7b. Si le démarrage est interrompu (le décideur l'arrête, la machine se met en veille), alors la mission est non démarrée, ou démarrée avec son cadre figé et son premier run, jamais entre les deux. Le démarrage rejoué reprend où il s'est arrêté, sans créer un second slot ni une seconde branche, ni lancer un second codeur (décideur, 2026-12-19, Q2.23).
  - 7c. Si deux missions démarrent en même temps, alors chacune a son propre slot neuf (UC-2, extension 2a).
  - 7d. Si le premier run demande un environnement à reconstruire, alors le système le reconstruit seul, puis lance le codeur. S'il ne peut pas, le démarrage est refusé avec la raison, et la mission reste non démarrée (BR-223, BR-301, BR-86).

Source : SRC-1 § 2 (« L'en-tête de `MISSION.md`, validé par l'humain avant le lancement » ; ligne `rigor` : « `mission new`, le démarrage et le recadrage refusent des services ou l'agent sécurité à côté de lui »), § 4.1 (ligne « le bloc structuré de `MISSION.md` » : nunki le « lit, valide et fige dans son état à la validation humaine » ; règle 2 : « `nunki` ne relit jamais l'en-tête » ; règle 3 ; ligne de la mission : « un identifiant redevient libre quand sa mission est archivée »), § 4.2 (tableau des verbes, `nunki mission new/start/reframe`), § 4.3 (« `nunki` sait à qui il rend la main » : « Un `me.yaml` qui existe et ne se lit pas ne nomme personne » ; l'arbitre « vaut par défaut celui qui a cadré la mission »), § 7 (les plafonds par mission : « facultatifs et sans valeur par défaut », ce que Q2.70 remplace) ; périmètre 2 et 9 ; décideur, 2026-12-17, Q2.7 a (le slot neuf, créé au démarrage) ; OD-28 a (décideur, 2026-12-22, Q2.73 a) ; OD-37 ; décideur, 2026-12-19, Q2.22 (la mission sans spécification) et Q2.23 (« Le démarrage se fait en entier ou pas du tout. Relancé, il reprend sans créer un second slot ni un second codeur ») ; décideur, 2026-12-22, Q2.48 a (l'environnement reconstruit au démarrage) et Q2.51 b (sans canal de notification, le démarrage est refusé). *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-11 : le cadre figé est celui que le décideur a relu. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-236, BR-237 et BR-255 : la politique et la livraison figées, et la mission d'un plan. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : l'archivage d'une mission jamais démarrée. *Révisé le 2026-12-22* (décideur, Q2.53 a, Q2.62 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : l'accès de l'arbitre humain au HQ, et le nom du décideur. *Révisé le 2026-12-22* (décideur, Q2.70, Q2.75) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : les trois limites de chaque mission, l'agent d'évaluation obligatoire, et l'estimation au cadrage. *Révisé le 2026-12-23* (décideur, 2026-12-22, Q2.87, Q2.89, Q2.93 a, et 2026-12-23, Q2.94 a) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : une mission est un ticket entier, découpé en lots ; ce que le cadre nomme ; ses branches ; la mission d'un plan disparaît.

### UC-11 — Recadrer une mission

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1). L'arbitre humain, quand c'est un autre, ne recadre que pour lever un problème majeur (BR-286).
- **Objectif** : Changer le cadre d'une mission déjà figée en voyant ce qui changerait, puis le figer de nouveau, y compris pour relever un plafond atteint.
- **Objectifs métier** : BO-4
- **Préconditions** : La mission est démarrée (UC-10), et n'est ni fusionnée ni close. Aucun de ses runs n'est en cours.
- **Garanties en cas de succès** : Le cadre figé de la mission est celui qu'a relu et validé celui qui la recadre. L'état de la mission garde l'ancien cadre, qui l'a changé et quand. Le slot, les branches, les commits, les lots terminés, le journal et les décisions déjà prises restent. Ce que le changement remet en cause est jugé de nouveau (BR-249).
- **Garanties minimales** : Rien ne change avant la validation de celui qui recadre (BR-245). Un refus, ou une interruption, laisse l'ancien cadre, entier. Aucun commit n'est perdu. Aucune tentative, aucun volet ni aucune dépense n'est rendu par un recadrage (BR-248). Une mission n'est jamais dite vérifiée sur un cadre contre lequel elle n'a pas été jugée. Recadrer ne lance lui-même aucun run. Si une étape est due et que rien ne retient la mission, son moniteur, relancé s'il le faut, la fait (BR-118).
- **Priorité** : Should (décideur, 2026-12-15, Q2.6) — relâché, un cadre faux ne se corrige qu'en abandonnant la mission : coûteux, mais visible.
- **Scénario nominal** :
  1. Une mission s'est arrêtée sur une limite de son cadre, son budget de tokens ou son temps de travail, et le décideur en a été prévenu (BR-99 ; UC-16).
  2. Le décideur change le cadre dans le dossier de la mission : il relève le plafond.
  3. Le système montre ce qui changerait, champ par champ, avec l'ancienne et la nouvelle valeur, ce qui sera jugé de nouveau, et ce qui ne change pas. Il ne change rien (BR-245).
  4. Le décideur valide ce qui lui a été montré.
  5. Le système refait les contrôles d'un démarrage sur le nouveau cadre (UC-10, étape 5), puis le fige à la place de l'ancien.
  6. Le décideur reprend la mission (UC-20). Elle repart là où elle s'était arrêtée, avec ses comptes tels quels (BR-248).
- **Extensions** :
  - 1a. Si la mission s'est arrêtée parce qu'un délai de campagne est à relever, alors le décideur le relève de même. Une nouvelle campagne est due dès que le délai dépasse celui où elle s'est arrêtée (BR-148).
  - 1b. Si la mission n'est pas arrêtée, alors le décideur la retient d'abord (UC-17). Tant qu'un run ou une campagne est en cours, le recadrage est refusé (BR-246).
  - 1c. Si nunki est en train de livrer la mission, alors le recadrage arrête la livraison avant la fusion (BR-195). Une fois la fusion faite, il est refusé.
  - 1d. Si la mission est rendue sur un problème majeur, et que l'arbitre humain n'est pas le décideur, alors il peut la recadrer pour lever cette cause. S'il change la politique de risque, la livraison déclarée ou le niveau d'exigence, alors le recadrage est refusé en entier (BR-286).
  - 2a. Si le décideur veut que la mission suive la spécification changée, alors il le demande. Le système lit la spécification au commit de la base, la valide et la fige (BR-250). Sans cette demande, l'ancienne reste.
  - 3a. Si rien ne diffère, alors le système le dit, et ne fige rien.
  - 3b. Si le nouveau plafond, ou la nouvelle borne, est au plus ce que la mission a déjà dépensé, alors le système dit, avant la validation, que la mission s'arrêtera aussitôt.
  - 4a. Si le cadre a changé depuis qu'il a été montré, alors rien n'est figé, et le système montre le cadre présent (BR-245).
  - 5a. Si le nouveau cadre ne se lit pas, n'a aucun lot, ou n'est pas admis par son niveau d'exigence, alors le recadrage est refusé (BR-69, BR-66). De même si ses services ne sont pas approuvés (BR-75), ou si l'arbitre humain qu'il nomme n'a pas accès au HQ (BR-291).
  - 5b. Si le nouveau cadre change ou retire un lot terminé, retire le lot en cours, ou change la branche de la fonctionnalité, alors le recadrage est refusé (BR-247). Un lot terminé ne se rouvre jamais : ce qu'il faut y changer va dans un nouveau lot.
  - 5c. Si la mission était vérifiée, et que le changement touche ce qu'une étape juge, alors elle ne l'est plus, et ces étapes sont dues en haut de la stack (BR-249).
  - 5d. Si le recadrage est interrompu, alors le cadre figé est l'ancien ou le nouveau, entier, jamais un mélange.
  - 5e. Si le nouveau cadre ajoute un lot, alors il se place après le lot en cours, ou en haut de la stack si tous les lots sont terminés. La fin de la fonctionnalité se joue une fois qu'il est terminé (BR-249).
  - 6a. Si la mission était retenue, et non rendue, alors elle reste retenue jusqu'à la reprise (BR-136).

Source : SRC-1 § 4.1 (point 3, « Changer la forme d'une mission en cours est un geste du HQ » : le verbe « dit d'abord ce qui changerait et ne change rien », « refuse pendant un run », et « refuse un cadrage qui supprime le lot en cours »), § 4.2 (tableau des verbes), § 7 (« on le relève dans l'en-tête, par `nunki mission reframe`, puis `nunki mission resume` ») ; périmètre 2 ; décideur, 2026-12-19, Q2.21 a (changer la spécification d'une mission passe par un recadrage) ; 2026-12-22, Q2.40 a, Q2.48 a. L'arbitre humain peut aussi recadrer (BR-181, BR-286). *Proposition IA* de l'analyste métier, lot H1 (2026-12-22) : ce qui est jugé de nouveau, la branche qui ne change pas, et le commit où se lit la spécification changée. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : qui recadre, et le moniteur que le recadrage relance. *Révisé le 2026-12-22* (décideur, Q2.53 a, Q2.58 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : l'accès de l'arbitre humain au HQ, et la spécification changée lue au commit présent de la base. *Révisé le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 : ce qu'un recadrage peut changer une fois des lots terminés.

### UC-12 — Approuver les services d'un projet

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Lire et approuver les services dont l'application du projet a besoin, pour qu'aucun ne soit levé dans une mission sans son accord.
- **Objectifs métier** : BO-4
- **Préconditions** : Le dépôt est orchestrable (UC-1).
- **Garanties en cas de succès** : Le décideur a lu le rendu que nunki tire du fichier de services, tel que le porte le commit de la base d'où part la mission, et en a approuvé l'empreinte. L'approbation est gardée au HQ, hors de portée des agents, avec l'empreinte, le rendu, qui l'a donnée et quand. Elle sert à chaque mission dont le rendu est le même. Une mission ne lève, des services, que ce que dit un rendu approuvé. Le décideur peut retirer une approbation, et le retrait est noté (décideur, 2026-12-19, Q2.24).
- **Garanties minimales** : Aucun service n'est levé sur un rendu que personne n'a approuvé. Une approbation ne vaut que pour le rendu montré : un rendu changé depuis n'est jamais approuvé par elle. Des approbations qui ne se lisent pas n'approuvent rien. Approuver n'écrit rien dans le dépôt (C-11). Aucune approbation n'est gardée sans un humain nommé (décideur, 2026-12-19, Q2.25). *Proposition IA*, à confirmer : une approbation interrompue est gardée entière, ou pas du tout, et n'en efface aucune autre ; SRC-1 ne le dit pas.
- **Priorité** : Must (décideur, 2026-12-15, Q2.6) — relâché, une mission lèverait des services qu'aucun humain n'a lus : une perte de contrôle silencieuse.
- **Scénario nominal** :
  1. Le décideur demande à voir les services d'une mission.
  2. Le système lit le fichier de services au commit de la base d'où part la mission, par le miroir, jamais dans l'arbre ni dans les commits de la mission (BR-72).
  3. Le système relit le fichier dans le modèle des services, et en tire son propre rendu, sans les ports.
  4. Le système montre ce rendu, son empreinte, et s'il est déjà approuvé.
  5. Le décideur lit le rendu, et approuve son empreinte.
  6. Le système vérifie que cette empreinte est celle d'un rendu tel qu'il est maintenant.
  7. Le système garde l'approbation au HQ, hors de portée des agents : l'empreinte, le rendu, qui l'a donnée et quand. Il dit ce qu'il a gardé.
  8. Le décideur démarre la mission (UC-10). Le système trouve le rendu approuvé, et le démarrage continue.
- **Extensions** :
  - 1a. Si la configuration du projet ne nomme aucun fichier de services, alors le système le dit, et il n'y a rien à approuver.
  - 2a. Si le fichier n'existe pas à ce commit, ou n'y est pas un fichier texte, alors le système le dit, nomme le fichier et le commit, et n'approuve rien. Il n'y a aucun rendu approuvé : une mission qui lèvera des services ne démarre pas (BR-75).
  - 2b. Si le système ne trouve pas ce commit, alors il le dit, et n'approuve rien. Comme en 2a, une mission qui lèvera des services ne démarre pas (BR-75).
  - 3a. Si le fichier porte ce que le modèle des services ne prévoit pas, alors le système le refuse en entier, et nomme ce qui sort du modèle. Il ne montre aucun rendu à approuver.
  - 3b. Si un service fixe lui-même le nom de ses données sans être déclaré partagé, alors le contrôle le met en rouge (BR-54), et le démarrage de la mission le refuse (BR-117 ; décideur, 2026-12-17, Q2.14).
  - 4a. Si le rendu est déjà approuvé, alors le système le dit, avec qui l'a approuvé et quand. Il n'y a rien à refaire.
  - 5a. Si le décideur retire une approbation, alors le système tient ce rendu pour non approuvé, et note le retrait (décideur, 2026-12-19, Q2.24). Le démarrage suivant d'une mission de ce rendu le montre, et ne démarre rien. Une mission déjà démarrée s'arrête à sa vérification sur un problème majeur (8c).
  - 6a. Si le fichier a changé depuis que le rendu a été montré, alors le système refuse l'approbation, et montre l'empreinte du rendu actuel.
  - 7a. Si deux approbations sont données en même temps, alors les deux sont gardées.
  - 7b. Si l'approbation est interrompue pendant que le système la garde (la machine se met en veille), alors elle est gardée entière, ou pas du tout, et les autres restent (*Proposition IA*, garanties minimales).
  - 7c. Si les approbations gardées ne se lisent pas, alors elles n'approuvent rien. Le système nomme le fichier et la raison.
  - 7d. Si le système ne sait pas nommer celui qui approuve, alors il refuse l'approbation, dit pourquoi, et ne garde rien, comme au cadrage (décideur, 2026-12-19, Q2.25).
  - 7e. Si celui qui approuve n'est pas le décideur, alors le système refuse, et dit que seul le décideur approuve, même quand c'est l'arbitre humain de la mission (BR-77).
  - 8a. Si le fichier de services change sur la base, alors le nouveau rendu n'est pas approuvé par l'ancienne approbation. Le démarrage suivant le montre, et ne démarre rien sans nouvelle approbation.
  - 8b. Si la mission ne déclare aucun service, alors le démarrage ne demande aucune approbation.
  - 8c. Si le rendu n'est pas approuvé quand la vérification doit lever les services (une approbation retirée depuis, une mission démarrée avant que la question y soit posée), alors c'est un problème majeur : la mission est rendue à l'arbitre humain, sans consommer de tentative, et la remise dit le décideur attendu pour approuver (BR-121). La reprise rejoue le même rôle, à la même tentative (BR-75, BR-180 ; UC-14, UC-20).

Source : SRC-1 § 3.2 (tableau des restrictions, ligne du fichier de services : « le fichier est à l'humain : il est lu au commit d'où part la branche de la mission, par le miroir, jamais dans l'arbre ni dans les commits de la branche » ; « un profil ne lève ce rendu que si un humain en a approuvé l'empreinte […], conservée dans `hq/services.json`, jamais monté »), § 4.2 (« Les services et le lancement de l'application », règle 1 : « c'est ce rendu qui est montré (`nunki services --show`), haché, approuvé (`nunki services --approve <empreinte>`, refusé si le rendu a changé depuis qu'il a été montré) et levé » ; « Un rendu que personne n'a approuvé ne lève aucun service » ; « `nunki mission start` […] ne démarre rien sur un rendu que personne n'a approuvé, qu'il montre » ; « Les `ports` sont retirés du rendu »), § 4.5 (« Des services que personne n'a approuvés » : « ne consomme aucune tentative, et `retry` reprend le même rôle à la même tentative » ; « `nunki check --mission` en fait une ligne rouge » ; « une approbation retirée depuis ») ; périmètre 2 et 4 ; décideur, 2026-12-17, Q2.14 ; C-11 (révisée le 2026-12-17) ; décideur, 2026-12-19, Q2.24 (« Une commande retire l'approbation et le note ») et Q2.25 (« L'approbation est refusée aussi, avec la raison »). Décideur, 2026-12-22, Q2.37 a, Q2.40 a (des services au rendu non approuvé sont un problème majeur). *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : qui approuve. *Révisé le 2026-12-23* (décideur, 2026-12-22, Q2.87) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : les services servent d'abord au codeur, et leur fichier se lit au commit d'où part la mission, pas celui d'où part un lot.

### UC-13 — Faire exécuter un plan de missions selon leurs dépendances

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté ; une mission est un ticket entier, et chacune est lancée par le décideur ; peut être repris)
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Laisser nunki lancer chaque mission d'un plan validé dès que ses dépendances sont fusionnées, en parallèle sur des modules distincts.
- **Objectifs métier** : BO-1
- **Préconditions** : Le décideur a validé le plan (UC-9) : chaque mission y a son cadre, ses dépendances et ses modules, et aucune n'est bloquée par une question. Le projet a un canal de notification (BR-214).
- **Garanties en cas de succès** : Chaque mission du plan a été démarrée une fois, sur le cadre que le décideur a validé avec le plan, depuis une base qui contient la fusion de chacune de ses dépendances. Le décideur n'a fait aucun geste après la validation, hors d'un problème majeur (Q2.34), et hors des fusions que sa livraison déclarée lui laisse (BR-190).
- **Garanties minimales** : Aucune mission ne démarre avant la fusion de ses dépendances (BR-251). Aucune n'est démarrée deux fois. Une mission arrêtée n'arrête que celles qui en dépendent (BR-253). Rien ne démarre sur un cadre, une spécification ou des services que le décideur n'a pas validés (BR-255). Une session HQ perdue ou une machine en veille ne perdent pas le plan (BR-254). Le système ne déplace aucune branche du dépôt pour lancer une mission (C-11).
- **Priorité** : Should (décideur, 2026-12-15, Q2.6) — relâché, chaque mission d'un plan se lance à la main : coûteux, mais visible.
- **Scénario nominal** :
  1. Le système prend le plan que le décideur vient de valider. Aucun autre geste ne le lance.
  2. Le système démarre chaque mission sans dépendance, chacune dans son slot neuf, si ses modules ne recouvrent ceux d'aucune mission en vol (BR-252 ; UC-2, UC-10).
  3. Chaque mission est vérifiée, puis livrée jusqu'où la livraison déclarée le permet (UC-14, UC-23).
  4. Le système lit sur la forge qu'une mission est fusionnée (BR-197).
  5. Le système démarre chaque mission dont toutes les dépendances sont fusionnées, depuis la base qui les contient (BR-251, BR-255).
  6. Quand chaque mission du plan est fusionnée ou close, le plan est fini, et le suivi le dit.
- **Extensions** :
  - 2a. Si deux missions prêtes prévoient de toucher le même module, alors l'une part, et l'autre attend qu'elle soit fusionnée, ou arrêtée (BR-252). Une mission dont la livraison finit à la pull request garde ses modules jusqu'à ce que celle-ci soit fusionnée ou fermée. Un conflit imprévu suit BR-206.
  - 2b. Si le décideur a déclaré avec le plan un nombre de missions en vol, alors le système ne le dépasse pas (BR-252). Un nombre par défaut relève d'OD-48.
  - 2c. Si une fenêtre du compte a passé son seuil, alors les missions du plan attendent, et repartent seules (BR-98).
  - 2d. Si le budget de tokens ou le plafond d'heures que le décideur a déclaré avec le plan est atteint, alors aucune mission n'en démarre plus, et c'est un problème majeur. Celles en vol continuent (BR-315).
  - 3a. Si une mission s'arrête sur un problème majeur, alors celles qui en dépendent, même de loin, attendent. Les autres continuent (BR-253).
  - 3b. Si la livraison d'une mission s'arrête à la pull request, alors les missions qui en dépendent attendent que le décideur la fusionne. Il l'a su avant de valider le plan (IR-25), et la fin de la livraison lui est notifiée (BR-209).
  - 4a. Si un humain fusionne lui-même la pull request, alors cette fusion compte comme les autres (BR-197).
  - 4b. Si une mission est abandonnée, ou si sa pull request est fermée sans fusion, alors celles qui en dépendent ne démarrent pas. Le décideur en est prévenu, et change le plan (BR-253, BR-244).
  - 4c. Si la forge ne répond pas, alors rien n'est tenu pour fusionné, et le système redemande (BR-199, BR-251). Le rythme relève d'OD-48.
  - 5a. Si la base ne contient pas encore la fusion d'une dépendance, alors la mission ne démarre pas (BR-251).
  - 5b. Si la spécification de la mission a changé depuis la validation du plan, ou si le rendu de ses services n'est pas approuvé, alors la mission ne démarre pas, et le décideur en est prévenu (BR-255). Une fois qu'il a validé ou approuvé, elle démarre seule (BR-284).
  - 5c. Si un autre contrôle du démarrage refuse, et que nunki ne sait pas lever ce refus, alors c'est un arrêt de cette mission, comme en 3a. Le plan la démarre seul une fois la cause levée (BR-284).
  - 6a. Si la session HQ disparaît, ou si la machine se met en veille, alors le plan reprend de son état enregistré (BR-254).
  - 6b. Si le décideur retient le plan, alors aucune mission nouvelle n'en part, et celles en vol continuent, jusqu'à ce qu'il le reprenne (BR-254).
  - 6c. Si le décideur change le plan en cours, alors il ne valide que ce qui change (BR-244). Une mission déjà démarrée se recadre (UC-11).
  - 6d. Si l'état du plan ne se lit pas, alors aucune mission n'en démarre, et c'est un problème majeur. Celles en vol continuent. Le décideur voit ce qui serait perdu, met cet état de côté, et valide un nouveau plan pour ce qui reste. Celles en vol gardent leurs modules (BR-254, BR-295, BR-310 ; décideur, 2026-12-22, Q2.60 a).

Source : *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : SRC-2 « En bref » 7 et 9, « Nouveau dans ce brouillon » 6, § 4.4, § 4.5 ; liste C du périmètre (le parallèle par plan). C-10 (le découpage validé) ; Q2.34 (le décideur valide le plan une fois, et rien de plus) ; UC-29 est *Won't* : une mission dépendante attend la fusion. Q2.7 a : un slot est créé pour chaque mission, et « un slot libre » (SRC-2) ne borne plus rien. Décideur, 2026-12-22 : Q2.57 a (la base de la forge contient la fusion de chaque dépendance ; OD-4), Q2.55 a (une tâche est une petite mission ; OD-24) et Q2.56 a (un plan validé vaut validation de chaque cadre ; OD-37). OD-12 a (décideur, 2026-12-22, Q2.73 a) : un plan a son propre plafond d'heures, facultatif (BR-315) ; chaque mission garde ses limites (BR-67). Q2.70 (décideur, 2026-12-22) : le plan a aussi son budget. *Proposition IA* de l'analyste métier, lot H1 (2026-12-22) : la fusion par un humain, le démarrage refusé dans un plan, et le nombre de missions en vol facultatif. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : le démarrage repris par le plan, et les modules gardés jusqu'à la fusion.

### UC-14 — Faire vérifier une mission jusqu'à son verdict

- **Statut** : Validé
- **Acteur principal** : Session HQ (SH-2)
- **Objectif** : Obtenir d'un seul geste une mission vérifiée, lot par lot puis dans son ensemble, ou rendue à l'arbitre humain sur un problème majeur, avec sa raison, sans la conduire pas à pas et quoi qu'il arrive à la session HQ.
- **Objectifs métier** : BO-7, BO-8, BO-1
- **Préconditions** : La mission est démarrée (UC-10) : son cadre, son découpage en lots et sa spécification, ou l'absence de spécification, sont figés, son slot neuf existe, et le premier run du codeur est lancé.
- **Garanties en cas de succès** : Chaque lot, de correction compris, est terminé : tous ses contrôles étaient verts sur son commit de tête. La base est intégrée en haut de la stack. Sur le commit de tête de la stack, les portes sont vertes, l'agent QA a jugé la fonctionnalité conforme à sa spécification figée (BR-62), le contrôle complet de la fonctionnalité n'a rien laissé d'ouvert, et la contre-épreuve l'a mesuré. Un constat levé l'est par UC-19. Une étape que la forme n'appelle pas est dite absente par déclaration validée. L'état de la mission et le résumé de la vérification le disent. La mission va à la livraison que le décideur a déclarée d'avance (UC-23) ; sans elle, elle attend son ordre de la pousser (UC-22).
- **Garanties minimales** : Un contrôle n'envoie rien à la forge, et n'accepte aucun risque hors d'une règle déclarée d'avance (BR-90). Ni un lot n'est dit terminé, ni une mission vérifiée, sur une porte rouge, une porte qui n'a pas pu se jouer, une mesure qui n'a rien mesuré, ou un verdict qui ne vaut pas pour son commit. L'état de la mission est enregistré à chaque transition : une session HQ perdue, une machine en veille ou un moteur de conteneurs redémarré ne perdent rien, et la vérification suivante reprend là. Un moniteur disparu est relancé par nunki seul (BR-225). Une cause du harnais ne coûte ni tentative ni volet. Aucun arrêt n'attend un humain hors d'un problème majeur (BR-179). Une limite atteinte en est un, quel que soit l'avis sur le fond (BR-99, BR-316), et nunki reconstruit seul un environnement à reconstruire (BR-223). La fin d'une livraison que le décideur a choisi d'arrêter avant la fusion n'est pas une attente que le système impose (BR-190) ; elle est notifiée (UC-16). Chaque arrêt dit sa raison et le geste attendu, adressé à l'arbitre humain par son nom (UC-15). Le travail de la mission reste dans son slot, commité ou non.
- **Priorité** : Must (décideur, 2026-12-15, Q2.6) — c'est le cœur de l'existant ; relâché, un vert ne vaudrait que la mémoire de la session HQ, qui se perd (SRC-1 § 4.2, « Pourquoi un seul verbe »).
- **Scénario nominal** : les étapes 3 à 7 se jouent pour chaque lot, l'un après l'autre.
  1. La session HQ demande de faire vérifier la mission. Le moniteur de la mission rappelle ensuite la vérification à la fin de chaque run, sans elle (BR-118).
  2. Le système prend le slot de la mission le temps de son travail (BR-17), et relit l'état enregistré de la mission.
  3. Le système relit le run du codeur qui a fini, et joue les portes de fin de run, sécurité mécanique comprise, sur l'arbre que ce run laisse (BR-91). Il lit, dans le bloc de reprise du codeur, que le lot est fini (BR-94), et joue la porte du livrable sur le texte de sa pull request (BR-340).
  4. Le système joue les portes du lot sur son commit de tête : la batterie, l'analyse statique, la sécurité mécanique, les portes de mesure, puis la mutation, qu'il lance lui-même (BR-112, BR-113).
  5. Sauf pour un prototype, le système lance l'agent code reviewer sur le lot (BR-115).
  6. Si la mission a une surface exposée, le système fait contrôler le lot par l'agent security (BR-334).
  7. Le système joue la contre-épreuve du lot, et l'enregistre terminé une fois jugée chaque proposition d'équivalence (BR-185). Le lot part si la livraison déclarée le permet (UC-23). Une fois verts les checks que le projet déclare pour les lots, s'il en déclare (BR-339), le système lance le codeur sur le lot suivant, posé dessus (BR-328, BR-329).
  8. Une fois tous les lots terminés, et verts les checks déclarés pour les lots (BR-339), le système intègre la base en haut de la stack, et rejoue les portes (BR-330).
  9. Sauf pour un prototype, le système lance l'agent QA, avec les services approuvés et l'application. L'agent écrit les tests fonctionnels ; le système rejoue les portes sur ses commits, fait exécuter les critères d'acceptation des lots, et lit leur résultat (BR-331, BR-114).
  10. Si le QA est vert et que la mission a une surface exposée, le système fait faire à l'agent security le contrôle complet de la fonctionnalité (BR-335).
  11. Le système joue la contre-épreuve sur le haut de la stack, déclare la mission vérifiée, et l'enregistre. Elle va à la livraison déclarée d'avance (UC-23), ou attend l'ordre du décideur (UC-22), et le système dit lequel. Son résumé nomme chaque étape absente (BR-90, BR-111).
- **Extensions** :
  - 1a. Si un autre geste qui change l'état du slot est en cours (une autre vérification, une destruction), alors la vérification est refusée, nomme ce geste, et ne change rien (BR-17). Le moniteur de la mission, lui, attend son tour (BR-118).
  - 1b. Si la mission est retenue, alors le système ne lance aucun run ni aucune campagne, et dit la retenue, sa raison et son auteur (BR-119).
  - 2a. Si la vérification précédente a été interrompue (la session HQ a disparu, la machine s'est mise en veille, le moteur de conteneurs a redémarré), alors le système reprend de l'état enregistré : un run vivant est de nouveau surveillé, un run mort est rejoué pour une cause du harnais, et rien n'est jugé deux fois (BR-89). Cela vaut à chaque étape, celles de la fin de la fonctionnalité comprises. Un verrou dont le détenteur a disparu se lève seul (BR-18).
  - 2b. Si l'état de la mission ne se lit pas, alors le système le dit, ne conclut rien, ne lance rien et ne consomme rien (BR-123). C'est un problème majeur : le décideur est attendu (BR-294).
  - 2c. Si le moteur de conteneurs ne répond pas, alors le système le dit, ne conclut rien, ne lance rien et ne consomme rien (BR-19). Il attend, puis réessaie. Au-delà du plafond d'attente, c'est un problème majeur, causé par un incident technique (BR-283, BR-180).
  - 2d. Si le moniteur s'arrête sur une erreur, alors c'est un problème majeur (BR-225, BR-180). S'il a disparu sans rien dire, nunki le relance d'abord (BR-225).
  - 3a. Si le run est tombé pour une cause du harnais (quota, jeton expiré, réseau, plantage, conteneur perdu), alors le système rejoue la même tentative après une attente croissante, sans juger l'arbre (BR-96, BR-97). Si le harnais refuse l'authentification, ou reste en panne au-delà du plafond d'attente, alors c'est un problème majeur (BR-180).
  - 3b. Si le run sort sans son contrat, si une porte de fin de run est rouge, ou si le run est bloqué, alors c'est une tentative échouée. Le système porte la raison au fichier de suivi, et lance la tentative suivante dans une session neuve du harnais (BR-91, BR-94, BR-100). Les tentatives épuisées, c'est un problème majeur (BR-95, BR-180). Un run qui progresse n'est pas bloqué, et sa durée seule ne l'arrête pas (BR-101).
  - 3c. Si le codeur dit le lot fini, sauf des survivants dont il ne peut pas donner l'issue, alors sa demande de décision va à l'agent arbitre, sans consommer de tentative ni rendre la mission. Le lot reprend une fois que nunki a appliqué l'avis (BR-95, BR-184 ; UC-18).
  - 3d. Si, pendant le travail du codeur, le même échec revient deux fois ou que le lot coûte anormalement cher, alors le système fait juger ce travail par l'agent code reviewer (BR-317). Un codeur qui tourne en rond ou sort du cadre est arrêté, et le lot repart avec la raison : c'est une tentative échouée (BR-318). Une mission jugée impossible telle que cadrée est un problème majeur, une fois l'avis confirmé par l'agent arbitre, ou tout de suite si le codeur déclare le même obstacle (BR-319). Sans jugement lisible, le travail continue, et le suivi le dit (BR-320).
  - 3e. Si un commit d'agent touche le fichier de services ou la spécification, ou si un commit de l'agent QA sort de la zone des tests fonctionnels, alors la porte de périmètre est rouge (BR-102, BR-103, BR-104). L'agent relancé retire ce commit (BR-297). S'il a déjà quitté le slot, c'est un problème majeur, sans volet (BR-298, BR-180).
  - 4a. Si une porte du lot, sa code review, son contrôle de sécurité ou sa contre-épreuve est rouge, alors les étapes suivantes ne se jouent pas, et le lot retourne au codeur en volet (BR-92, BR-108). Au retour, les portes et la mutation se rejouent, et les deux agents lisent ce qui a changé (BR-107). Les volets du lot épuisés, c'est un problème majeur : la remise met les causes côte à côte (BR-109, BR-180).
  - 4b. Si une porte n'a pas pu se jouer, alors la vérification s'arrête, nomme la porte, et dit la raison et le remède, sans rien consommer : c'est un problème majeur (BR-93, BR-180). Une campagne de mutation arrêtée à son délai est incomplète, et va à l'agent arbitre ; arrêtée à une limite de la mission, elle y va après la reprise (BR-99, BR-112, BR-148).
  - 4c. Si la sécurité mécanique trouve un constat nouveau qu'aucune action d'agent ne ferme, comme un secret que personne n'a déclaré faux positif, alors la mission ne retourne pas au codeur : c'est un problème majeur (BR-280, BR-180 ; UC-28).
  - 4d. Si le niveau d'exigence est le prototype, alors la mutation, l'agent code reviewer, l'agent QA et l'agent security sont absents par déclaration validée (BR-111, BR-112, BR-323). Ses trois limites valent quand même (BR-67).
  - 5a. Si l'agent code reviewer rapporte des écarts dont aucun ne bloque, alors ils vont à l'agent arbitre, comme un écart que le codeur conteste (BR-115, BR-314, BR-321).
  - 6a. Si l'agent security rapporte des constats qui ne bloquent pas, alors ils vont à l'agent arbitre (BR-189 ; UC-19). Des constats tous `LOW` ou `INFO`, chacun avec sa raison, sont levés par la règle de nunki (UC-19). Il en va de même au contrôle complet de la fonctionnalité.
  - 6b. Si seuls des tests ont changé après ce contrôle, alors l'agent security n'est pas relancé (BR-107, BR-204). Un constat qui n'est corrigé que par des tests va à l'agent arbitre (BR-189).
  - 7a. Si une fenêtre du compte a passé son seuil, alors le système ne lance pas le run suivant, et attend seul sa remise à zéro (BR-98).
  - 7b. Si le budget ou le temps de travail de la mission est atteint, même pendant un run, alors le système arrête l'agent et garde son travail. C'est un problème majeur, qui dit ce qui reste, avec une évaluation du travail (BR-99, BR-322, BR-180). Une mission déjà vérifiée se livre quand même (BR-99).
  - 7c. Si l'environnement ne porte plus ce que la branche épingle, ou que sa description a changé, alors le système le reconstruit seul, puis lance le run. S'il ne sait pas le faire aboutir, ou si une version requise n'a plus de version exacte, alors c'est un problème majeur, sans rien consommer (BR-24, BR-29, BR-223, BR-301, BR-23, BR-180).
  - 7d. Si un service que lèverait le run fixe lui-même le nom de ses données sans être déclaré partagé, ou si le rendu des services n'est pas approuvé, alors aucun service n'est levé. C'est un problème majeur, et aucune tentative n'est consommée (BR-117, BR-75, BR-180).
  - 7e. Si le système est interrompu entre un lot terminé et le suivant, alors le lot reste terminé, ses contrôles ne se rejouent pas, et un seul run part sur le lot suivant (BR-328).
  - 7f. Si la forge ne répond pas à l'envoi du lot, alors le système redemande. Le lot suivant part quand même, sauf si le projet déclare des checks pour les lots : il les attend, jusqu'au plafond (BR-339, BR-199). Un refus que le système ne sait pas lever est un problème majeur (BR-192).
  - 7g. Si un check déclaré pour les lots est rouge, alors un lot de correction s'ouvre au-dessus, avant le lot suivant (BR-345). Le codeur peut répondre que la cause n'est pas dans le code : si l'agent arbitre le suit, le check ne retient plus aucun lot (BR-321, BR-348).
  - 8a. Si la base est en conflit avec la stack, alors le codeur résout le conflit, et les portes et la code review jugent ce qu'il a résolu (BR-330).
  - 8b. Si une porte ou la code review est rouge après l'intégration, alors un lot de correction s'ouvre (BR-332).
  - 8c. Si l'intégration est interrompue, alors elle est faite en entier ou pas du tout, et n'est jamais faite deux fois (BR-330). Si la base ne se lit pas parce que la forge ne répond pas, alors le système attend et réessaie, même sans livraison déclarée ; au-delà du plafond d'attente, c'est un problème majeur (BR-199).
  - 8d. Si deux missions finissent en même temps, alors chacune intègre la base telle qu'elle la trouve. Celle qui est livrée en second retrouve à la livraison une base qui a avancé (BR-198, BR-205).
  - 9a. Si l'agent QA rapporte un écart, ou si un critère échoue, sauf un test déjà écarté qu'il a laissé tel quel (BR-332), alors le contrôle complet de la fonctionnalité ne se joue pas, et un lot de correction s'ouvre au-dessus de la stack. Une fois ce lot terminé, le QA puis le contrôle complet de la fonctionnalité se rejouent en entier (BR-332). Les lots de correction épuisés, c'est un problème majeur (BR-333, BR-180).
  - 9b. Si un critère n'a pas de scénario, si une étape n'est pas écrite ou diffère de la spécification figée, ou si ses seuls commits rendent une porte rouge, alors c'est une tentative échouée de l'agent QA, qui est relancé (BR-114, BR-331). Un écart n'en est une que si l'agent arbitre l'écarte (BR-332) : aucune porte ne joue ses tests fonctionnels.
  - 9c. Si un fournisseur réel que la mission déclare est pris par une autre mission, alors l'agent QA n'est pas lancé, aucune tentative n'est consommée, et le moniteur regarde de nouveau chaque minute. Une mission arrêtée, quelle que soit la raison, ne le tient plus dès qu'aucun de ses runs ne s'en sert (BR-116).
  - 9d. Si le projet n'a pas de spécification, alors l'exécution des critères est absente par déclaration validée, l'agent QA juge face aux lots du cadre, et la mission ne va pas plus loin que la pull request (BR-84, BR-85, BR-111, BR-331). Si la spécification change pendant la mission, la mission reste jugée sur sa spécification figée (BR-62).
  - 10a. Si le contrôle complet de la fonctionnalité rapporte un constat bloquant, alors un lot de correction s'ouvre, rien n'est fusionné, et rien du constat n'est publié (BR-332, BR-168).
  - 11a. Si un verdict ne vaut pas pour le commit de tête, ou pour le run qui l'a écrit, ou si rien ne garantit qu'il vient de l'agent de ce run, alors il ne compte pas, et la mission n'est pas vérifiée (BR-105, BR-106, BR-107).
  - 11b. Si la contre-épreuve est rouge, alors un lot de correction s'ouvre (BR-332).

Source : SRC-1 § 2 (le flux des rôles ; « Le rapport d'un agent n'est jamais la vérité, le livrable l'est » ; une étape ne se lance que si la précédente est verte), § 3.1, § 3.2 (le fichier de services refusé par la porte 4), § 4.2 (ligne `nunki verify` du tableau des verbes : « Reprenable : son état est persisté à chaque transition » ; « Pourquoi un seul verbe » : « `verify` ne pousse jamais, ne merge jamais, n'accepte aucun risque » ; « L'état de `nunki` est persisté, et verrouillé » ; « Les services et le lancement de l'application »), § 4.3 (le contrat de run, les contrôles de vie, le kill switch, le garde-fou de durée, les causes du harnais, les fenêtres de l'abonnement, « Chaque mission a son moniteur »), § 4.4 (les portes 1 à 8, « Une campagne, puis une contre-épreuve », « Absente ou illisible, la porte est `Unplayed` et non rouge »), § 4.5 (le schéma du flux, « absente par déclaration validée », les volets, les tours de sécurité, que BR-334 remplace), § 7 (les plafonds, le verrou d'un fournisseur réel) ; périmètre 3, 5, 6, 8 et 9. Amélioré par les périmètres 16, 17 et 19 : règles des rôles, portes de mesure, évaluation face à la spécification, exécution des critères. *Propositions de SRC-2*, gardées (décideur, 2026-12-22, Q2.74 a) : la porte d'acceptation et le relecteur bloquant (SRC-2 « En bref » 3 et 4, « Nouveau dans ce brouillon » 3 et 4, § 4.2) ; OD-7 a, OD-9 a, OD-10 a et OD-13 a (décideur, 2026-12-22, Q2.73 a) ; OD-11, OD-22. Q2.65 a (décideur, 2026-12-22) : tout changement du code de production a son tour de sécurité. Décideur : Q2.1 a et Q2.2 a (les agents et les contrôles automatiques sont des étapes de ce cas), 2026-12-15 ; Q2.7 a et Q2.14 a, 2026-12-17 ; Q2.21 a et Q2.22 a, 2026-12-19. Q1.15 a : la fin d'un run du codeur est relue pour les causes du harnais, comme le fait le code ; la phrase contraire de SRC-1 § 4.3 est périmée. SRC-1 § 4.3 à § 4.5 rendaient la mission à l'humain à chaque arrêt ; décideur, 2026-12-21, Q2.34, et 2026-12-22, Q2.35 a, Q2.36 a, Q2.37 a, Q2.41 c, Q2.48 a, Q2.49 b, Q2.50 a, Q2.52 a. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après UC-28 : le constat qu'aucun agent ne ferme. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : le moteur de conteneurs muet, le moniteur arrêté sur une erreur, et le fournisseur libéré à l'arrêt. *Révisé le 2026-12-22* (décideur, Q2.60 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : l'état illisible est un problème majeur. *Révisé le 2026-12-22* (décideur, Q2.70, Q2.75, Q2.76) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : les limites vérifiées pendant un run, l'agent d'évaluation pendant la mission, et le tour de sécurité de ce que change l'intégrateur. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot P (2026-12-22), d’après la seconde relecture critique : la campagne arrêtée à une limite, la mission vérifiée à sa limite, et le dernier lot. *Révisé le 2026-12-23* (décideur, 2026-12-22, Q2.80, Q2.83 b, Q2.84, Q2.87, Q2.88, Q2.89, Q2.91, Q2.92, Q2.93) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : les contrôles de chaque lot, puis ceux de la fonctionnalité finie ; l'agent QA et le lot de correction ; l'interruption et la concurrence à chaque étape de la fin. *Révisé le 2026-12-27* (décideur, OD-58 b) ; *Proposition IA* de l'analyste métier, lot R (2026-12-27), d'après la relecture critique (S4, S7) : les checks des lots, l'attente de la base, et l'écart qui n'est pas une tentative échouée.

### UC-15 — Suivre une mission

- **Statut** : Validé
- **Acteur principal** : Session HQ (SH-2)
- **Objectif** : Savoir à tout moment où en est une mission, ce qu'elle a consommé et quel geste vient ensuite, sans dépendre de sa propre mémoire.
- **Objectifs métier** : BO-1, BO-4
- **Préconditions** : La mission est cadrée (UC-10).
- **Garanties en cas de succès** : La session HQ sait, d'une lecture, l'étape de la mission en un mot, et où en est sa stack ; ce qu'elle a dépensé, face à ses limites, le dernier jugement de son travail, et la dernière mesure des fenêtres de son compte ; si une retenue ou une attente la tient, pourquoi, et jusqu'à quand ; si son moniteur veille ; et quel geste vient ensuite, attendu de qui. Elle peut attendre le prochain arrêt, sans conduire la mission, et savoir s'il attend quelqu'un.
- **Garanties minimales** : Suivre une mission ne change rien à la mission, et n'est jamais refusé pour un verrou. Ce qui n'est pas mesuré est dit « non mesuré », jamais zéro. Ce qui ne se lit pas, ou ne répond pas, est dit tel, jamais « rien en cours ». Le texte écrit par un agent est montré comme du texte, sans pouvoir se faire passer pour une ligne du système.
- **Priorité** : Must (décideur, 2026-12-15, Q2.6) — relâché, une mission arrêtée qui attend quelqu'un attendrait sans que personne le sache : une attente silencieuse (BO-1).
- **Scénario nominal** :
  1. La session HQ demande où en est une mission.
  2. Le système lit l'état de la mission, sans prendre son slot (BR-120).
  3. Le système dit l'étape en un mot, et où en est la stack : ses lots, le lot en cours et sa tentative, ses volets et les lots de correction dépensés sur leurs bornes, la campagne de mutation en vol (BR-337).
  4. Le système dit ce que la mission a dépensé, sorte par sorte, face aux limites de son cadre, le dernier jugement de l'agent code reviewer, s'il y en a eu un (BR-317), et la dernière mesure des fenêtres de son compte (BR-122).
  5. Le système dit si une retenue ou une attente tient la mission, avec sa raison et son échéance, et si son moniteur veille.
  6. Le système dit le geste suivant, et à qui il revient : l'arbitre humain, par son nom (BR-121).
  7. La session HQ demande d'attendre le prochain arrêt de la mission.
  8. Le système attend, sans conduire la mission. À l'arrêt, il rend une ligne : la mission, l'étape, le détail, qui est attendu et pour quoi, ou que personne ne l'est. Chaque sorte d'arrêt a sa propre sortie (BR-124).
- **Extensions** :
  - 1a. Si la session HQ demande la liste des missions, alors le système donne l'étape de chacune en un mot, et seulement celles en cours si elle le demande.
  - 1b. Si la session HQ demande le journal d'un run, alors le système rend le flux du harnais. Une ligne qu'il ne sait pas lire est gardée et marquée. Une ligne qu'il choisit de ne pas montrer est comptée, et le compte est dit une fois (BR-127).
  - 2a. Si une vérification, le moniteur ou un autre geste tient le slot, alors le suivi passe sans attendre (BR-17, BR-120).
  - 2b. Si l'état de la mission ne se lit pas, alors le système le dit, nomme le fichier et la raison, et ne dit jamais que rien ne tourne (BR-123). Il dit que le décideur est attendu, et les deux suites (BR-294, BR-295).
  - 2c. Si le moteur de conteneurs ne répond pas, alors l'état du run est dit inconnu, jamais mort ni fini (BR-19, BR-123).
  - 3a. Si le run est gelé, alors il est dit gelé, jamais en cours ni bloqué (BR-134).
  - 3b. Si la mission n'a pas de spécification, alors le suivi le montre (BR-84).
  - 3c. Si une consigne a été laissée, alors le suivi dit qu'elle attend encore, quel run l'a reçue, ou qui l'a retirée (BR-129, BR-226).
  - 3d. Si un lot a sa pull request, et que la mission n'est pas fusionnée, alors le suivi dit l'état de chacune : ouverte ou fermée, un check rouge, un conflit avec la base, et quand il a été lu. Ce que la forge n'a pas dit est dit non lu (BR-287, BR-308).
  - 4a. Si le harnais ne rend pas une mesure, alors elle est dite non mesurée, jamais zéro, et le suivi dit ce qui borne la mission à la place (BR-324). Un run sans durée est compté à part (BR-122).
  - 5a. Si aucun moniteur ne veille et que la mission n'est pas à un arrêt, alors le système le dit : rien ne fait avancer la mission (BR-124). Il dit si le décideur l'a coupé, ou s'il a disparu et que nunki doit le relancer (BR-222, BR-225).
  - 7a. Si la mission est déjà à un arrêt, alors l'attente rend tout de suite.
  - 7b. Si le délai que la session HQ a donné passe avant un arrêt, alors l'attente rend avec sa propre sortie, et rien ne change (BR-124).
  - 7c. Si l'attente est interrompue (la session HQ la coupe, la machine se met en veille), alors rien ne change dans la mission. L'attente rejouée relit l'état (BR-120).
  - 7d. Si nunki est en train de livrer la mission vérifiée, alors ce n'est pas un arrêt, et l'attente continue. Elle rend à la fin de la livraison : fusionnée, arrêtée avant la fusion, ou pull request fermée sans fusion, chacune avec sa propre sortie (BR-124).
  - 7e. Si la fenêtre du compte est épuisée, alors l'attente le dit avec sa propre sortie, distincte d'une retenue : nunki repart seul, et personne n'est attendu (BR-124, BR-98).
  - 8a. Si le moniteur s'est arrêté sur une erreur (une porte qui n'a pas pu se jouer, une vérification en échec, une campagne perdue), alors l'attente le dit comme un arrêt à part, avec la raison (BR-124). C'est un problème majeur, un état de mission illisible compris (BR-225, BR-294).
  - 8b. Si le dernier mot du moniteur porte sur un état plus ancien que l'état présent, alors l'attente ne le prend pas pour l'état présent (BR-125).
  - 8c. Si le détail porte du texte écrit par un agent, alors ce texte est montré échappé (BR-126).

Source : SRC-1 § 4.2 (tableau des verbes : `nunki mission list [--active]`, `status`, `logs`, `watch`, `wait` ; « Ce que les listes disent » ; « Le verrou ne couvre que les verbes qui changent l'état » : les verbes lecteurs passent toujours), § 4.3 (la consommation mesurée par compte, « non mesuré — jamais zéro » ; « Chaque mission a son moniteur » : « `nunki mission status` dit s'il veille » ; le rendu des journaux : une ligne illisible gardée et marquée, une ligne cachée comptée), § 4.5 (« Savoir quand la mission s'arrête » : la ligne de `nunki mission wait`, une sortie par sorte d'arrêt, la révision de l'état, le texte d'un agent montré échappé), § 7 (ce que chaque mission a dépensé, sorte par sorte ; un run sans durée jamais compté zéro) ; périmètre 7 et 9 ; décideur, 2026-12-19, Q2.22 a (l'absence de spécification affichée). *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-8 et IR-18 : les sorties distinctes, et le sort de chaque consigne. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : le moniteur arrêté sur une erreur, et l'état de la pull request. *Révisé le 2026-12-22* (décideur, Q2.60 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : l'état illisible est un problème majeur. *Révisé le 2026-12-22* (décideur, Q2.70, Q2.75) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : les trois limites, et le dernier jugement. *Révisé le 2026-12-23* (décideur, 2026-12-22, Q2.84, Q2.91, Q2.92) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la stack et ses bornes remplacent les tours de sécurité.

### UC-16 — Être prévenu de chaque arrêt qui attend quelqu'un

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Apprendre, hors de la session HQ et par le canal que le projet choisit, chaque arrêt d'une mission qui attend un geste humain.
- **Objectifs métier** : BO-1
- **Préconditions** : La mission est démarrée (UC-10) : le projet avait donc un canal de notification déclaré à son démarrage (BR-214).
- **Garanties en cas de succès** : Le canal de notification du projet a accepté un message pour l'arrêt. Ce message dit la mission, le cas, la cause, qui est attendu, les gestes possibles, où les faire, et qu'une réponse au message n'en est pas un. L'état de la mission garde que le canal l'a accepté, et quand. Accepté par le canal ne veut pas dire lu : le système ne le prétend jamais.
- **Garanties minimales** : La notification ne décide jamais du sort d'une mission : envoyée, répétée ou échouée, elle laisse la mission arrêtée comme elle l'était. Une notification due n'est jamais perdue en silence : elle part, elle devient sans objet, ou le suivi dit qu'elle n'est pas partie, et pourquoi. Une interruption peut la faire partir deux fois ; le message dit alors le même arrêt. Aucun message ne porte le détail d'un constat de sécurité, un secret, ni un texte écrit par un agent. Un moniteur qui disparaît sans rien dire est relancé par nunki seul, même après un redémarrage de la machine, et la notification due part alors ; en attendant, le suivi montre la disparition (BR-222, BR-225).
- **Priorité** : Must (décideur, 2026-12-22, Q2.42 a) — personne ne regarde l'écran pendant une mission (Q2.34) ; relâché, un problème majeur dont le décideur n'est pas prévenu attendrait en silence, et la mission avec lui. C'était *Should* (décideur, 2026-12-15, Q2.6).
- **Scénario nominal** :
  1. Une mission s'arrête et attend le geste d'un humain. Le système enregistre l'arrêt et, avec lui, la notification due (BR-209, BR-215).
  2. Le système relit l'état de la mission : l'arrêt tient toujours (BR-220).
  3. Le système compose le message : la mission, le cas, la cause, qui est attendu, les gestes possibles et où les faire (BR-211, BR-212).
  4. Le système envoie le message par le canal que le projet a déclaré (BR-213).
  5. Le canal accepte le message. Le système l'enregistre, et le suivi le montre (BR-218).
  6. L'humain attendu, l'arbitre humain ou le décideur (BR-121), apprend l'arrêt, et fait le geste qui lui revient quand il le veut : reprendre la mission (UC-20), la recadrer (UC-11), la pousser (UC-22), fusionner sa fonctionnalité sur la forge, ou la clore (UC-24).
- **Extensions** :
  - 1a. Si nunki sait lever seul ce qui fait attendre la mission (une fenêtre du compte, un harnais, une forge ou un moteur de conteneurs en panne sous son plafond, un check en cours, un fournisseur pris, un environnement à reconstruire, un volet, un lot de correction, un point chez l'agent arbitre), alors ce n'est pas un arrêt à notifier, et rien ne part (BR-210).
  - 1b. Si un humain a lui-même arrêté la mission (une retenue, un gel, le frein d'urgence), alors rien ne part : il le sait déjà (BR-210).
  - 1c. Si la livraison déclarée s'arrête avant la fusion, alors sa fin est un arrêt à notifier : la mission attend le décideur. Ce n'est pas un problème majeur (BR-190, BR-209).
  - 1d. Si une pull request de la mission a été fermée sans fusion, alors la livraison s'arrête, et c'est un arrêt à notifier (BR-285, BR-209).
  - 1e. Si plusieurs missions s'arrêtent en même temps, alors chacune a sa notification. L'échec de l'une ne retient pas les autres (BR-216).
  - 1f. Si le moniteur et une vérification constatent ensemble le même arrêt, alors une seule notification est due (BR-216).
  - 1g. Si le moniteur s'arrête sur une erreur, alors c'est un problème majeur, et il le notifie avant de s'arrêter (BR-180, BR-209, BR-221).
  - 1h. Si aucun moniteur ne veille parce que le décideur l'a coupé, alors la vérification qui constate l'arrêt envoie elle-même la notification (BR-221).
  - 1i. Si le moniteur a disparu sans rien dire, alors nunki le constate et le relance seul, et la notification restée due part (BR-215, BR-225). En attendant, le suivi dit qu'aucun moniteur ne veille, et si une notification reste due (BR-222).
  - 1j. Si l'état de la mission ne se lit pas ou ne s'écrit pas, et que le moniteur s'arrête pour cela, alors c'est un problème majeur (BR-294), et la notification part quand même. Elle dit que l'état ne se lit pas ou ne s'écrit pas, et peut partir deux fois (BR-215).
  - 2a. Si l'arrêt est levé avant l'envoi, alors rien ne part : la notification est sans objet (BR-220).
  - 2b. Si le système est interrompu avant l'envoi (la machine s'endort, le processus disparaît), alors la notification reste due, et part à la reprise (BR-215).
  - 3a. Si la cause est un constat de sécurité, alors le message dit seulement qu'un constat de sécurité est à trancher (BR-212).
  - 4a. Si le canal a été retiré de la configuration du projet pendant la mission, alors la mission continue. Une notification due reste due : l'essai a échoué, faute de canal, et suit 5a. Un canal déclaré avant le plafond la fait partir à l'essai suivant ; le suivi dit l'absence (BR-217, BR-218).
  - 4b. Si la configuration du projet ne se lit pas au moment de l'envoi, alors l'essai a échoué, et suit 5a : ce n'est jamais lu comme une absence de canal (BR-217).
  - 5a. Si le canal échoue ou ne répond pas, alors le système réessaie, jusqu'à un plafond. Au-delà, il abandonne la notification, et le suivi le dit (BR-217, BR-218). La mission reste arrêtée comme elle l'était (BR-219).
  - 5b. Si le système est interrompu entre l'envoi et l'enregistrement, alors la notification repart à la reprise. Le message dit le même arrêt (BR-215).
  - 6a. Si l'humain attendu ne réagit pas, alors la mission reste arrêtée, sans limite de durée. Aucune règle ne tranche à sa place, et le message accepté n'est pas répété (BR-219).
  - 6b. Si quelqu'un répond par le canal, alors cette réponse n'est jamais un geste sur la mission (BR-219). Le message l'avait dit (BR-211).

Source : *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : SRC-2 « En bref » 11, « Nouveau dans ce brouillon » 7, § 4.7 ; OD-2 b (décideur, 2026-12-22, Q2.73 a) ; liste C du périmètre (notifier, sans imposer de canal). Existant voisin : SRC-1 § 4.5 (« Savoir quand la mission s'arrête »). De SRC-2 § 4.7 sont repris : le canal déclaré par le projet, dont l'envoi part de l'hôte, aucun canal imposé, un message qui dit la mission, la raison et le geste, et un échec consigné qui n'arrête rien de plus. Ses sept cas d'arrêt sont remplacés par les problèmes majeurs et les autres arrêts qui attendent un humain (BR-209). Décideur, 2026-12-21, Q2.34 (il ne reste pas derrière son écran) ; 2026-12-22, Q2.36 a (« Il ne t'appelle que sur un problème majeur »), Q2.37 a (les quatre cas), Q2.42 a (*Must*), Q2.51 b (sans canal, aucun démarrage), Q2.52 a (le moniteur disparu est relancé) ; BR-179 à BR-181, BR-190 et BR-196. *Proposition IA* : la notification due enregistrée avec l'arrêt, la reprise après une interruption, les essais bornés, ce que le message ne dit jamais, et qui envoie. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-15 : où se fait le geste, et la réponse qui n'en est pas un. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-254 et BR-255 : les arrêts d'un plan. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : le moteur muet, le moniteur arrêté sur une erreur, et le démarrage repris par le plan. *Révisé le 2026-12-22* (décideur, Q2.53 a, Q2.60 a, Q2.63 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : l'humain attendu, qui peut être l'arbitre humain, et l'état illisible. *Révisé le 2026-12-22* (décideur, Q2.77) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : la session HQ ne freine plus d'elle-même. *Révisé le 2026-12-23* (décideur, Q2.94 a) : sans plan de missions, ses arrêts n'existent plus ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : le lot de correction, que nunki ouvre seul.

### UC-17 — Intervenir sur un agent en cours

- **Statut** : Validé
- **Acteur principal** : Session HQ (SH-2)
- **Objectif** : Donner une consigne au codeur, geler un agent, l'arrêter ou le tuer, sans perdre le travail de la mission.
- **Objectifs métier** : BO-4
- **Préconditions** : La mission est démarrée (UC-10). La session HQ ne retient, ne gèle, ne freine et ne reprend que sur l'ordre d'un humain nommé, dont le geste porte le nom (BR-288). Un humain peut toujours freiner lui-même (BR-128).
- **Garanties en cas de succès** : Le geste a pris effet, et l'état de la mission le dit : la consigne est déposée pour le run suivant du codeur ; ou les conteneurs du slot sont gelés tels quels ; ou la mission est retenue, avec sa raison et son auteur, et le run en cours va à sa fin, ou finit son tour ; ou le conteneur de l'agent est tué, et la mission retenue. Le dossier de la mission et le travail commité restent. La reprise remet la mission exactement où elle était.
- **Garanties minimales** : Ces gestes passent toujours, verrou du slot ou pas, depuis n'importe quel terminal, même quand la session HQ est morte. Une retenue demandée est toujours enregistrée, même quand l'interruption du run échoue, et aucune écriture concurrente ne l'efface. Un geste qui n'a pas pu agir sur un conteneur le dit, et ne dit jamais avoir agi. Aucun geste ne perd le travail commité ni le dossier de la mission. Un geste que la session HQ fait sur l'ordre du décideur compte comme une intervention (décideur, 2026-12-15, Q2.5 a).
- **Priorité** : Must (décideur, 2026-12-15, Q2.6) — ce sont les gestes de contrôle de l'humain sur un agent ; relâché, un agent qui fait du tort continue jusqu'à sa borne sans que l'humain puisse l'arrêter : un dommage irrattrapable (BO-4).
- **Scénario nominal** :
  1. La session HQ laisse une consigne pour le run suivant du codeur.
  2. Le système dépose la consigne, datée et signée de son auteur, dans le fichier de suivi de la mission, que le codeur lit en premier.
  3. La session HQ retient la mission, avec sa raison, et demande d'interrompre tout de suite le tour en cours.
  4. Le système enregistre la retenue, avec sa raison et son auteur. Il demande à l'agent de finir son tour proprement, pour qu'il écrive son bloc de reprise.
  5. Le système ne lance plus aucun run ni aucune campagne pour la mission. Il montre la retenue et sa raison partout où il montre la mission.
  6. La session HQ reprend la mission, sur l'ordre d'un humain qu'elle nomme.
  7. Le système lève la retenue (BR-136). La vérification suivante relit le run interrompu sans consommer de tentative, puis lance le run suivant ; le premier du codeur lit la consigne (BR-129, BR-133).
- **Extensions** :
  - 1a. Si la consigne est vide, alors le système la refuse, et ne dépose rien (BR-129).
  - 1b. Si la mission n'a pas encore de run, alors la consigne est déposée, et le premier run la lit (BR-129).
  - 1c. Si la session HQ retire une consigne qu'aucun run n'a reçue, alors aucun run ne la reçoit, et le suivi garde la trace du retrait (BR-226).
  - 1d. Si la session HQ retire une consigne qu'un run a déjà reçue, alors le système refuse, et nomme ce run. Une consigne déjà reçue ne se retire pas (BR-226).
  - 3a. Si la session HQ retient la mission sans raison, alors le système refuse, et ne retient rien (BR-130).
  - 3b. Si la session HQ retient la mission sans demander d'interrompre, alors le run en cours va à sa fin, et rien ne le suit (BR-119).
  - 3c. Si aucun run ne tourne, alors la retenue est enregistrée quand même, et l'état dit que rien n'a été interrompu (BR-119, BR-131).
  - 3d. Si la session HQ gèle l'agent au lieu de retenir la mission, alors le système gèle l'agent, sa preuve et le pare-feu, tels quels. Rien n'est perdu. Un run gelé est dit gelé, jamais en cours ni bloqué, et la vérification n'en conclut rien (BR-134).
  - 3e. Si la session HQ serre le frein d'urgence, sur l'ordre d'un humain, alors le système retient la mission et tue tout de suite le conteneur de l'agent. La tentative en cours est échouée. Aucun run ne repart avant qu'un humain reprenne la mission, ou l'ordonne à la session HQ ; le run suivant repart alors du dernier bloc de reprise écrit (BR-135, BR-288 ; décideur, 2026-12-20, Q2.26 a ; 2026-12-22, Q2.67 a).
  - 3f. Si la mission n'a aucun run, alors le gel et le frein d'urgence sont refusés, et le système dit qu'il n'y a pas de run (BR-134, BR-135).
  - 3g. Si une vérification, le moniteur ou un autre geste tient le slot, alors le geste passe quand même (BR-128).
  - 3h. Si la session HQ est morte, alors le décideur fait le geste lui-même, depuis n'importe quel terminal (BR-128).
  - 3i. Si la session HQ retient la mission, gèle l'agent, serre le frein d'urgence ou reprend la mission, sans nommer l'humain qui l'a ordonné, alors le système refuse, et rien ne change (BR-288).
  - 4a. Si l'interruption du tour échoue (le run est gelé, le moteur de conteneurs ne répond pas), alors la retenue est enregistrée quand même, et le système dit que le tour n'a pas été interrompu (BR-131).
  - 4b. Si une vérification enregistre l'état de la mission pendant que la retenue s'enregistre, alors la retenue tient : aucune écriture ne l'efface (BR-132).
  - 4c. Si le moteur de conteneurs ne répond pas à un gel, à un dégel ou au frein d'urgence, alors le geste échoue, le système le dit, et ne dit jamais avoir agi (BR-19).
  - 6a. Si la mission est gelée, alors la reprise la dégèle exactement là où elle était (BR-136).
  - 6b. Si la mission n'est ni retenue ni gelée, alors la reprise le dit, et ne change rien (BR-136).

Source : SRC-1 § 4.2 (tableau des verbes : `say`, `pause`, `resume`, `stop`, `kill` ; « Le verrou ne couvre que les verbes qui changent l'état » : ces gestes « passent toujours »), § 4.3 (« Les trois gestes de l'humain sur un agent » : ils « s'appliquent au conteneur » et « passent toujours, verrou de slot ou pas, depuis n'importe quel terminal » ; « Un conteneur gelé n'est pas un conteneur qui tourne » ; « `pause` et `stop` laissent le dossier de mission intact et reprenable ; après un `kill`, le lot en cours est une tentative échouée » ; « `stop` dit deux choses, et la première est inconditionnelle » ; « C'est `resume` qui la lève » ; `say` : « il n'y a pas de canal pendant un run »), § 4.5 (la retenue montrée par `status`, `watch`, `wait`, `verify` et le moniteur) ; périmètre 7 ; décideur, 2026-12-15, Q2.5 a ; décideur, 2026-12-20, Q2.26 a (après le frein, la mission reste retenue) et Q2.27 a (l'interruption demandée ne coûte aucune tentative). *Révisé le 2026-12-22* : décideur, Q2.67 a, Q2.77 ; *Proposition IA* de l'analyste métier, lots G (le retrait d'une consigne), K (l'ordre d'un humain pour une retenue ou un gel) et O (le frein d'urgence demande aussi cet ordre). *Révisé le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 : un run finit, et ses contrôles viennent avant le lot suivant ; la consigne va au codeur.

### Règles métier

Les règles de UC-10 à UC-17. UC-13 est mis de côté (Q2.94 a), avec BR-251 à BR-255, BR-284, BR-310 et BR-315. BR-328 à BR-337 décrivent la stack : l'ordre et la branche des lots, l'intégration de la base, l'agent QA, le lot de correction, les contrôles de sécurité, et ce qu'en dit le suivi. BR-316 dit comment les limites et les jugements se complètent ; BR-317 à BR-325 en découlent. UC-11 applique aussi BR-17, BR-59, BR-62, BR-66, BR-69, BR-72, BR-75, BR-99, BR-109, BR-136, BR-148, BR-181, BR-195, BR-241, BR-328 et BR-332. UC-10 applique aussi BR-59 (UC-8), BR-241 (UC-9), BR-19 et BR-47 (UC-2), et BR-223 et BR-301 (UC-3). UC-14 applique aussi BR-17, BR-18, BR-19, BR-23, BR-24, BR-223 et BR-299 à BR-303 (UC-2, UC-3), BR-62, BR-84 et BR-85 (UC-8), BR-67 et BR-75, et BR-179 à BR-181, BR-184 et BR-187 à BR-189, écrites avec UC-18 et UC-19, comme BR-347, et BR-199, BR-339, BR-345 et BR-346, écrites avec UC-23. UC-15 applique aussi BR-17, BR-19, BR-64 et BR-84. UC-16 applique aussi BR-64, BR-99, BR-118, BR-121 et BR-124, et BR-179 à BR-181, BR-190 et BR-196, écrites avec d'autres cas. UC-17 applique aussi BR-19, et BR-119, écrite avec UC-14. BR-226, écrite avec UC-17, sert aussi UC-15. BR-283 sert aussi UC-20. UC-11 applique aussi BR-118, BR-171 et BR-286 ; UC-15 aussi BR-287 et BR-307 à BR-309, écrites avec UC-24, et BR-303, écrite avec UC-3.

### BR-63 — Un identifiant de mission ne sert qu'à une mission non archivée

- **Statut** : Validé
- **Règle** : Si un identifiant est déjà celui d'une mission du projet qui n'est pas archivée, alors le système doit refuser de cadrer une autre mission sous cet identifiant.
- **Critère de conformité** : deux missions non archivées d'un projet n'ont jamais le même identifiant. Le refus nomme la mission qui le porte, et son dossier ne change pas. Un identifiant redevient libre quand sa mission est archivée, ou que son dossier est supprimé à la main. De deux cadrages simultanés du même identifiant, un seul crée la mission.
- **Exemples** :
  - BR-63.E1 (nominal) — Étant donné aucune mission « m1 » dans le projet, quand le décideur cadre « m1 », alors le dossier de « m1 » est créé au HQ.
  - BR-63.E2 (échec) — Étant donné « m1 » cadrée et non archivée, quand le décideur cadre une autre mission « m1 », alors le cadrage est refusé, nomme « m1 », et le dossier de « m1 » ne change pas.
  - BR-63.E3 (limite) — Étant donné « m1 » archivée, quand le décideur cadre une mission « m1 », alors une nouvelle mission « m1 » est créée.
  - BR-63.E4 (limite) — Étant donné aucune mission « m1 », quand deux cadrages de « m1 » ont lieu en même temps, alors un seul crée « m1 », et l'autre est refusé.
- **Source** : SRC-1 § 4.1 (ligne de la mission : « un identifiant redevient libre quand sa mission est archivée ou que son dossier est supprimé à la main »). Les cadrages simultanés : *Proposition IA*, SRC-1 n'en dit rien.
- **Justification** : un second cadrage sous le même identifiant remplacerait le dossier du premier : son cadre et son journal.
- **Priorité** : Must — relâchée, le cadre et le journal d'une mission seraient remplacés sans que rien ne le dise.
- **Cas d'utilisation** : UC-10

### BR-64 — L'arbitre humain est celui que le décideur nomme, sinon celui qui cadre

- **Statut** : Validé
- **Règle** : Le système doit figer avec le cadre l'arbitre humain que le décideur nomme, et, s'il n'en nomme aucun, celui qui cadre la mission.
- **Critère de conformité** : chaque cadre figé nomme un arbitre humain, et le suivi de la mission s'adresse à lui par son nom. Le système garde d'où vient le nom de celui qui cadre : une identité déclarée, le nom d'auteur que le projet déclare, ou le nom du compte de la machine. L'arbitre humain nommé doit avoir accès au HQ (BR-291). Sans aucune source, il dit qu'il ne sait pas, et n'écrit jamais « l'humain » comme un nom.
- **Exemples** :
  - BR-64.E1 (nominal) — Étant donné « Arnaud » qui cadre « m1 » sans nommer d'arbitre humain, quand le cadre est figé, alors l'arbitre humain de « m1 » est « Arnaud », et son suivi s'adresse à lui.
  - BR-64.E2 (limite) — Étant donné « Arnaud » qui cadre « m1 » en nommant « Lea », qui a accès au HQ, quand le cadre est figé, alors l'arbitre humain de « m1 » est « Lea ».
  - BR-64.E3 (limite) — Étant donné aucune identité déclarée, et le nom d'auteur « Arnaud » déclaré dans le projet, quand « Arnaud » cadre « m1 », alors l'arbitre humain est « Arnaud », et le système dit que ce nom vient du nom d'auteur du projet.
- **Source** : SRC-1 § 4.3, « `nunki` sait à qui il rend la main » (« D'où vient le nom est conservé » ; « Rien n'est inventé » ; l'arbitre « vaut par défaut celui qui a cadré la mission, se force avec `nunki mission new --for <nom>`, et se fige avec le reste de l'en-tête »). *Révisée le 2026-12-22* (décideur, Q2.53 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : l'accès au HQ de l'arbitre humain nommé.
- **Justification** : « en attente de l'humain » cesse de suffire dès qu'ils sont deux : un arbitrage pour l'un n'est pas un arbitrage pour l'autre (SRC-1 § 4.3).
- **Priorité** : Should — relâchée, une question irait à la mauvaise personne : coûteux, mais visible, puisque le suivi nomme son destinataire.
- **Cas d'utilisation** : UC-10

### BR-65 — Une identité déclarée illisible ne nomme personne

- **Statut** : Validé
- **Règle** : Si l'identité que le décideur a déclarée existe et ne se lit pas, alors le système doit refuser de cadrer une mission dont il ne nomme pas l'arbitre humain.
- **Critère de conformité** : aucune autre source ne répond à la place d'une identité déclarée illisible. Le refus nomme l'identité déclarée et la raison, et aucun dossier n'est créé. Avec un arbitre humain nommé, le cadrage a lieu. Une identité que le décideur n'a pas déclarée laisse répondre la source suivante.
- **Exemples** :
  - BR-65.E1 (nominal) — Étant donné une identité déclarée « Arnaud », qui se lit, quand il cadre « m1 », alors l'arbitre humain de « m1 » est « Arnaud ».
  - BR-65.E2 (échec) — Étant donné une identité déclarée qui ne se lit pas, quand le décideur cadre « m1 » sans nommer d'arbitre humain, alors le cadrage est refusé, nomme l'identité déclarée et la raison, et aucun dossier n'est créé.
  - BR-65.E3 (limite) — Étant donné la même identité illisible, quand le décideur cadre « m1 » en nommant « Lea », alors « m1 » est cadrée, et son arbitre humain est « Lea ».
- **Source** : SRC-1 § 4.3 (« Un `me.yaml` qui existe et ne se lit pas ne nomme personne, et aucune autre source ne répond à sa place » ; « `nunki mission new` sans `--for` refuse plutôt que de cadrer une mission sans arbitre »).
- **Justification** : l'humain a dit qui il est. Le nom d'une autre source serait celui de quelqu'un d'autre (SRC-1 § 4.3).
- **Priorité** : Must — relâchée, une mission aurait pour arbitre humain quelqu'un d'autre que celui qui l'a cadrée, sans que rien ne le dise.
- **Cas d'utilisation** : UC-10

### BR-66 — Un prototype n'a ni services, ni surface exposée, ni agent security

- **Statut** : Validé
- **Règle** : Si le niveau d'exigence d'une mission est le prototype, alors le système doit refuser un cadre qui déclare des services, une surface exposée ou l'agent security.
- **Critère de conformité** : le refus a lieu au cadrage, au démarrage et au recadrage. Il nomme le niveau d'exigence et ce qu'il refuse. Aucune mission prototype démarrée n'a de services, de surface exposée ni d'agent security ; elle n'a pas non plus d'agent code reviewer ni d'agent QA (BR-323). Une mission qui expose une surface appelle l'agent security : elle se cadre au niveau standard au moins, et le refus le dit.
- **Exemples** :
  - BR-66.E1 (nominal) — Étant donné un cadre prototype sans services, avec la seule sécurité mécanique, quand le décideur cadre « m1 », alors le cadre est accepté.
  - BR-66.E2 (échec) — Étant donné un cadre prototype qui déclare le service « db », quand le décideur cadre « m1 », alors le cadrage est refusé, et nomme le prototype et « db ».
  - BR-66.E3 (échec) — Étant donné « m1 » cadrée en prototype, puis un agent security ajouté à son cadre, quand le décideur démarre « m1 », alors le démarrage est refusé, et dit pourquoi.
  - BR-66.E4 (limite) — Étant donné un cadre au niveau standard qui déclare le service « db », quand le décideur cadre « m1 », alors le cadre est accepté.
  - BR-66.E5 (échec) — Étant donné un cadre prototype qui déclare une surface exposée, quand le décideur cadre « m1 », alors le cadrage est refusé, et dit qu'une telle mission demande l'agent security.
- **Source** : SRC-1 § 2 (ligne `rigor` : « Un `prototype` est la forme code seul par construction : `mission new`, le démarrage et le recadrage refusent des services ou l'agent sécurité à côté de lui »), § 4.5 (« Un `prototype` ne joue aucun tour ») ; OD-28 a (décideur, 2026-12-22, Q2.73 a) : l'obligation de l'agent sécurité l'emporte sur le niveau. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.88) : un contrôle de sécurité par lot ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après BR-334 : plus de tours.
- **Justification** : un prototype ne joue aucun contrôle par un agent. Des services ou un agent security à côté de lui donneraient un vert qui n'a rien vérifié.
- **Priorité** : Must — relâchée, une mission rendrait un vert creux sur des services ou une sécurité que rien n'a joués.
- **Cas d'utilisation** : UC-10

### BR-67 — Chaque mission a trois limites, figées dans son cadre

- **Statut** : Validé
- **Règle** : Le système doit figer dans le cadre de chaque mission ses trois limites : un budget de tokens, un nombre d'essais et un temps de travail.
- **Critère de conformité** : aucune des trois n'est facultative. Le budget compte les tokens de tous les agents de la mission, jugements compris, les quatre sortes additionnées. Les essais sont les tentatives de chaque lot (BR-95), ses volets (BR-109), et les lots de correction (BR-333). Le temps de travail compte la durée des runs et des campagnes, pas l'horloge : ni une attente, ni un gel, ni le temps où la mission est retenue ou rendue n'y entrent. Chaque valeur vient du cadre, sinon de la configuration du projet, sinon de nunki : trois tentatives, [seuil à fixer] volets par lot (OD-56), trois lots de correction, un budget de [seuil à fixer] tokens et [seuil à fixer] heures de travail (OD-53). Le cadre montré dit chaque valeur, et d'où elle vient (IR-5). Un budget ou un temps de travail nul ou illisible fait refuser le cadre ; il n'est jamais lu comme « sans limite ». Une limite se change par un recadrage (UC-11). Atteinte, elle suit BR-99, BR-95, BR-109 ou BR-333. Les runs se comptent et se montrent, mais ne sont pas une limite. Les fenêtres de l'abonnement non plus : nunki en attend la remise à zéro (BR-98).
- **Exemples** :
  - BR-67.E1 (nominal) — Étant donné un cadre qui fixe un budget de 50 millions de tokens, 10 heures de travail, trois volets par lot et trois lots de correction, quand le décideur démarre « m1 », alors le cadre figé de « m1 » porte ces limites.
  - BR-67.E2 (limite) — Étant donné ni le cadre ni le projet qui ne déclarent de temps de travail, quand « m1 » démarre, alors son cadre figé porte la valeur par défaut de nunki, dite comme telle.
  - BR-67.E3 (limite) — Étant donné une configuration du projet qui fixe 10 heures de travail, et un décideur qui en écrit 15 dans le cadre de « m1 », quand il démarre « m1 », alors la limite figée est de 15 heures.
  - BR-67.E4 (échec) — Étant donné un cadre qui dit un budget de zéro token, quand le décideur démarre « m1 », alors le démarrage est refusé, et nomme cette valeur.
- **Source** : décideur, 2026-12-22, Q2.70 (« en quantitatif on a 1) budget, 2) nombre de tours, 3) temps de travail. Au fil des essais on fera du tuning pour trouver les bonnes valeurs »). SRC-1 § 7 (« `max_tokens` compte les quatre sortes additionnées » ; `max_work_hours` « compte les heures de travail de l'outil, pas l'horloge »), § 4.3 et § 4.5 (trois tentatives, trois volets). La règle s'écarte de SRC-1 § 7, où `max_runs`, `max_tokens` et `max_work_hours` sont « facultatifs et sans valeur par défaut ». *Proposition IA* de l'analyste métier, lot O (2026-12-22) : `max_runs` n'est pas repris, puisque les tentatives et les volets bornent déjà les runs ; la valeur nulle refusée ; le gel hors du temps de travail. Aucune source ne chiffre le budget ni le temps par défaut. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.92) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : les lots de correction comptent dans les essais, et les volets se comptent par lot.
- **Justification** : une limite absente est une mission que rien n'arrête. La nuit, personne ne regarde ce qu'elle dépense.
- **Priorité** : Must — relâchée, une mission dépenserait sans fin la fenêtre du compte, sans que personne le voie (BO-4).
- **Cas d'utilisation** : UC-10, UC-14

### BR-68 — Une mission ne démarre que sur le cadre que le décideur a relu et validé

- **Statut** : Validé
- **Règle** : Le système ne doit démarrer une mission que sur un cadre que le décideur a validé, tel qu'il l'a relu.
- **Critère de conformité** : aucune mission n'a de slot ni de run sans un cadre validé et figé. Valider le cadre est le geste qui démarre la mission. Le décideur est reconnu à son nom déclaré (BR-289). La validation porte sur le cadre que le système a montré au décideur : tout ce qu'elle fige (UC-10), le découpage en lots et la spécification, ou son absence, compris. Si l'un de ces éléments a changé depuis, le démarrage est refusé. Le refus dit ce qui a changé, et montre le cadre présent. Rien n'est figé, et aucun run ne part. Un cadre que le système n'a jamais montré n'a pas été relu : il est montré, et le démarrage refusé de même. Un démarrage rejoué se compare de même tant que rien n'est figé (BR-86) ; une fois le cadre figé, seul lui compte (BR-71).
- **Exemples** :
  - BR-68.E1 (nominal) — Étant donné le cadre de « m1 » relu par le décideur, quand il le valide, alors « m1 » démarre sur ce cadre.
  - BR-68.E2 (échec) — Étant donné « m1 » cadrée et jamais validée, quand le décideur liste les missions, alors « m1 » est dite cadrée et non démarrée, et elle n'a ni slot ni run.
  - BR-68.E3 (échec) — Étant donné le cadre de « m1 » relu avec les lots « L1 » et « L2 », puis un lot « L3 » ajouté à son dossier, quand le décideur valide le cadre qu'il a relu, alors le démarrage est refusé, nomme « L3 », et « m1 » reste non démarrée.
  - BR-68.E4 (limite) — Étant donné « m1 », dont le cadre a été relu, puis sa spécification changée sur la base, quand le décideur le valide, alors le démarrage est refusé, et dit que la spécification a changé.
- **Source** : SRC-1 § 2 (« L'en-tête de `MISSION.md`, validé par l'humain avant le lancement »), § 4.1 (ligne « le bloc structuré de `MISSION.md` » : « fige dans son état à la validation humaine ») ; BO-4. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-11 : le cadre figé est celui que le décideur a relu, comme BR-74 et BR-146 le font pour un rendu et pour une liste. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-244 et BR-255 : la mission d'un plan. *Révisée le 2026-12-22* (décideur, Q2.56 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la validation du plan vaut pour chaque cadre. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.93 a, et 2026-12-23, Q2.94 a) : le découpage se valide avec le cadre, en un seul geste, et le plan de missions est mis de côté.
- **Justification** : le cadre validé est ce qui borne la mission. Un cadre que personne n'a validé ne borne rien. Un cadre changé après la relecture n'est plus celui que le décideur a accepté.
- **Priorité** : Must — relâchée, une mission partirait sur un cadre que personne n'a validé (BO-4).
- **Cas d'utilisation** : UC-10

### BR-69 — Un cadre que le système ne peut pas suivre est refusé

- **Statut** : Validé
- **Règle** : Si le cadre d'une mission ne se lit pas, ou n'a aucun lot, alors le système doit refuser de démarrer la mission, et dire pourquoi.
- **Critère de conformité** : le refus nomme ce qui ne se lit pas, ou dit qu'il n'y a aucun lot. Rien n'est figé, et la mission reste non démarrée. Le système ne devine jamais un lot ni un champ.
- **Exemples** :
  - BR-69.E1 (nominal) — Étant donné un cadre qui porte les lots « L1 » et « L2 », quand le décideur démarre « m1 », alors le premier run du codeur part sur « L1 ».
  - BR-69.E2 (échec) — Étant donné un cadre sans aucun lot, quand le décideur démarre « m1 », alors le démarrage est refusé, et dit qu'une mission a besoin d'un lot au moins.
  - BR-69.E3 (échec) — Étant donné un cadre dont le niveau d'exigence vaut « extreme », quand le décideur démarre « m1 », alors le démarrage est refusé, et nomme ce champ.
- **Source** : SRC-1 § 4.1 (ligne « le bloc structuré de `MISSION.md` » : nunki le « lit, valide et fige » ; la liste des lots « donne « un run par lot » »).
- **Justification** : sans lot, il n'y a pas de run à lancer. Un champ deviné ferait un cadre que personne n'a validé.
- **Priorité** : Must — relâchée, une mission partirait sur un cadre deviné, sans que rien ne le dise.
- **Cas d'utilisation** : UC-10

### BR-70 — Une mission ne démarre qu'une fois

- **Statut** : Validé
- **Règle** : Si une mission est déjà démarrée, alors le système doit refuser de la démarrer de nouveau, sans rien changer.
- **Critère de conformité** : une mission a au plus un démarrage : un cadre figé, un slot, un premier run. Le refus nomme la mission démarrée. De deux démarrages simultanés d'une même mission, un seul la démarre ; l'autre ne fige rien, ne crée aucun slot et ne lance aucun run. Changer le cadre d'une mission démarrée passe par le recadrage (UC-11).
- **Exemples** :
  - BR-70.E1 (nominal) — Étant donné « m1 » cadrée et non démarrée, quand le décideur la démarre, alors « m1 » démarre.
  - BR-70.E2 (échec) — Étant donné « m1 » démarrée, quand le décideur la démarre de nouveau, alors le démarrage est refusé, et le cadre figé, le slot et le run de « m1 » ne changent pas.
  - BR-70.E3 (limite) — Étant donné « m1 » cadrée et non démarrée, quand deux démarrages de « m1 » ont lieu en même temps, alors un seul démarre « m1 », et « m1 » n'a qu'un slot.
- **Source** : SRC-1 § 4.1 (règle 3 : « Changer la forme d'une mission en cours est un geste du HQ, par un verbe (`nunki mission reframe`) ») ; décideur, 2026-12-17, Q2.7 a (le slot neuf, créé au démarrage).
- **Justification** : *Proposition IA* pour les démarrages simultanés, dont SRC-1 ne dit rien. Depuis Q2.7, chaque démarrage crée un slot : deux démarrages d'une même mission feraient deux slots, et deux codeurs sur la même branche.
- **Priorité** : Must — relâchée, deux codeurs travailleraient la même mission dans deux slots, sans que rien ne le montre.
- **Cas d'utilisation** : UC-10

### BR-71 — Une mission suit son cadre figé, jamais son dossier

- **Statut** : Validé
- **Règle** : Le système doit conduire une mission sur le cadre figé à sa validation, jamais sur le cadre que porte son dossier.
- **Critère de conformité** : le cadre figé est, à l'identique, celui que le décideur a relu (BR-68). Un changement venu entre la relecture et la validation n'est donc jamais figé : il fait refuser le démarrage. Après la validation, un changement du cadre dans le dossier de la mission ne change rien à ce que la mission lève, lance ou juge. Seul le recadrage change le cadre figé (UC-11). Le suivi montre le cadre figé.
- **Exemples** :
  - BR-71.E1 (nominal) — Étant donné « m1 » validée avec les lots « L1 » et « L2 », quand ses runs se lancent, alors ce sont ceux de « L1 » et de « L2 ».
  - BR-71.E2 (limite) — Étant donné « m1 » démarrée, quand un lot « L3 » est ajouté au cadre de son dossier, alors « m1 » garde les lots « L1 » et « L2 », et son suivi le montre.
  - BR-71.E3 (limite) — Étant donné « m1 » démarrée au niveau critique, quand son dossier passe le niveau d'exigence à prototype, alors « m1 » reste au niveau critique.
- **Source** : SRC-1 § 4.1 (règle 2 : « `nunki` ne relit jamais l'en-tête du dossier pendant la mission. Il le fige dans son état […], et c'est cette copie figée qui génère chaque Compose et chaque liste blanche » ; règle 3 : « jamais une édition du fichier »). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-11 : le cadre figé est celui qui a été relu.
- **Justification** : un cadre relu en cours de mission changerait sous un agent qui travaille, sans que le décideur l'ait validé.
- **Priorité** : Must — relâchée, le périmètre d'une mission changerait en cours de route sans validation, et rien ne le dirait.
- **Cas d'utilisation** : UC-10

### BR-86 — Un démarrage se fait en entier, ou pas du tout

- **Statut** : Validé
- **Règle** : Si un démarrage est interrompu, alors le système doit laisser la mission non démarrée, ou démarrée en entier.
- **Critère de conformité** : après une interruption, la mission est non démarrée, sans cadre figé ni run, ou démarrée, avec son cadre figé, son slot et son premier run ; jamais entre les deux. Le démarrage rejoué reprend où il s'est arrêté : il ne crée pas de second slot, et ne lance pas de second codeur. Un démarrage rejoué n'est pas un second démarrage (BR-70).
- **Exemples** :
  - BR-86.E1 (nominal) — Étant donné un démarrage de « m1 » que rien n'interrompt, quand il finit, alors « m1 » est démarrée, avec son cadre figé, son slot et son premier run.
  - BR-86.E2 (limite) — Étant donné un démarrage de « m1 » que la veille de la machine interrompt après la création du slot et avant le premier run, quand le décideur démarre « m1 » de nouveau, alors le démarrage reprend dans ce même slot, et lance un seul run du codeur.
  - BR-86.E3 (limite) — Étant donné un démarrage de « m1 » interrompu juste après le lancement du premier run, avant que le démarrage soit enregistré, quand le décideur démarre « m1 » de nouveau, alors aucun second codeur n'est lancé, et « m1 » est démarrée avec ce premier run.
- **Source** : décideur, 2026-12-19, Q2.23 (« Le démarrage se fait en entier ou pas du tout. Relancé, il reprend sans créer un second slot ni un second codeur »).
- **Justification** : un démarrage à moitié fait laisserait un codeur sans mission enregistrée, ou un slot que rien ne nomme. Le recommencer de zéro ferait deux slots ou deux codeurs.
- **Priorité** : Must — relâchée, deux codeurs travailleraient la même mission, ou un codeur tournerait sans que nunki le sache.
- **Cas d'utilisation** : UC-10

### BR-72 — Le fichier de services se lit au commit de la base d'où part la mission

- **Statut** : Validé
- **Règle** : Le système doit lire le fichier de services d'une mission au commit de la base d'où elle part, par le miroir, jamais dans l'arbre ni dans les commits de la mission.
- **Critère de conformité** : le rendu montré, approuvé et levé est celui du fichier à ce commit, que l'hôte a enregistré. Ne changent ni ce fichier, ni son rendu approuvé : un changement dans l'arbre du slot, un commit de la mission, ou l'intégration de la base en haut de la stack (BR-330).
- **Exemples** :
  - BR-72.E1 (nominal) — Étant donné un fichier de services qui déclare « db » au commit de la base d'où part « m1 », quand le décideur demande les services de « m1 », alors le rendu montre « db ».
  - BR-72.E2 (limite) — Étant donné un service « cache » ajouté au fichier dans l'arbre du slot de « m1 », sans commit, quand le décideur demande les services de « m1 », alors le rendu ne montre pas « cache ».
  - BR-72.E3 (limite) — Étant donné « m1 » démarrée, et la base intégrée en haut de la stack, où le fichier a changé, quand le système lève les services de « m1 », alors le rendu est celui du commit d'où part « m1 ».
- **Source** : SRC-1 § 3.2 (ligne du fichier de services : « il est lu au commit d'où part la branche de la mission, par le miroir, jamais dans l'arbre ni dans les commits de la branche »), § 4.2 (« Les services et le lancement de l'application », règle 1 : « là où son `HEAD` rejoint la base que l'hôte a enregistrée »). *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après BR-330 : l'intégration de la base n'y change rien.
- **Justification** : le fichier est à l'humain. Ce qui se lit dans l'arbre ou dans une branche n'est pas ce que l'humain a écrit sur la base.
- **Priorité** : Must — relâchée, une mission lèverait des services que l'humain n'a pas écrits, sans que rien ne le montre.
- **Cas d'utilisation** : UC-12

Qu'un commit de la branche qui touche le fichier de services soit refusé appartient à la porte de périmètre : c'est BR-102, de UC-14.

### BR-73 — Un fichier de services hors du modèle est refusé en entier

- **Statut** : Validé
- **Règle** : Si le fichier de services porte ce que le modèle des services ne prévoit pas, alors le système doit le refuser en entier, en nommant ce qui sort du modèle.
- **Critère de conformité** : aucun rendu n'est tiré d'un fichier refusé : rien n'est montré, ni approuvé, ni levé. Le refus nomme ce qui sort du modèle, et sa ligne quand il la connaît. Le rendu ne porte que ce que le modèle prévoit, et rien n'y est interpolé.
- **Exemples** :
  - BR-73.E1 (nominal) — Étant donné un fichier qui ne déclare, pour « db », qu'une image, des variables écrites en clair et un contrôle de santé, quand le décideur demande les services, alors le système montre son rendu et son empreinte.
  - BR-73.E2 (échec) — Étant donné un fichier qui porte une clé de premier niveau que le modèle ne prévoit pas, quand le décideur demande les services, alors le fichier est refusé en entier, la clé est nommée, et aucun rendu n'est montré.
- **Source** : SRC-1 § 3.2 (« il est relu dans un modèle fermé dont `nunki` émet son propre rendu (aucune clé hors modèle, aucune interpolation […]) »), § 4.2 (règle 1 : toute autre clé « refusent le fichier entier, en le nommant »).
- **Justification** : ce que l'humain approuve doit être ce qui est levé. Un fichier lu en partie, ou interprété au lancement, lèverait autre chose que le rendu montré.
- **Priorité** : Must — relâchée, une mission lèverait ce que le rendu approuvé ne montrait pas.
- **Cas d'utilisation** : UC-12

### BR-74 — L'approbation porte sur le rendu montré, tel qu'il est encore

- **Statut** : Validé
- **Règle** : Le système doit refuser d'approuver une empreinte qui n'est pas celle du rendu tel qu'il est au moment de l'approbation.
- **Critère de conformité** : une approbation nomme l'empreinte d'un rendu que le système vient de lire. Si le fichier a changé depuis que le rendu a été montré, l'approbation est refusée, et le refus montre l'empreinte actuelle. Rien n'est gardé.
- **Exemples** :
  - BR-74.E1 (nominal) — Étant donné le rendu montré avec l'empreinte « a1b2 », quand le décideur approuve « a1b2 », alors l'approbation est gardée.
  - BR-74.E2 (échec) — Étant donné le rendu « a1b2 » montré, puis le fichier changé sur la base, dont le rendu a l'empreinte « c3d4 », quand le décideur approuve « a1b2 », alors l'approbation est refusée, et le refus montre « c3d4 ».
  - BR-74.E3 (échec) — Étant donné aucun rendu d'empreinte « ffff », quand le décideur approuve « ffff », alors l'approbation est refusée.
- **Source** : SRC-1 § 4.2 (règle 1 : « approuvé (`nunki services --approve <empreinte>`, refusé si le rendu a changé depuis qu'il a été montré) »).
- **Justification** : ce qui est approuvé doit être ce qu'un humain a lu.
- **Priorité** : Must — relâchée, une approbation couvrirait un rendu que personne n'a lu.
- **Cas d'utilisation** : UC-12

### BR-75 — Un rendu non approuvé ne lève aucun service

- **Statut** : Validé
- **Règle** : Si le rendu des services d'une mission n'est pas approuvé, alors le système ne doit lever aucun de ses services.
- **Critère de conformité** : au démarrage, le système ne démarre rien, et montre le rendu à approuver. À la vérification, c'est un problème majeur, un cas que les règles déclarées d'avance ne couvrent pas (BR-180) : la mission est rendue à l'arbitre humain, sans consommer de tentative. Seul le décideur approuve (BR-77) : la remise le dit attendu, par son nom. Elle nomme le fichier et l'empreinte, et la reprise rejoue le même rôle, à la même tentative. Au contrôle de la mission, la ligne des services est rouge. Un fichier absent au commit de la base d'où part la mission, qui n'y est pas un fichier texte, ou un commit introuvable, ne donne aucun rendu : il n'y a rien d'approuvé. Une mission sans services ne demande aucune approbation.
- **Exemples** :
  - BR-75.E1 (nominal) — Étant donné un rendu approuvé, et « m1 » qui déclare des services, quand le décideur démarre « m1 », alors le démarrage continue.
  - BR-75.E2 (échec) — Étant donné un rendu non approuvé, et « m1 » qui déclare des services, quand le décideur démarre « m1 », alors rien ne démarre, et le système montre le rendu à approuver.
  - BR-75.E3 (échec) — Étant donné « m1 » démarrée, dont le rendu n'est plus approuvé, quand la vérification doit lever ses services, alors c'est un problème majeur, « m1 » est rendue à l'arbitre humain, et aucune tentative n'est consommée.
  - BR-75.E4 (limite) — Étant donné « m1 » sans services, quand le décideur la démarre, alors aucune approbation n'est demandée.
  - BR-75.E5 (échec) — Étant donné un rendu non approuvé pour « m1 », quand le décideur contrôle « m1 », alors la ligne des services est rouge.
  - BR-75.E6 (échec) — Étant donné un fichier de services absent du commit de la base d'où part « m1 », qui déclare des services, quand le décideur démarre « m1 », alors rien ne démarre, et le système nomme le fichier et le commit.
- **Source** : SRC-1 § 4.2 (règle 1 : « Un rendu que personne n'a approuvé ne lève aucun service et rend la mission à l'humain » ; « Une mission dont l'intégrateur ou l'agent de sécurité lèvera ce profil pose la question à son lancement » ; « `nunki mission start` […] ne démarre rien sur un rendu que personne n'a approuvé, qu'il montre »), § 4.5 (« Des services que personne n'a approuvés » : « ne consomme aucune tentative, et `retry` reprend le même rôle à la même tentative » ; « `nunki check --mission` en fait une ligne rouge »). *Révisée le 2026-12-22* (décideur, Q2.37 a, Q2.40 a) : la remise à l'humain de SRC-1 § 4.5 est un problème majeur. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : qui approuve. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.87) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : les services servent au codeur comme à l'agent QA : ce qui compte est que la mission en déclare.
- **Justification** : le fichier de services donne le pouvoir de démarrer des conteneurs. Seul un humain qui a lu le rendu peut le donner.
- **Priorité** : Must — relâchée, une mission lèverait des services qu'aucun humain n'a lus.
- **Cas d'utilisation** : UC-12, UC-10

### BR-76 — Une approbation sert à chaque mission dont le rendu est le même

- **Statut** : Validé
- **Règle** : Quand un rendu est approuvé, le système doit tenir pour approuvé ce même rendu dans chaque mission du projet.
- **Critère de conformité** : une mission dont le rendu a l'empreinte d'un rendu approuvé ne redemande rien. Un rendu dont l'empreinte diffère n'est pas approuvé par elle, même si le fichier ne diffère que d'un caractère.
- **Exemples** :
  - BR-76.E1 (nominal) — Étant donné « a1b2 » approuvé pour « m1 », et la branche de « m2 » qui part d'un commit où le fichier est le même, quand le décideur démarre « m2 », alors aucune approbation n'est demandée.
  - BR-76.E2 (limite) — Étant donné le fichier changé sur la base, et la branche de « m3 » qui part du nouveau commit, de rendu « c3d4 », quand le décideur démarre « m3 », alors le système montre ce rendu, et ne démarre rien sans son approbation.
- **Source** : SRC-1 § 3.2 (« un profil ne lève ce rendu que si un humain en a approuvé l'empreinte »), § 4.2 (règle 1 : ce rendu est « montré, haché, approuvé […] et levé »).
- **Justification** : l'empreinte dit le rendu, pas la mission. Redemander pour un rendu déjà lu apprendrait à approuver sans lire.
- **Priorité** : Should — relâchée, le décideur approuverait le même rendu à chaque mission : coûteux, mais visible.
- **Cas d'utilisation** : UC-12

### BR-77 — Une approbation garde qui l'a donnée, quand, et ce qu'elle approuve

- **Statut** : Validé
- **Règle** : Quand le décideur approuve un rendu, le système doit garder, avec son empreinte, le rendu approuvé, qui l'a approuvé, et quand.
- **Critère de conformité** : la liste des approbations dit ce qui a été approuvé, et pas seulement qu'une chose l'a été. Montrer un rendu déjà approuvé dit qui l'a approuvé, et quand. Une approbation que le système ne sait pas attribuer à un humain nommé est refusée (BR-88). Seul le décideur approuve un rendu, ou en retire l'approbation (BR-87) ; la session HQ le fait sur son ordre. Le système reconnaît le décideur à son nom déclaré (BR-289). L'arbitre humain d'une mission, quand c'est un autre, ne le peut pas : le refus nomme qui le peut.
- **Exemples** :
  - BR-77.E1 (nominal) — Étant donné « Arnaud » qui approuve « a1b2 », quand il liste les approbations, alors il voit « a1b2 », le rendu, son nom et la date.
  - BR-77.E2 (limite) — Étant donné « a1b2 » approuvé par « Arnaud », le décideur, quand « Lea » demande les services d'une mission dont le rendu est « a1b2 », alors le système dit qu'« Arnaud » l'a approuvé, et quand.
  - BR-77.E3 (échec) — Étant donné « Lea », arbitre humain de « m1 » sans être le décideur, quand elle approuve « a1b2 », alors l'approbation est refusée, dit que seul le décideur approuve, et rien n'est gardé.
- **Source** : SRC-1 § 3.2 (ligne du fichier de services : l'empreinte « conservée dans `hq/services.json` » ; « ce que ça ne tient pas : un humain qui approuve sans lire le rendu »), § 4.3 (« D'où vient le nom est conservé »). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : qui approuve. *Révisée le 2026-12-22* (décideur, Q2.62 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : le nom déclaré du décideur.
- **Justification** : *Proposition IA*, tirée de l'existant : SRC-1 garde l'empreinte sans dire quoi d'autre. Garder le rendu et son auteur permet de relire ce qui a été approuvé, et par qui.
- **Priorité** : Should — relâchée, on ne saurait plus qui a approuvé quoi : coûteux, mais visible à la lecture de la liste.
- **Cas d'utilisation** : UC-12

### BR-78 — Les approbations sont hors de portée des agents

- **Statut** : Validé
- **Règle** : Le système doit garder les approbations au HQ, hors de portée de tout agent.
- **Critère de conformité** : aucun conteneur d'agent n'a les approbations, ni en lecture ni en écriture, quel que soit son profil.
- **Exemples** :
  - BR-78.E1 (nominal) — Étant donné « m1 » dont le codeur travaille, quand on cherche les approbations dans son conteneur, alors elles n'y sont pas.
  - BR-78.E2 (limite) — Étant donné l'agent QA de « m1 », lancé avec les services approuvés, quand on cherche les approbations dans son conteneur, alors elles n'y sont pas.
- **Source** : SRC-1 § 3.2 (ligne du fichier de services : « conservée dans `hq/services.json`, jamais monté »). *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.87) : l'agent QA à la place de l'intégrateur.
- **Justification** : une approbation qu'un agent pourrait écrire ne serait plus le geste d'un humain.
- **Priorité** : Must — relâchée, un service serait levé sur une approbation qu'aucun humain n'a donnée, sans que rien ne le montre.
- **Cas d'utilisation** : UC-12

### BR-79 — Des approbations qui ne se lisent pas n'approuvent rien

- **Statut** : Validé
- **Règle** : Si les approbations gardées ne se lisent pas, alors le système doit tenir chaque rendu pour non approuvé.
- **Critère de conformité** : le système nomme le fichier des approbations et la raison. Aucun service n'est levé sur elles, et le démarrage montre le rendu sans rien démarrer. Des approbations encore absentes ne sont pas illisibles : aucune n'a été donnée.
- **Exemples** :
  - BR-79.E1 (nominal) — Étant donné des approbations qui se lisent et portent « a1b2 », quand le décideur démarre « m1 », de rendu « a1b2 », alors le démarrage continue.
  - BR-79.E2 (échec) — Étant donné des approbations qui ne se lisent pas, quand le décideur démarre « m1 », qui déclare des services, alors rien ne démarre, et le système nomme le fichier des approbations et la raison.
- **Source** : SRC-1 § 4.2 (règle 1 : « Un rendu que personne n'a approuvé ne lève aucun service ») ; SRC-3 § 4 (« A check that cannot say "I do not know" will lie »). *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.87) : l'exemple parle de services, et non plus d'une intégration.
- **Justification** : des approbations illisibles ne disent pas qui a approuvé quoi. Les lire comme une approbation lèverait ce que personne n'a peut-être approuvé.
- **Priorité** : Must — relâchée, une mission lèverait des services sur une approbation que personne ne peut relire.
- **Cas d'utilisation** : UC-12

### BR-80 — Une approbation n'en efface aucune autre

- **Statut** : Validé
- **Règle** : Quand deux approbations sont données en même temps, le système doit garder les deux.
- **Critère de conformité** : après deux approbations simultanées de deux rendus, la liste porte les deux, chacune avec qui l'a donnée et quand. Les approbations d'avant restent.
- **Exemples** :
  - BR-80.E1 (nominal) — Étant donné « a1b2 » déjà approuvé, quand le décideur approuve « c3d4 », alors la liste porte « a1b2 » et « c3d4 ».
  - BR-80.E2 (limite) — Étant donné deux sessions qui approuvent « a1b2 » et « c3d4 » en même temps, quand les deux ont fini, alors la liste porte les deux.
- **Source** : *Proposition IA* ; SRC-1 n'en dit rien. Par analogie, Q2.9 (décideur, 2026-12-17 : deux préparations simultanées pouvaient perdre une ligne du registre des sessions).
- **Justification** : *Proposition IA*. Une approbation perdue se verrait au démarrage suivant, qui montrerait de nouveau le rendu ; mais le décideur croirait l'avoir donnée.
- **Priorité** : Should — relâchée, une approbation se perdrait : coûteux, mais visible, puisque le démarrage montre de nouveau le rendu.
- **Cas d'utilisation** : UC-12

### BR-81 — Une approbation interrompue est gardée entière, ou pas du tout

- **Statut** : Validé
- **Règle** : Si une approbation est interrompue pendant que le système la garde, alors le système doit la garder entière, ou pas du tout.
- **Critère de conformité** : après l'interruption, les approbations se lisent. Elles portent la nouvelle approbation entière, ou ne la portent pas, et celles d'avant restent.
- **Exemples** :
  - BR-81.E1 (nominal) — Étant donné une approbation qui va au bout, quand le décideur liste les approbations, alors elle y est.
  - BR-81.E2 (limite) — Étant donné une approbation que la veille de la machine interrompt pendant que le système la garde, quand le décideur liste les approbations, alors elles se lisent, la nouvelle y est entière ou absente, et celles d'avant y sont.
- **Source** : *Proposition IA* ; SRC-1 n'en dit rien. Par analogie, BR-46 (un fichier que la préparation écrit est entier ou absent).
- **Justification** : *Proposition IA*, demandée par l'orchestrateur le 2026-12-17 comme garantie minimale. Une approbation coupée rendrait les approbations illisibles, et le projet perdrait toutes les autres (BR-79).
- **Priorité** : Should — relâchée, les approbations deviendraient illisibles : coûteux, mais visible, puisque rien ne démarre et que le système dit pourquoi.
- **Cas d'utilisation** : UC-12

### BR-82 — Le rendu des services ne publie aucun port

- **Statut** : Validé
- **Règle** : Le système doit retirer du rendu des services tout port qu'un service publie.
- **Critère de conformité** : aucun rendu montré, approuvé ou levé ne publie de port. Un agent joint un service par son nom.
- **Exemples** :
  - BR-82.E1 (nominal) — Étant donné un service « db » qui ne publie aucun port, quand le décideur demande les services, alors le rendu montre « db » tel quel.
  - BR-82.E2 (limite) — Étant donné un service « db » qui publie un port, quand le décideur demande les services, alors le rendu montre « db » sans ce port.
- **Source** : SRC-1 § 4.2 (« Les services et le lancement de l'application », règle 1 : « Les `ports` sont retirés du rendu : l'agent joint un service par son nom, et un port publié entrerait en collision d'un slot à l'autre »).
- **Justification** : un port publié entrerait en collision d'un slot à l'autre (SRC-1 § 4.2).
- **Priorité** : Should — relâchée, deux slots se disputeraient un port, et le second échouerait à lever ses services : coûteux, mais visible.
- **Cas d'utilisation** : UC-12

### BR-87 — Le décideur retire une approbation, et le retrait est noté

- **Statut** : Validé
- **Règle** : Quand le décideur retire l'approbation d'un rendu, le système doit tenir ce rendu pour non approuvé, et noter le retrait.
- **Critère de conformité** : après le retrait, le démarrage d'une mission de ce rendu le montre, et ne démarre rien. La vérification d'une mission déjà démarrée la rend à l'humain (BR-75). Le retrait est noté avec l'empreinte, qui l'a fait et quand, et la liste des approbations le montre.
- **Exemples** :
  - BR-87.E1 (nominal) — Étant donné « a1b2 » approuvé, et « m2 » de rendu « a1b2 », qui déclare des services, quand le décideur retire l'approbation de « a1b2 » puis démarre « m2 », alors rien ne démarre, et le système montre le rendu à approuver.
  - BR-87.E2 (limite) — Étant donné « m1 » démarrée sur le rendu « a1b2 », dont l'approbation est retirée ensuite, quand la vérification doit lever ses services, alors c'est un problème majeur (BR-75), sans consommer de tentative.
  - BR-87.E3 (limite) — Étant donné « ffff », qu'aucune approbation ne couvre, quand le décideur en retire l'approbation, alors le système dit qu'elle n'est pas approuvée, et ne change rien (*Proposition IA*).
- **Source** : décideur, 2026-12-19, Q2.24 (« Une commande retire l'approbation et le note ») ; SRC-1 § 4.5 (« une approbation retirée depuis »). Qui a fait le retrait et quand : *Proposition IA*, comme BR-77. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.87) : l'exemple parle de services, et non plus d'une intégration.
- **Justification** : un retrait fait à la main dans le HQ n'est pas tracé, et une erreur d'édition rendrait toutes les approbations illisibles (BR-79).
- **Priorité** : Should — relâchée, retirer une approbation demanderait d'éditer le HQ à la main : coûteux, mais visible.
- **Cas d'utilisation** : UC-12

### BR-88 — Une approbation que le système ne sait pas attribuer est refusée

- **Statut** : Validé
- **Règle** : Si le système ne sait pas nommer l'humain qui approuve, alors il doit refuser l'approbation, et dire pourquoi.
- **Critère de conformité** : rien n'est gardé. Le refus dit pourquoi le système ne sait pas nommer l'humain : une identité déclarée qui ne se lit pas, avec la raison, ou aucune source. Comme au cadrage (BR-65), aucune autre source ne répond à la place d'une identité déclarée illisible.
- **Exemples** :
  - BR-88.E1 (nominal) — Étant donné une identité déclarée « Arnaud », qui se lit, quand il approuve « a1b2 », alors l'approbation est gardée au nom d'« Arnaud ».
  - BR-88.E2 (échec) — Étant donné une identité déclarée qui ne se lit pas, quand le décideur approuve « a1b2 », alors l'approbation est refusée, nomme l'identité déclarée et la raison, et rien n'est gardé.
  - BR-88.E3 (échec) — Étant donné aucune identité déclarée, aucun nom d'auteur dans le projet et aucun nom de compte sur la machine, quand le décideur approuve « a1b2 », alors l'approbation est refusée, et le système dit qu'il ne sait pas qui approuve.
- **Source** : décideur, 2026-12-19, Q2.25 (« L'approbation est refusée aussi, avec la raison ») ; SRC-1 § 4.3 (« Un `me.yaml` qui existe et ne se lit pas ne nomme personne » ; « Rien n'est inventé »).
- **Justification** : une approbation sans auteur ne dit plus qui a lu le rendu.
- **Priorité** : Must — relâchée, un service serait levé sur une approbation dont personne ne sait qui l'a donnée.
- **Cas d'utilisation** : UC-12

### BR-89 — L'état d'une mission est enregistré à chaque transition de sa vérification

- **Statut** : Validé
- **Règle** : Le système doit enregistrer l'état d'une mission à chaque transition de sa vérification.
- **Critère de conformité** : après une interruption, la vérification suivante reprend de l'état enregistré, sans la mémoire de la session HQ. Un run vivant est de nouveau surveillé. Un run mort (la machine s'est mise en veille, le moteur de conteneurs a redémarré) est relu comme interrompu pour une cause du harnais : aucune tentative n'est consommée, et il est relancé depuis son dernier bloc de reprise. Un arbre déjà jugé n'est pas jugé de nouveau : le run dû est lancé sur lui. Un enregistrement interrompu laisse l'état d'avant, entier.
- **Exemples** :
  - BR-89.E1 (nominal) — Étant donné « m1 » au lot « L2 », tentative 1, quand la session HQ disparaît, puis qu'une autre fait vérifier « m1 », alors la vérification reprend au lot « L2 », tentative 1.
  - BR-89.E2 (limite) — Étant donné un run de « m1 » en cours, quand la machine se met en veille et que le conteneur du run a disparu au réveil, alors la vérification suivante relit ce run comme interrompu pour une cause du harnais, et relance la même tentative.
  - BR-89.E3 (limite) — Étant donné une vérification de « m1 » interrompue après avoir jugé vertes les portes du lot « L1 », et avant de lancer l'agent code reviewer, quand « m1 » est vérifiée de nouveau, alors cet agent est lancé sur « L1 », et ces portes ne se jouent pas une seconde fois.
- **Source** : SRC-1 § 4.2 (ligne `nunki verify` du tableau des verbes : « Reprenable : son état est persisté à chaque transition, et le relancer reprend au même point » ; « L'état de `nunki` est persisté, et verrouillé » : « Vivant : il reprend la surveillance là où elle était. Mort […] : le run est classé interrompu pour cause du harnais, sans consommer de tentative »). Qu'un arbre jugé ne le soit pas deux fois, et qu'un enregistrement interrompu laisse l'état d'avant : *Proposition IA*, tirée de l'existant ; SRC-1 ne le dit pas. *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.88 : l'exemple de l'interruption entre deux étapes d'un lot.
- **Justification** : un vert ne doit pas valoir la mémoire de la session HQ, qui se perd (SRC-1 § 4.2, « Pourquoi un seul verbe »).
- **Priorité** : Must — relâchée, une session perdue perdrait où en est la mission, ou ferait juger deux fois le même arbre et consommer une tentative pour rien.
- **Cas d'utilisation** : UC-14

### BR-90 — Seul un lot terminé, puis la mission vérifiée, partent vers la forge

- **Statut** : Validé
- **Règle** : Le système ne doit envoyer à la forge que le commit de tête d'un lot terminé, ou celui de la mission vérifiée.
- **Critère de conformité** : aucun contrôle ne pousse une branche, n'ouvre une pull request ni ne fusionne. Aucun n'accepte un risque : seuls lèvent un constat l'humain, la règle de nunki sur les seuls `LOW` et `INFO`, ou nunki sur l'avis de l'agent arbitre, jusqu'au niveau que le décideur déclare d'avance (BR-187 ; UC-19). Ce qui part, part par la livraison, jusqu'où elle est déclarée : chaque lot une fois terminé (BR-328), puis la fonctionnalité une fois la mission vérifiée. Sans livraison déclarée, rien ne part avant l'ordre du décideur. C'est toujours ce qui a été jugé qui part (BR-162 ; UC-22, UC-23).
- **Exemples** :
  - BR-90.E1 (nominal) — Étant donné une livraison déclarée jusqu'à la pull request, quand le lot « L1 » de « m1 » est terminé, alors son commit de tête part avec sa pull request.
  - BR-90.E2 (limite) — Étant donné un projet sans livraison déclarée, quand « m1 » est vérifiée, alors aucune de ses branches n'est sur la forge, et « m1 » attend l'ordre du décideur.
  - BR-90.E3 (échec) — Étant donné le lot « L2 », dit fini par le codeur, dont la code review est rouge, quand la vérification le lit, alors rien de « L2 » ne part.
- **Source** : SRC-1 § 4.2 (« Pourquoi un seul verbe » : « `verify` ne pousse jamais, ne merge jamais, n'accepte aucun risque : ces trois gestes sont à l'humain ») ; C-10 ; SRC-2 « En bref » 5 (la livraison réglée par projet, proposition). *Révisée le 2026-12-22* (décideur, Q2.35 a) : l'avis de l'agent arbitre. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91, Q2.93 c) : un lot terminé part avec sa pull request, avant la fin de la mission.
- **Justification** : aucun agent n'atteint la forge (C-10). Ce qui livre est un geste à part, que le décideur règle d'avance.
- **Priorité** : Must — relâchée, du travail que rien n'a jugé partirait sur la forge, sans geste ni règle du décideur (BO-4).
- **Cas d'utilisation** : UC-14

### BR-91 — Les portes de fin de run se jouent à la fin de chaque run du codeur ou de l'agent QA

- **Statut** : Validé
- **Règle** : À la fin de chaque run du codeur ou de l'agent QA, le système doit jouer les portes de fin de run sur l'arbre que ce run laisse.
- **Critère de conformité** : les portes de fin de run sont quatre. L'arbre est propre, octet par octet. La branche est celle du lot en cours, ou le haut de la stack pour l'agent QA ; elle n'est pas protégée, et elle est en avance sur le commit d'où elle part, que l'hôte a enregistré ; sans lui, cette porte échoue et le dit. Quatre runs peuvent n'avoir rien commité, et la branche n'a alors pas à être en avance : celui qui finit sur une contestation (BR-321) ou une demande de décision (BR-184) valide ; celui du codeur qui répond à un rapport de sécurité sans rien changer, en disant pourquoi ; et celui de l'agent QA rejoué, dont les tests existent déjà. Le bloc de reprise nomme le commit de tête ; nunki ne remplace un message de commit qu'ensuite (BR-341). Aucun commit de l'agent ne sort du périmètre (BR-102, BR-103, BR-104), ni ne s'ajoute à un lot terminé (BR-329) ; ceux que la base apporte ne sont pas les siens (BR-206). La sécurité mécanique s'y ajoute : elle se joue à la fin de chaque run, et de nouveau avec les portes du lot. La porte du livrable aussi, à la fin du run qui dit le lot fini (BR-340). Une porte rouge à la fin d'un run coûte une tentative à l'agent qui l'a fait, jamais un volet ni un lot de correction. Deux exceptions : un constat qu'aucune action d'agent ne ferme (BR-280), et un commit interdit qui a quitté le slot (BR-298).
- **Exemples** :
  - BR-91.E1 (nominal) — Étant donné le run du lot « L1 » de « m1 » fini sur un arbre propre, dans le périmètre, quand la vérification le relit, alors les portes de fin de run sont vertes, et celles du lot « L1 » se jouent.
  - BR-91.E2 (échec) — Étant donné le run du lot « L1 » qui a commité un chemin protégé, quand la vérification le relit, alors la porte de périmètre est rouge, et une nouvelle tentative de « L1 » est lancée avec cette raison, pour retirer ce commit (BR-297).
  - BR-91.E3 (échec) — Étant donné un run qui laisse un fichier modifié et non commité, quand la vérification le relit, alors la porte de l'arbre propre est rouge.
  - BR-91.E4 (échec) — Étant donné le run du lot « L1 » qui a commité un secret, quand la vérification le relit, alors la sécurité mécanique est rouge dès la fin de ce run, sans attendre les portes du lot, et la mission est rendue sur un problème majeur (BR-280).
  - BR-91.E5 (échec) — Étant donné un run de l'agent QA qui laisse un fichier non commité, quand la vérification le relit, alors la porte de l'arbre propre est rouge, et c'est une tentative échouée de l'agent QA.
  - BR-91.E6 (limite) — Étant donné le lot de correction « C1 », ouvert pour un `MEDIUM` que le codeur dit faux positif, avec sa raison, sans rien commiter, quand la vérification relit son run, alors aucune porte n'est rouge, et le rapport va à l'agent arbitre (BR-188).
- **Source** : SRC-1 § 4.4 (portes 1 à 4, jouées « à la fin de chaque run » ; porte 2 : sans base enregistrée par l'hôte, elle échoue et le dit) et porte 8 ; OD-13 a (décideur, 2026-12-22, Q2.73 a) : à chaque run et à la fin. *Révisée le 2026-12-22* (décideur, Q2.43 a) : les commits que la base apporte. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-280 : l'exception. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique : le commit interdit déjà parti, et comment les autres se retirent (BR-297, BR-298). *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.87, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : l'agent QA commite aussi, chaque lot a sa branche, et une contestation peut venir avant tout commit du lot. *Révisée aussi* par Q2.95 (décideur, 2026-12-23) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la porte du livrable. *Révisée le 2026-12-27* : *Proposition IA* de l'analyste métier, lot R (2026-12-27), d'après la relecture critique (S5, S10) : deux runs de plus sans commit, et le message remplacé ensuite.
- **Justification** : une écriture interdite trouvée au premier lot coûte un run ; trouvée à la fin, elle coûte la mission (SRC-1 § 4.4).
- **Priorité** : Must — relâchée, un commit hors périmètre traverserait plusieurs lots sans que rien ne le dise, et la mission entière serait à refaire.
- **Cas d'utilisation** : UC-14

### BR-92 — Le premier rouge arrête les étapes qui le suivent

- **Statut** : Validé
- **Règle** : Si un contrôle est rouge, alors le système ne doit lancer aucune étape qui le suit.
- **Critère de conformité** : dans un lot, l'ordre est : les portes de nunki, mutation comprise ; la code review ; le contrôle de sécurité du lot ; la contre-épreuve. Une fois tous les lots terminés, l'ordre est : l'intégration de la base et ses portes ; l'agent QA et l'exécution des critères ; le contrôle complet de la fonctionnalité ; la contre-épreuve. Chaque étape ne se lance que si celles d'avant sont vertes, ou absentes par déclaration validée (BR-111). Un rouge l'emporte sur une porte qui n'a pas pu se jouer : il y a alors quelque chose à renvoyer au codeur (BR-108).
- **Exemples** :
  - BR-92.E1 (nominal) — Étant donné les portes du lot « L1 » vertes, mutation comprise, quand la vérification continue, alors l'agent code reviewer est lancé.
  - BR-92.E2 (échec) — Étant donné la batterie de « L1 » rouge, quand la vérification continue, alors ni l'agent code reviewer ni l'agent security n'est lancé, et « L1 » retourne au codeur.
  - BR-92.E3 (limite) — Étant donné une porte rouge et une autre qui n'a pas pu se jouer, quand la vérification décide, alors la porte rouge l'emporte, et « L1 » retourne au codeur.
- **Source** : SRC-1 § 2 (« Chaque étape ne se lance que si la précédente est verte »), § 4.4 (« La première rouge arrête tout » ; l'ordre : « le rouge d'abord […] Puis la campagne […] Puis le mur »). *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.83 b, Q2.88, Q2.92, Q2.93 b) : l'ordre d'un lot, puis celui de la fin de la fonctionnalité.
- **Justification** : payer un agent sur un code qui va changer ne sert à rien (SRC-1 § 2).
- **Priorité** : Should — relâchée, la mission paierait des agents sur un code qui va changer, et leurs verdicts tomberaient au volet suivant (BR-107) : coûteux, mais visible.
- **Cas d'utilisation** : UC-14

### BR-93 — Une porte qui n'a pas pu se jouer n'est jamais verte

- **Statut** : Validé
- **Règle** : Si une porte n'a pas pu se jouer, alors le système ne doit jamais la tenir pour verte.
- **Critère de conformité** : une porte qui n'a pas pu se jouer (un script absent ou qui ne s'exécute pas, une base d'avis absente ou illisible, un profil qui ne se lève pas) arrête la vérification. Le système nomme la porte, et dit la raison et le remède. C'est un problème majeur, une panne que nunki ne sait pas lever seul (BR-180). Ce n'est pas une faute de l'agent : ni tentative, ni volet, ni lot de correction n'est consommé, le run reste enregistré, et la vérification suivante rejoue la porte. Deux exceptions : une campagne de mutation due, que le système lance lui-même (BR-112), et un moteur de conteneurs muet, que le système attend d'abord (BR-283).
- **Exemples** :
  - BR-93.E1 (nominal) — Étant donné la base d'avis du projet présente sur la machine, quand la porte de sécurité mécanique de « m1 » se joue, alors elle rend vert ou rouge, selon les constats.
  - BR-93.E2 (échec) — Étant donné la base d'avis absente de la machine, quand la porte de sécurité mécanique de « m1 » se joue, alors elle n'est pas verte. La vérification s'arrête sur un problème majeur, qui nomme la porte et le remède, et aucune tentative n'est consommée.
  - BR-93.E3 (limite) — Étant donné la même porte arrêtée, puis la base d'avis remplie par le décideur, quand « m1 » est vérifiée de nouveau, alors la porte se joue sur le même run.
- **Source** : SRC-1 § 4.4 (porte 6 : « absente ou non exécutable, la porte échoue, elle ne saute pas » ; base d'avis : « Absente ou illisible, la porte est `Unplayed` et non rouge. C'est un verdict sur la machine et non sur l'agent […] Le flux s'arrête » ; « Mais attendre une campagne n'est pas un mur »), § 4.5 (« Une porte qui ne peut pas s'exécuter, elle, échoue toujours ») ; SRC-3 § 4 (« A check that cannot say "I do not know" will lie »). *Révisée le 2026-12-22* (décideur, Q2.37 a) : l'arrêt est un problème majeur. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : le moteur muet. *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.92 : le lot de correction.
- **Justification** : un vert sur une porte qui n'a pas joué est un vert creux (BO-7). Un rouge renverrait à l'agent une faute qui est celle de la machine.
- **Priorité** : Must — relâchée, une mission serait dite vérifiée sur une porte que rien n'a jouée, sans que rien ne le dise.
- **Cas d'utilisation** : UC-14

### BR-94 — Un run qui sort sans son contrat est une tentative échouée

- **Statut** : Validé
- **Règle** : Si un run sort sans remplir son contrat, alors le système doit le compter comme une tentative échouée.
- **Critère de conformité** : le contrat de run tient en quatre points. Le lot est commité et sa preuve passe, ou le run dit qu'il a échoué, ou il n'a rien à commiter, dans un cas que BR-91 admet. L'arbre est commitable. Le journal commence par un bloc de reprise qui nomme le commit de tête, le lot et la prochaine action. Pour un agent qui juge, le verdict existe. Pour le codeur, seule la ligne de fin de lot de son bloc de reprise dit le lot fini : une ligne absente, en échec, ou qui nomme un autre lot fait une tentative échouée. La raison est portée au fichier de suivi, pour la tentative suivante. Un run tombé pour une cause du harnais n'est pas jugé sur son contrat (BR-96), ni un run que nunki arrête à une limite (BR-99), ni celui d'un jugement ou d'une évaluation finale (BR-320, BR-322).
- **Exemples** :
  - BR-94.E1 (nominal) — Étant donné le run du lot « L1 » dont le bloc de reprise finit sur « L1 » fini, portes de fin de run vertes, quand la vérification le relit, alors « L1 » est fini, et ses contrôles se jouent (BR-328).
  - BR-94.E2 (échec) — Étant donné un run qui sort sans bloc de reprise, quand la vérification le relit, alors c'est une tentative échouée de son lot, et la raison est dans le fichier de suivi.
  - BR-94.E3 (échec) — Étant donné un run du lot « L2 » dont la ligne de fin de lot nomme « L1 », quand la vérification le relit, alors c'est une tentative échouée de « L2 ».
- **Source** : SRC-1 § 4.1 (ligne « le contrat de run » : la ligne `Lot:` est « la seule que `nunki` lise pour savoir le lot fini »), § 4.3 (« Un run qui sort sans ce contrat est une tentative échouée du lot » ; « une ligne absente, en échec ou qui nomme un autre lot est une tentative échouée, dont la raison est portée dans `FOLLOWUP_HQ.md` pour la tentative suivante »). *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 : un agent qui juge n'a pas de lot à lui, et doit un verdict à chaque run. *Révisée le 2026-12-27* : *Proposition IA* de l'analyste métier, lot R (2026-12-27), d'après la relecture critique (S5) : le run qui n'a rien à commiter.
- **Justification** : le rapport d'un agent n'est jamais la vérité, le livrable l'est (SRC-1 § 2). Un lot que rien n'atteste n'est pas fini.
- **Priorité** : Must — relâchée, un lot inachevé serait lu comme fini, et la mission avancerait sur un travail qui n'existe pas.
- **Cas d'utilisation** : UC-14

### BR-95 — Un lot a un nombre borné de tentatives

- **Statut** : Validé
- **Règle** : Quand les tentatives d'un lot sont épuisées, le système doit arrêter la mission sur un problème majeur.
- **Critère de conformité** : un lot, de correction compris, a trois tentatives par défaut, réglées dans la configuration du projet et dans le cadre, le cadre primant. Chaque agent qui juge a le même nombre d'essais à chaque étape où il est dû, l'agent QA compris (BR-332 dit lesquels restent comptés d'un passage à l'autre), et le codeur l'a aussi pour résoudre un conflit avec la base (BR-330). Chaque nouvelle tentative part d'une session neuve du harnais, et reçoit la raison de l'échec précédent, constat tu compris s'il est dans ses propres commits (BR-346). La mission est rendue à l'arbitre humain (BR-180, BR-181), et la remise met côte à côte les journaux des tentatives, avec la dernière évaluation (BR-322). Un jugement « tourne en rond » ou « hors du cadre » qui arrête un run consomme une tentative ; rendu entre deux runs, il n'en consomme aucune (BR-318). Ne consomment aucune tentative : une cause du harnais, un tour épargné, une demande de décision valide (BR-184), des services non approuvés, une porte qui n'a pas pu se jouer, un constat ou un commit qu'aucune action d'agent ne ferme (BR-280, BR-298), un arrêt à une limite de budget ou de temps (BR-99), une mission jugée impossible telle que cadrée (BR-319), un jugement qui manque (BR-320), une contestation valide (BR-321). Après une demande de décision, le lot reprend à la tentative même qui l'a faite, dès que nunki a appliqué l'avis de l'agent arbitre (décideur, 2026-12-21, Q2.28 b, Q2.34). La reprise d'une mission rendue sur ses tentatives épuisées rend les tentatives entières (UC-20).
- **Exemples** :
  - BR-95.E1 (nominal) — Étant donné le lot « L1 » de « m1 », trois tentatives au cadre, quand la première échoue, alors la deuxième est lancée, dans une session neuve, avec la raison du premier échec.
  - BR-95.E2 (limite) — Étant donné trois tentatives au cadre, et deux déjà échouées sur « L1 », quand la troisième échoue, alors c'est un problème majeur, et la remise met les trois journaux côte à côte.
  - BR-95.E3 (limite) — Étant donné une seule tentative au cadre, quand elle échoue, alors c'est un problème majeur, tout de suite.
  - BR-95.E4 (limite) — Étant donné trois tentatives au cadre, et la demande de décision faite par la tentative 3 de « L3 », quand nunki a appliqué l'avis de l'agent arbitre, alors « L3 » repart à la tentative 3, et « m1 » n'est pas rendue pour tentatives épuisées.
- **Source** : SRC-1 § 4.3 (« Un lot a droit à N tentatives, trois par défaut ; au-delà, la mission s'arrête et remonte à l'humain avec les journaux des tentatives côte à côte » ; « une session neuve pour une nouvelle tentative après un échec, car un contexte qui a échoué n'est pas celui qu'on veut garder »), § 4.1 (le cadre porte les tentatives par lot), § 4.5 (la reprise par `retry`) ; décideur, 2026-12-21, Q2.28 b (SRC-1 § 4.5 disait « à la tentative suivante » après une décision attendue). *Révisée le 2026-12-22* : décideur, Q2.34, Q2.37 a (des tentatives épuisées sont un problème majeur, et une demande de décision ne rend plus la mission), Q2.70, Q2.75 ; *Proposition IA* de l'analyste métier, lot O (l'arrêt à une limite, la tentative que coûte un jugement). *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 et Q2.92 : le lot de correction, l'agent QA et la résolution d'un conflit ont les mêmes tentatives. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la relecture critique (point 1) : le constat tu que reçoit la tentative suivante.
- **Justification** : un contexte qui a échoué n'est pas celui qu'on veut garder (SRC-1 § 4.3). Sans borne, un lot que l'agent ne sait pas finir se rejouerait sans fin.
- **Priorité** : Must — relâchée, une mission rejouerait sans fin un lot qu'elle ne sait pas finir, et viderait la fenêtre du compte sans que personne le voie.
- **Cas d'utilisation** : UC-14, UC-20

### BR-96 — Une cause du harnais ne consomme ni tentative ni volet

- **Statut** : Validé
- **Règle** : Si un run tombe pour une cause du harnais, alors le système doit le rejouer sans consommer de tentative ni de volet.
- **Critère de conformité** : les causes du harnais sont le quota, un jeton expiré, le réseau, un plantage du harnais, un conteneur perdu, une machine en veille, un moteur redémarré. Le run est rejoué à la même tentative, dans la même session du harnais, sans juger l'arbre et sans écrire de verdict. Cela vaut pour chaque rôle, le codeur compris. Une authentification refusée n'est pas réparée par une attente : c'est un problème majeur tout de suite, causé par un incident technique (BR-180, BR-181), sans tentative consommée.
- **Exemples** :
  - BR-96.E1 (nominal) — Étant donné le run du lot « L1 », tentative 2, tombé sur un quota atteint, quand la vérification le relit, alors « L1 » est rejoué à la tentative 2.
  - BR-96.E2 (limite) — Étant donné un run de l'agent QA tombé sur une coupure du réseau, quand la vérification le relit, alors l'agent QA est rejoué à la même tentative, et aucun lot de correction ne s'ouvre.
  - BR-96.E3 (échec) — Étant donné un run tombé parce que le harnais refuse l'authentification, quand la vérification le relit, alors c'est un problème majeur tout de suite, sans attente.
- **Source** : SRC-1 § 4.3 (« Les causes du harnais restent à part » ; « Une panne d'authentification (401, session déconnectée) va à l'humain tout de suite » ; « un tour épargné ou une panne du harnais rejoue la même tentative sans juger l'arbre »), § 4.5 (« Un run tombé pour une cause du harnais ne compte pas »). Le codeur compris : décideur, 2026-11-29, Q1.15 a ; le code relit la fin d'un run du codeur, et la phrase contraire de SRC-1 § 4.3 est périmée. *Révisée le 2026-12-22* (décideur, Q2.37 a) : l'authentification refusée est un problème majeur. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.87) : l'agent QA à la place de l'intégrateur.
- **Justification** : une faute qui n'est pas celle de la mission ne doit pas la faire échouer.
- **Priorité** : Must — relâchée, une panne du harnais userait les tentatives et rendrait à l'humain une mission sans défaut : un faux défaut.
- **Cas d'utilisation** : UC-14

### BR-97 — L'attente d'un harnais en panne est plafonnée

- **Statut** : Validé
- **Règle** : Si le harnais reste en panne au-delà du plafond d'attente, alors le système doit arrêter la mission sur un problème majeur.
- **Critère de conformité** : entre deux essais, le système attend 2, 4, 8, 16, puis 32 minutes, puis une heure à chaque fois. Le plafond est de six heures, comptées depuis la première panne d'affilée, et se règle dans la configuration du projet et dans le cadre. Au-delà, c'est une panne que nunki ne sait pas lever seul (BR-180) : la mission est rendue à l'arbitre humain, avec la raison, et repart par la reprise (UC-20). La cause est un incident technique, et le geste ne compte pas pour une intervention (BR-181). Un run que le harnais porte jusqu'au bout remet le compte à zéro, la reprise aussi. L'attente est écrite dans l'état : la vérification ne dort pas, et le moniteur la rappelle à l'échéance (BR-118).
- **Exemples** :
  - BR-97.E1 (nominal) — Étant donné une première panne du harnais sur « m1 », quand la vérification la relit, alors le run suivant n'est pas lancé avant deux minutes.
  - BR-97.E2 (limite) — Étant donné un harnais en panne depuis plus de six heures d'affilée, quand la vérification relit une nouvelle panne, alors c'est un problème majeur, causé par un incident technique, et aucun run n'est lancé.
  - BR-97.E3 (limite) — Étant donné un harnais en panne depuis cinq heures, puis un run porté jusqu'au bout, quand une nouvelle panne arrive, alors l'attente repart de deux minutes.
- **Source** : SRC-1 § 4.3 (« Les attentes : 2, 4, 8, 16, 32 minutes, puis une heure à chaque fois ; six heures comptées depuis la première panne d'affilée (`harness_wait_hours`, dans les bornes) » ; « Au-delà, `nunki` pose sur la mission la même retenue que `nunki mission stop`, à son nom et avec la raison, et `nunki mission resume` la lève » ; « Un run que le harnais a porté jusqu'au bout remet le compte à zéro, `resume` aussi » ; « `nunki verify` ne dort pas »). *Révisée le 2026-12-22* (décideur, Q2.37 a) : SRC-1 § 4.3 posait une retenue au nom de nunki ; c'est maintenant un problème majeur.
- **Justification** : six heures suffisent pour qu'une fenêtre vidée la nuit se rouvre. Au-delà, attendre une nuit un jeton révoqué ne sert à rien (SRC-1 § 4.3).
- **Priorité** : Must — relâchée, une mission attendrait sans fin un harnais qui ne revient pas, sans que personne le sache.
- **Cas d'utilisation** : UC-14, UC-20

### BR-283 — L'attente d'un moteur de conteneurs muet est plafonnée

- **Statut** : Validé
- **Règle** : Si le moteur de conteneurs reste muet au-delà du plafond d'attente, alors le système doit arrêter la mission démarrée qui l'attend sur un problème majeur.
- **Critère de conformité** : la règle vaut pour une mission démarrée, quand sa vérification a besoin du moteur. Muet veut dire : il ne répond pas, ou répond sans ce qu'on lui demande (BR-19). Le système attend, puis réessaie, à un rythme croissant, pendant [seuil à fixer] (OD-51) au plus depuis le premier silence d'affilée. D'ici là, il ne conclut rien, ne lance rien, ne consomme ni tentative ni volet, et ne notifie personne (BR-210). L'attente est écrite dans l'état de la mission, et le moniteur la rappelle à l'échéance (BR-118) ; elle ne tient pas le slot. Une réponse complète du moteur remet le compte à zéro, la reprise aussi (BR-258). Au-delà du plafond, c'est une panne que nunki ne sait pas lever seul (BR-180) : la mission est rendue. La cause est un incident technique, et le geste ne compte pas pour une intervention (BR-181). Un geste qu'un humain demande n'attend pas : il est refusé tout de suite (BR-19).
- **Exemples** :
  - BR-283.E1 (nominal) — Étant donné le moteur qui ne répond pas, puis répond à l'essai suivant, quand la vérification de « m1 » passe, alors elle reprend où elle en était, et rien n'a été consommé.
  - BR-283.E2 (échec) — Étant donné le moteur muet d'affilée jusqu'au plafond, quand le plafond passe, alors « m1 » est rendue sur un problème majeur, causé par un incident technique, et l'arrêt est notifié.
  - BR-283.E3 (limite) — Étant donné le moteur muet, sous le plafond, quand on suit « m1 », alors le suivi dit l'attente, sa cause et son échéance, et que personne n'est attendu.
- **Source** : par analogie, BR-97 (l'attente d'un harnais en panne) et BR-199 (celle de la forge) ; BR-19 ; décideur, 2026-12-22, Q2.37 a (une panne que nunki ne sait pas lever seul) ; glossaire, « Incident technique » (« docker down »). *Proposition IA* de l'analyste métier, lot K (2026-12-22). Aucune source ne chiffre le rythme ni le plafond : [seuil à fixer]. *Révisée le 2026-12-23* (décideur, Q2.94 a) : plus aucun démarrage n'est fait par un plan.
- **Justification** : un moteur qui redémarre revient souvent seul. Un moteur arrêté ne revient pas, et personne ne regarde l'écran (Q2.34).
- **Priorité** : Must — relâchée, une mission attendrait sans fin un moteur arrêté, sans que personne le sache.
- **Cas d'utilisation** : UC-14, UC-20

### BR-98 — Aucun run n'est lancé au-delà du seuil d'une fenêtre du compte

- **Statut** : Validé
- **Règle** : Si une fenêtre d'un compte a passé son seuil, alors le système ne doit lancer aucun run sur ce compte avant la remise à zéro de cette fenêtre.
- **Critère de conformité** : les seuils sont 90 % des cinq heures et 80 % de la semaine, réglables. La mesure est jugée par compte, avant chaque lancement ; entre deux lectures, la dernière mesure vaut. Un run désigné pour un autre compte se lance, si aucune fenêtre de cet autre compte n'a passé son seuil (BR-232). C'est une attente, pas une retenue : à la remise à zéro, le système reprend seul. Un run en cours au-delà du seuil reçoit une fin de tour propre. Sa relecture ne coûte aucune tentative, et ne compte pas comme une panne du harnais. Un verdict écrit avant la fin du tour tient.
- **Exemples** :
  - BR-98.E1 (nominal) — Étant donné le compte de « m1 » à 50 % des cinq heures et à 40 % de la semaine, quand le lot suivant est dû, alors il est lancé.
  - BR-98.E2 (échec) — Étant donné le compte de « m1 » à 95 % des cinq heures, quand le lot suivant est dû, alors rien n'est lancé avant la remise à zéro de la fenêtre, et « m1 » n'est pas retenue.
  - BR-98.E3 (limite) — Étant donné un run de « m1 » en cours quand la semaine atteint 85 %, quand le moniteur le mesure, alors l'agent finit son tour proprement, et la relecture du run ne consomme aucune tentative.
- **Source** : SRC-1 § 4.3 (« au-delà de 90 % des cinq heures ou de 80 % de la semaine (`five_hour_stop_percent`, `weekly_stop_percent`, dans les bornes), `nunki` ne lance rien avant la remise à zéro de la fenêtre, puis reprend seul — une attente, pas une retenue » ; « la relecture de ce run ne coûte aucune tentative et ne compte pas comme une panne du harnais » ; « un verdict écrit avant la fin du tour tient »), § 7 (la fenêtre partagée avec la session HQ). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-232 : le seuil d'un compte ne retient que ce compte.
- **Justification** : la fenêtre est partagée avec la session HQ. Le reste est laissé à l'humain, pour qu'il puisse encore intervenir (SRC-1 § 4.3, § 7).
- **Priorité** : Must — relâchée, les agents videraient la fenêtre que la session HQ partage, et l'humain ne pourrait plus intervenir (BO-4).
- **Cas d'utilisation** : UC-5, UC-14

### BR-99 — Un budget ou un temps de travail atteint arrête l'agent et la mission

- **Statut** : Validé
- **Règle** : Quand le budget de tokens ou le temps de travail d'une mission est atteint, le système doit arrêter l'agent, garder son travail, et arrêter la mission sur un problème majeur.
- **Critère de conformité** : les deux limites se vérifient avant chaque lancement, et chaque minute pendant un run ou une campagne (BR-118). L'agent reçoit une fin de tour propre ; s'il n'a pas fini après [seuil à fixer] (OD-55), son conteneur est arrêté. Un jugement en cours à côté de lui est arrêté de même. Tout son travail reste dans le slot tel quel, travail non commité compris. Ce run n'est pas jugé sur son contrat (BR-94), et ne coûte ni tentative ni volet : à la reprise, le même rôle repart de ce travail, à la même tentative. Une campagne en cours est arrêtée aussi. Elle reste incomplète, jamais verte, et garde les survivants qu'elle a déjà rapportés : la remise les montre, et leur suite, après la reprise, est dans BR-148. L'arrêt a lieu quel que soit le jugement de l'agent code reviewer (BR-316). Il vient d'une règle de nunki : il nomme la limite, et ne porte le nom de personne. C'est une borne atteinte, le deuxième cas d'un problème majeur (BR-180, BR-181). Aucun run ne part avant la reprise, sauf l'évaluation finale (BR-322). La remise dit la limite, ce qui est dépensé, et ce qui reste : les lots pas terminés, les volets et les lots de correction dépensés, les survivants sans issue. La limite se relève par un recadrage (UC-11), puis la mission se reprend (UC-20). Une mission sans run ni campagne en cours ou à lancer n'est pas arrêtée : elle finit et se livre. Les fenêtres de l'abonnement ne sont pas une limite de la mission : nunki en attend seul la remise à zéro (BR-98).
- **Exemples** :
  - BR-99.E1 (nominal) — Étant donné « m1 » à 10 heures de travail au plus, 4 dépensées, quand le lot suivant est dû, alors il est lancé.
  - BR-99.E2 (limite) — Étant donné le run du lot « L2 » de « m1 » en cours, avec un fichier non commité, quand le budget de tokens est atteint, alors l'agent est arrêté, ce fichier reste dans le slot, et « m1 » est rendue sur un problème majeur qui nomme le budget.
  - BR-99.E3 (limite) — Étant donné « m1 » à 10 heures de travail au plus, toutes dépensées, et le lot « L4 » dû, quand la vérification en vient à le lancer, alors aucun run ne part, et la remise nomme cette limite et « L4 ».
  - BR-99.E4 (limite) — Étant donné une fenêtre du compte au-delà de son seuil, et aucune limite de « m1 » atteinte, quand le lot suivant est dû, alors « m1 » attend la remise à zéro, et ce n'est pas un problème majeur.
  - BR-99.E5 (limite) — Étant donné la campagne de « m1 » en cours, avec trois survivants déjà rapportés, quand le temps de travail est atteint, alors la campagne est arrêtée, la porte de mutation n'est pas verte, et la remise montre ces trois survivants.
- **Source** : décideur, 2026-12-22, Q2.70 (« limite atteinte : on s'arrête, quel que soit l'avis sur le fond ») et Q2.48 a (un problème majeur, et non une retenue de nunki). Mesuré le 2026-12-22 sur trois runs archivés (Claude Code) : la consommation par message, additionnée dans le flux, est à 0,5 à 1,5 % sous le total final ; elle se lit donc pendant le run. SRC-1 § 7 (« Atteinte, la retenue dit ce qui reste — les lots pas faits, les volets dépensés, les survivants sans issue »). La règle s'écarte de SRC-1 § 7, où « un run en cours n'est jamais tué » pour un plafond. *Proposition IA* de l'analyste métier, lot O (2026-12-22) : la fin de tour propre puis l'arrêt, aucune tentative consommée, et la campagne arrêtée. Aucune source ne chiffre le délai de la fin de tour. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot P (2026-12-22), d’après la seconde relecture critique : les survivants gardés d'une campagne arrêtée, et la lecture du texte d'une mission vérifiée. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.85 a, Q2.89, Q2.92) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : l'agent code reviewer juge, les lots de correction comptent dans ce qui reste, et l'agent arbitre ne relit plus le texte de chaque pull request.
- **Justification** : un seul run peut durer des heures. Vérifiée seulement entre deux runs, la limite serait dépassée sans borne. Le travail gardé, l'arrêt ne coûte que le tour en cours.
- **Priorité** : Must — relâchée, une mission dépasserait la limite que le décideur a posée, sans que rien ne l'arrête (BO-4).
- **Cas d'utilisation** : UC-14, UC-20

### BR-100 — Un run bloqué est arrêté, et compte comme une tentative échouée

- **Statut** : Validé
- **Règle** : Si un blocage du run est constaté, alors le système doit arrêter le run, et le compter comme une tentative échouée de son lot.
- **Critère de conformité** : la vie et le progrès d'un run se contrôlent toutes les 15 minutes, par les seuls signaux, sans rien demander à l'agent : le processus vit, le flux du harnais avance, l'arbre ou le journal change. Un blocage est constaté sur trois contrôles d'affilée sans aucun changement, ou sur un processus mort ou muet. L'agent écrit son bloc de reprise toutes les 45 minutes, avec ce qu'il attend s'il attend ; un bloc présent et cohérent avec les signaux lève le doute. Le constat est écrit au journal, et la tentative suivante le reçoit en consigne. SRC-1 compte aussi pour un blocage la répétition à l'identique d'un même appel d'outil, au-delà d'un seuil qu'il ne chiffre pas : [seuil à fixer] (OD-38). Ces cadences se règlent dans la configuration du projet et dans le cadre. Un run gelé n'est pas un run bloqué (BR-134). Le run d'un jugement en cours de mission, bloqué, est arrêté sans coûter de tentative (BR-320).
- **Exemples** :
  - BR-100.E1 (nominal) — Étant donné un run de « m1 » dont le journal change à chaque contrôle, quand trois contrôles passent, alors le run continue.
  - BR-100.E2 (échec) — Étant donné un run de « m1 » sans aucun changement sur trois contrôles d'affilée, et sans bloc de reprise qui dise une attente, quand le troisième contrôle passe, alors le run est arrêté, et la tentative suivante est lancée avec ce constat.
  - BR-100.E3 (limite) — Étant donné un run sans aucun changement sur deux contrôles d'affilée, quand le troisième contrôle voit le journal changer, alors le run continue.
- **Source** : SRC-1 § 4.3 (« toutes les 15 minutes, la vie et le progrès, par les signaux seuls » ; « toutes les 45 minutes, le checkpoint » ; « Le kill switch, seulement sur un blocage constaté. Trois contrôles de quinze minutes sans aucun changement, ou une répétition du même appel d'outil au-delà d'un seuil, ou un processus mort ou muet : `nunki` arrête le run, le classe tentative échouée du lot » ; « Fenêtre de checkpoint, cadence de contrôle, tentatives par lot, plafond d'attente du harnais, seuil d'immobilité, garde-fou de durée : […] `nunki.yaml`, l'en-tête de mission prime »). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique : la priorité passe de *Must* à *Should*, selon la convention du § 1.
- **Justification** : un run bloqué dépense sa mission pour rien. Un run qui progresse suit BR-101. Le seuil de trois contrôles laisse sa place à une compilation longue.
- **Priorité** : Should — relâchée, un agent bloqué garderait la mission et la fenêtre du compte jusqu'à ce qu'un humain le voie : coûteux, mais visible au suivi, et rien de faux n'est livré.
- **Cas d'utilisation** : UC-14

### BR-101 — Un run qui progresse ne s'arrête que pour une cause nommée

- **Statut** : Validé
- **Règle** : Tant qu'aucune limite de la mission, aucun jugement, aucune fenêtre du compte ni aucun humain ne l'arrête, le système ne doit pas arrêter un run qui progresse.
- **Critère de conformité** : quatre causes, et pas d'autre : une limite atteinte (BR-99) ; un jugement de l'agent code reviewer, « tourne en rond », « hors du cadre » ou « impossible tel que cadré » (BR-318, BR-319) ; le seuil d'une fenêtre du compte (BR-98) ; un geste d'un humain, comme une retenue, un frein (UC-17) ou un abandon (BR-266). Un run bloqué ne progresse pas, et suit BR-100. La durée d'un lot n'arrête rien à elle seule, et n'appelle personne : le suivi dit depuis quand le lot dure, et un lot qui coûte anormalement cher est jugé (BR-317).
- **Exemples** :
  - BR-101.E1 (nominal) — Étant donné le lot « L1 » de « m1 » qui progresse depuis trois heures, aucune limite atteinte, quand le moniteur le mesure, alors le run continue.
  - BR-101.E2 (limite) — Étant donné le lot « L1 » qui progresse depuis neuf heures, aucune limite atteinte, et jugé « progresse », quand le moniteur le mesure, alors le run continue, et aucun humain n'est appelé.
  - BR-101.E3 (échec) — Étant donné ce même lot, quand la limite de temps de travail de « m1 » est atteinte, alors le run est arrêté, même jugé « progresse ».
- **Source** : SRC-1 § 4.3 (« Un garde-fou humain sur la durée, pas un couperet. Au-delà d'une durée très large sur un même lot avec du progrès — huit heures par défaut — le HQ ne tue pas : il remonte à l'humain que le lot dure, et continue en attendant sa réponse » ; « Jamais un arrêt parce qu'une durée est atteinte »). *Révisée le 2026-12-22* (décideur, Q2.70, Q2.75) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : plus aucun garde-fou de durée par lot, et la question à l'humain que posait SRC-1 § 4.3 supprimée. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.84, Q2.89) : le jugement vient de l'agent code reviewer, sur un signal.
- **Justification** : un lot long n'est pas un lot bloqué. Les limites disent combien il peut coûter, et un jugement dit s'il avance. Un seuil de plus n'ajouterait rien.
- **Priorité** : Should — relâchée, un travail qui avance est coupé et rejoué : coûteux, mais visible au suivi.
- **Cas d'utilisation** : UC-14

### BR-102 — Aucun agent ne modifie le fichier de services

- **Statut** : Validé
- **Règle** : Si un commit d'agent touche le fichier de services, alors le système doit rendre la porte de périmètre rouge.
- **Critère de conformité** : la règle vaut pour chaque rôle, le codeur qui travaille avec ces services et l'agent QA compris, même si la zone des tests fonctionnels nomme ce fichier. Modifier, supprimer ou renommer le fichier est refusé ; un commit qui le remet comme avant ne suffit pas (BR-297). Un changement que la base apporte n'est pas un changement d'agent (BR-206, BR-330). Le rendu approuvé reste celui du démarrage. Une modification que les services demandent est proposée dans le livrable, pour que l'humain la fasse. Tant qu'un commit refusé est sur la branche, les services levés sont ceux du rendu approuvé, lu au commit d'où part la mission (UC-12).
- **Exemples** :
  - BR-102.E1 (nominal) — Étant donné le codeur de « m1 », qui commite le raccordement au service « db » sans toucher le fichier de services, quand la porte de périmètre se joue, alors elle est verte.
  - BR-102.E2 (échec) — Étant donné le codeur de « m1 » qui commite un changement du fichier de services, quand la porte de périmètre se joue, alors elle est rouge, et nomme le fichier.
  - BR-102.E3 (échec) — Étant donné un commit qui change le fichier de services, puis un commit qui le remet comme avant, quand la porte de périmètre se joue, alors elle est rouge.
- **Source** : SRC-1 § 3.2 (ligne du fichier de services : refusé par la porte 4 à tout commit d'agent), § 4.2 (règle 1 : « Aucun agent ne l'amende » ; « la porte 4 refuse tout commit qui le touche, et une modification que les services demandent est proposée dans `PR.md` » ; « Tant qu'un commit refusé est encore sur la branche, le profil système lève ce que l'humain a approuvé »), § 4.4 (porte 4 : « Le modifier, le supprimer ou le renommer est hors périmètre, même si le câblage le nomme ; un commit qui le reverte ne suffit pas »). *Révisée le 2026-12-22* (décideur, Q2.43 a) : la base que le codeur fusionne. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.87) : l'intégrateur disparaît, et le codeur a des services.
- **Justification** : le fichier de services donne le pouvoir de démarrer des conteneurs. Seul un humain qui a lu son rendu le donne (BR-75).
- **Priorité** : Must — relâchée, un agent s'écrirait des services qu'aucun humain n'a lus.
- **Cas d'utilisation** : UC-14

### BR-103 — Aucun agent ne modifie la spécification du projet

- **Statut** : Validé
- **Règle** : Si un commit d'agent touche la spécification du projet, alors le système doit rendre la porte de périmètre rouge.
- **Critère de conformité** : la spécification est un chemin refusé à tout agent, quel que soit son rôle. Un changement que la base apporte, quand nunki l'intègre en haut de la stack (BR-330), n'est pas un changement d'agent (BR-206). Un commit refusé se retire (BR-297). Un changement de la spécification passe par le décideur, puis par un recadrage de la mission (UC-11). La mission reste jugée sur sa spécification figée (BR-62).
- **Exemples** :
  - BR-103.E1 (nominal) — Étant donné le codeur de « m1 » qui commite le code et les tests de son lot, quand la porte de périmètre se joue, alors elle est verte.
  - BR-103.E2 (échec) — Étant donné le codeur de « m1 » qui commite un changement d'un critère de la spécification, quand la porte de périmètre se joue, alors elle est rouge, et nomme le chemin.
- **Source** : R-15 (action de phase 2 : protéger la spécification de chaque projet comme un chemin refusé) ; SRC-1 § 3.1.4 (les chemins protégés), § 4.4 (porte 4) ; décideur, 2026-12-19, Q2.21 a (« La changer en cours de mission passe par un recadrage »). *Révisée le 2026-12-22* (décideur, Q2.43 a) : la base que le codeur fusionne. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.92) : nunki intègre la base, une fois les lots terminés.
- **Justification** : un juge que le jugé réécrit ne juge plus (R-15).
- **Priorité** : Must — relâchée, un agent réécrirait les critères sur lesquels sa mission est jugée.
- **Cas d'utilisation** : UC-14

### BR-104 — L'agent QA ne commite que dans la zone des tests fonctionnels

- **Statut** : Validé
- **Règle** : Si un commit de l'agent QA sort de la zone des tests fonctionnels, alors le système doit rendre la porte de périmètre rouge.
- **Critère de conformité** : la zone est la liste de chemins que la mission déclare pour les scénarios d'acceptation, leurs étapes, les tests de bout en bout et leurs fixtures. Un chemin du code de production est refusé à l'agent QA, même déclaré dans la zone, et la porte dit pourquoi : rien ne le mutera jamais. Cette porte rouge coûte une tentative à l'agent QA, qui retire son commit (BR-95, BR-297). Ce qu'il constate sur le code va au codeur par son verdict (BR-332), et n'est sa tentative échouée que si l'agent arbitre l'écarte (BR-331, BR-332). Un commit du codeur qui change un test que l'agent QA de la mission a écrit rend la porte rouge de même, sauf pour résoudre un conflit avec la base (BR-330). Le codeur peut changer un test fonctionnel plus ancien que son lot rend faux, et la code review le lit.
- **Exemples** :
  - BR-104.E1 (nominal) — Étant donné l'agent QA de « m1 » qui commite les étapes d'un scénario dans la zone des tests fonctionnels, quand la porte de périmètre se joue, alors elle est verte.
  - BR-104.E2 (échec) — Étant donné l'agent QA de « m1 » qui commite un changement du code de production, sur un chemin déclaré dans la zone, quand la porte de périmètre se joue, alors elle est rouge, et dit que rien ne le mutera.
  - BR-104.E3 (échec) — Étant donné un lot de correction où le codeur change un test de l'agent QA, quand la porte de périmètre se joue, alors elle est rouge, et nomme ce test.
- **Source** : décideur, 2026-12-22, Q2.87 (l'agent QA « n'a pas écrit le code et ne le corrige pas »). SRC-1 § 4.4 (porte 4 de l'intégrateur : « refuse donc un chemin de source de production même déclaré en câblage, et le dit avec sa conséquence »), dont l'agent QA reprend ici la limite. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.87) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la zone des tests fonctionnels, qui remplace le câblage, et les tests de l'agent QA fermés au codeur. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la relecture critique (point 2) : l'écart écarté.
- **Justification** : le code métier n'est mesuré que par les contrôles d'un lot. Écrit par l'agent QA, il serait livré sans eux (BO-7). Et un test que le jugé réécrit ne juge plus.
- **Priorité** : Must — relâchée, du code de production passerait sans mutation ni code review : un vert creux.
- **Cas d'utilisation** : UC-14

### BR-297 — Un commit interdit se retire de la branche tant qu'il n'a pas quitté le slot

- **Statut** : Validé
- **Règle** : Si la porte de périmètre est rouge pour un commit qui n'a pas quitté le slot, alors le système doit laisser l'agent qu'il relance le retirer de la branche.
- **Critère de conformité** : un commit a quitté le slot quand il a été rapatrié ou poussé. L'agent relancé est celui de la tentative suivante (BR-91), ou le codeur, en volet (BR-108) ; la raison qu'il reçoit nomme le commit et le chemin. Il retire le commit interdit, et refait ceux qui le suivent. Ceux qui le précèdent ne changent pas, ni le commit d'où part la branche : ce n'est pas un rebase (BR-169). L'agent QA ne retire que ses propres commits (BR-104). La porte redevient verte quand plus aucun commit de la branche n'est interdit. Un verdict pris sur un commit retiré ne vaut plus (BR-105, BR-107) ; une décision sur un constat suit BR-347. nunki ne réécrit lui-même un commit que dans un seul cas : il remplace le message de chaque commit qu'un agent fait, dans un lot ou à une étape de la fin, après y avoir reçu le détail d'un constat tu (BR-341). Il le fait après les portes de fin de run, avant que ce commit quitte le slot et que ses contrôles se jouent (BR-105). L'arbre ne change pas. La règle ne vaut que pour la porte de périmètre : un secret reste l'affaire d'un humain, même s'il n'a pas quitté le slot (BR-280).
- **Exemples** :
  - BR-297.E1 (nominal) — Étant donné le commit « c2 » de « m1 », ni rapatrié ni poussé, qui touche un chemin protégé, quand la tentative suivante le retire et refait le reste de son lot, alors la porte de périmètre est verte.
  - BR-297.E2 (échec) — Étant donné ce même « c2 », quand la tentative suivante le garde et ajoute un commit qui remet le fichier comme avant, alors la porte reste rouge, et la tentative est échouée.
  - BR-297.E3 (limite) — Étant donné l'agent QA dont le commit « w1 » sort de la zone des tests fonctionnels, au-dessus du commit « c3 » du codeur, quand sa tentative suivante retire « w1 », alors « c3 » est toujours sur la stack, et les verdicts des lots valent toujours.
- **Source** : *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique. SRC-1 § 4.4, porte 4 : un commit qui remet le fichier comme avant ne suffit pas ; porte 2 : la branche n'est « jamais rebasée par un agent » quand la base avance ; aucune source ne dit comment rendre la porte verte. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.87) : l'agent QA à la place de l'intégrateur ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.85 a : le message d'un commit, seul cas où nunki en réécrit un. *Révisée le 2026-12-27* (décideur, Q2.99 a) : chaque commit qui suit le constat, et non les seuls commits de la correction. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la relecture critique (point 1 et 5) : l'agent QA et le run qui résout un conflit, et la levée qui suit BR-347.
- **Justification** : sans cette voie, un commit interdit ferait échouer chaque tentative qui reste, pour rien.
- **Priorité** : Must — relâchée, toutes les tentatives d'un lot se dépenseraient sur une porte qu'aucune ne peut rendre verte, ou un commit interdit partirait dans l'histoire publiée.
- **Cas d'utilisation** : UC-14

### BR-298 — Un commit interdit qui a quitté le slot arrête la mission, sans volet

- **Statut** : Validé
- **Règle** : Si la porte de périmètre est rouge pour un commit qui a déjà quitté le slot, alors le système doit arrêter la mission sur un problème majeur, sans la renvoyer au codeur.
- **Critère de conformité** : ce qui est parti n'est jamais réécrit (BR-162) : l'agent n'y peut rien, comme en BR-280. Ni tentative, ni volet, ni lot de correction n'est consommé, et l'agent arbitre n'est pas interrogé. Le cas vient d'un périmètre changé après l'envoi. La remise nomme le commit, le chemin, et dit si le commit est déjà publié. Deux suites sont possibles. Un recadrage rend ce chemin permis (UC-11), puis la mission est reprise, et la porte rejouée sur le même commit ; cela ne vaut ni pour le fichier de services (BR-102), ni pour la spécification (BR-103), ni pour du code de production commité par l'agent QA (BR-104). Sinon, la mission s'abandonne, et une nouvelle refait le travail. Si d'autres constats sont rouges avec lui, ils retournent au codeur après la reprise.
- **Exemples** :
  - BR-298.E1 (nominal) — Étant donné le commit « c2 » de « m1 », déjà poussé, et un recadrage qui interdit ensuite le chemin qu'il touche, quand la porte de périmètre se joue, alors « m1 » est rendue sur un problème majeur qui nomme « c2 » et ce chemin, et aucun volet n'est dépensé.
  - BR-298.E2 (échec) — Étant donné « m1 » rendue pour « c2 », et aucun recadrage depuis, quand Alice la reprend, alors la reprise est refusée et nomme « c2 » (BR-257).
  - BR-298.E3 (limite) — Étant donné « m1 » rendue pour « c2 », puis un recadrage qui permet ce chemin, quand Alice la reprend, alors la porte est rejouée sur le même commit, et « c2 » ne la rend plus rouge.
- **Source** : *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique. SRC-1 § 4.4, porte 4 (« un commit interdit puis reverté laisse un arbre propre et une histoire sale ») et porte 8 (« `nunki` n'en réécrit aucune »). Par analogie avec BR-280. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.87, Q2.92) : l'agent QA à la place de l'intégrateur, et le lot de correction.
- **Justification** : un renvoi au codeur dépenserait tentatives et volets sur un commit qu'il n'a pas le droit de réécrire.
- **Priorité** : Must — relâchée, une branche déjà publiée serait réécrite sous ceux qui la lisent : l'erreur est irrattrapable.
- **Cas d'utilisation** : UC-14, UC-20

### BR-105 — Un verdict ne vaut que pour le commit et le run qui l'ont écrit

- **Statut** : Validé
- **Règle** : Le système ne doit compter un verdict que pour le commit de tête qu'il nomme et pour le run qui l'a écrit, sauf quand BR-107 le garde, ou quand nunki n'a remplacé que le message de ce commit (BR-341).
- **Critère de conformité** : le verdict nomme son rôle et son commit. Le système le refuse si ce commit n'est pas le commit de tête réel de la branche de la mission, celle du lot en cours, puis le haut de la stack, ou si le rôle n'est pas celui du run. Le fichier du verdict est vidé avant chaque run, de chaque rôle, lot et volet, et de nouveau une fois retiré le conteneur du rôle précédent. Un run repris après une coupure (la fenêtre du compte, un conteneur perdu, l'attente du harnais) garde le fichier : c'est le même run. Un run qui finit sans le verdict qu'il doit coûte une tentative. Un rôle qui conclut de nouveau remplace sa réponse précédente. Un jugement rendu pendant le travail du codeur n'est pas un verdict : il n'en remplace ni n'en vide aucun (BR-317). Un commit n'est jamais réécrit après ses contrôles : si nunki doit remplacer le message d'un commit (BR-341), il le fait avant qu'ils se jouent. Un seul verdict existe déjà alors, celui de l'agent QA, rendu par le run même qui a fait ce commit : l'arbre est identique, et le système reporte ce verdict sur le commit qui remplace l'ancien.
- **Exemples** :
  - BR-105.E1 (nominal) — Étant donné l'agent code reviewer qui rend « conforme » sur le commit de tête du lot « L1 », quand la vérification le lit, alors le verdict compte.
  - BR-105.E2 (échec) — Étant donné un verdict qui nomme un commit qui n'est plus le commit de tête, quand la vérification le lit, alors il est refusé, et le run compte comme une tentative échouée.
  - BR-105.E3 (échec) — Étant donné un verdict laissé par un run précédent de l'agent security, quand le run suivant finit sans en écrire, alors aucun verdict n'est lu, et ce run compte comme une tentative échouée.
  - BR-105.E4 (limite) — Étant donné un run de l'agent security coupé à la fenêtre du compte après avoir écrit son verdict, quand il est repris, alors le verdict est gardé.
  - BR-105.E5 (limite) — Étant donné le verdict de l'agent QA sur son commit « w2 », dont nunki remplace le message, ce qui fait « w3 », au même arbre, quand la vérification le lit, alors il compte pour « w3 ».
- **Source** : SRC-1 § 4.1 (ligne « le verdict » : « `nunki` le refuse si `head` n'est pas le `HEAD` réel de la branche. `nunki` le vide avant de lancer chaque run […] Un run repris après une coupure […] garde le fichier »), § 4.4 (« Un rôle qui conclut à nouveau remplace sa réponse précédente »), § 4.5 (« Un verdict vaut pour un `HEAD` […] Et un verdict vaut pour le run qui l'a écrit » ; « un run qui finit sans verdict est un échec de mission »). *Révisée le 2026-12-22* (décideur, Q2.65 a) : le lien avec BR-107. *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 : le commit de tête d'un lot, et le message d'un commit remplacé avant ses contrôles. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la seconde relecture (T1) : le verdict reporté quand seul le message change.
- **Justification** : un verdict laissé par un run antérieur serait lu comme celui du suivant : une revue que personne n'a faite (SRC-1 § 4.5).
- **Priorité** : Must — relâchée, une mission serait vérifiée sur un verdict qu'aucun agent n'a rendu sur ce code.
- **Cas d'utilisation** : UC-14

### BR-106 — Le verdict que le système lit est celui que l'agent a rendu

- **Statut** : Validé
- **Règle** : Le système doit garantir que le verdict qu'il lit pour un run est celui que l'agent de ce run a rendu.
- **Critère de conformité** : un verdict dont le système ne peut pas garantir qu'il vient de l'agent du run ne compte pas, et la mission n'est pas vérifiée sur lui. La garantie est prouvée par exécution avant toute fusion par nunki. Comment la tenir reste ouvert (OD-17).
- **Exemples** :
  - BR-106.E1 (nominal) — Étant donné l'agent security de « m1 » qui rend « rien à signaler » sur le commit de tête, quand la vérification lit le verdict, alors elle lit « rien à signaler », de cet agent et de ce run.
  - BR-106.E2 (échec) — Étant donné un verdict que l'agent security de ce run n'a pas rendu, quand la vérification le lit, alors il ne compte pas, et « m1 » n'est pas vérifiée.
- **Source** : R-4 ; OD-17 ; décideur, 2026-11-29, Q1.28 a (OD-17 à trancher avant toute fusion par nunki) et Q1.32 c (prouver d'abord par exécution) ; Q1.29 a (`design/` nomme l'exigence, jamais le chemin d'attaque). *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.89) : le nom de l'agent security.
- **Justification** : le verdict est ce sur quoi le système conclut. Un verdict qui ne vient pas de l'agent ne prouve rien.
- **Priorité** : Must — relâchée, une mission pourrait être vérifiée sur un verdict qu'aucun agent n'a rendu, sans que rien ne le dise.
- **Cas d'utilisation** : UC-14

### BR-107 — Un nouveau commit rend caducs les verdicts qui le précèdent dans le même lot

- **Statut** : Validé
- **Règle** : Quand un commit suit un verdict dans le même lot, ou à la fin de la fonctionnalité, le système doit tenir ce verdict pour caduc, sauf celui du contrôle de sécurité d'un lot que seuls des tests suivent.
- **Critère de conformité** : au retour d'un volet, les portes et la mutation se rejouent sur le nouveau commit de tête ; l'agent code reviewer, puis l'agent security, lisent ce qui a changé depuis leur verdict. Si seuls des tests ont changé depuis le dernier commit que l'agent security a contrôlé, son verdict tient, et ces commits sont nommés « non attaqués par l'agent security » ; sinon, son contrôle est dû de nouveau (BR-204). Les verdicts d'un lot terminé restent acquis : le lot suivant ajoute ses commits au-dessus, et ses propres contrôles les jugent. À la fin de la fonctionnalité, rien ne tient : un commit venu après le verdict de l'agent QA ou du contrôle complet de la fonctionnalité les fait rejouer tous les deux, en entier (BR-332). La base que la forge ajoute au moment de fusionner suit BR-205. Une décision sur un constat, elle, tient tant que le code qu'il vise n'a pas changé (BR-347). Qu'un volet qui ne change que des tests rejoue la mutation et la code review relève d'OD-11.
- **Exemples** :
  - BR-107.E1 (nominal) — Étant donné le lot « L1 », « conforme » et « rien à signaler » sur le commit « c1 », puis un volet qui change du code de production au commit « c2 », quand la vérification reprend, alors les portes se rejouent sur « c2 », puis l'agent code reviewer et l'agent security lisent ce qui a changé.
  - BR-107.E2 (limite) — Étant donné « L1 » terminé sur « c2 », quand le lot « L2 » commite « c3 », alors les verdicts de « L1 » valent toujours.
  - BR-107.E3 (limite) — Étant donné « rien à signaler » sur « c1 », puis un volet du même lot qui n'ajoute que des tests, au commit « c2 », quand la vérification arrive à la sécurité, alors l'agent security n'est pas relancé, et « c2 » est nommé « non attaqué par l'agent security ».
  - BR-107.E4 (échec) — Étant donné ce même verdict sur « c1 », puis un volet qui change du code de production au commit « c2 », quand la vérification arrive à la sécurité, alors le verdict sur « c1 » ne compte plus.
  - BR-107.E5 (limite) — Étant donné l'agent QA « conforme » sur « f1 », puis un lot de correction qui n'ajoute que des tests, terminé sur « f2 », quand la vérification reprend, alors l'agent QA et le contrôle complet de la fonctionnalité sont rejoués sur « f2 ».
- **Source** : SRC-1 § 4.5 (« Un nouveau commit du codeur rend caducs l'`INTEGRATED` et le `CLEAR` précédents » ; « `push`, tours épuisés » : les commits « non attaqués par l'agent sécurité » ; « Une acceptation vaut pour un `HEAD` »). Décideur, 2026-12-22, Q2.65 a : du code de production changé rend caduc le verdict de sécurité. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.88, Q2.91, Q2.93 d) : ce que relisent les agents au retour d'un volet, et ce qui se rejoue après un lot de correction ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : un seul cas gardé sur trois, les tests seuls, et les verdicts acquis d'un lot terminé. *Révisée le 2026-12-27* (décideur, Q2.97 a) : la décision sur un constat ne tombe plus avec le verdict.
- **Justification** : un verdict sur un code qui a changé ne dit rien du code livré.
- **Priorité** : Must — relâchée, une correction du codeur serait livrée sans qu'aucun agent l'ait vue.
- **Cas d'utilisation** : UC-14

### BR-108 — Un contrôle rouge renvoie le lot au codeur, en volet

- **Statut** : Validé
- **Règle** : Quand un contrôle d'un lot est rouge, le système doit renvoyer le lot au codeur, en volet.
- **Critère de conformité** : sont rouges une porte, la contre-épreuve, un rapport d'écarts bloquant de l'agent code reviewer (BR-115), et un rapport de sécurité que le niveau d'exigence dit bloquant (BR-188). Les autres rapports vont à l'agent arbitre (BR-189, BR-314). Le constat vit dans le journal du rôle qui l'a fait. Le système le porte, daté, au fichier de suivi du codeur, dans ce lot seul si c'est un constat de sécurité tu (BR-346) ; les agents ne se parlent jamais directement, et seul le codeur touche au code métier. Un constat de la sécurité mécanique qu'aucune action d'agent ne ferme (BR-280), ou un commit interdit qui a quitté le slot (BR-298), n'est pas renvoyé : c'est un problème majeur. Aucun humain n'est attendu pour un renvoi. Chaque volet compte dans la borne du lot (BR-109). Un rouge qui n'est celui d'aucun lot en cours ouvre un lot de correction (BR-332).
- **Exemples** :
  - BR-108.E1 (nominal) — Étant donné l'agent code reviewer qui rapporte un bug `HIGH` dans le lot « L1 », quand la vérification le lit, alors « L1 » retourne au codeur en volet, et le constat est dans le fichier de suivi, daté.
  - BR-108.E2 (limite) — Étant donné « m1 » au niveau standard, un volet restant à « L1 », et l'agent security qui rapporte un constat `HIGH`, quand la vérification le lit, alors « L1 » retourne au codeur en volet, avec le rapport pour cause, sans attendre personne.
- **Source** : SRC-1 § 2 (« Un agent ne corrige jamais son propre constat »), § 4.5 (« L'échec revient toujours au codeur » ; « Le constat vit dans le journal du rôle qui l'a fait, et c'est le HQ qui le porte au codeur, dans son `FOLLOWUP_HQ.md`, daté. L'agent ne parle jamais directement à un autre agent » ; `iterate` : « C'est un geste, pas un défaut ») ; OD-3, tranchée. *Révisée le 2026-12-22* (décideur, Q2.34, Q2.35 a) : SRC-1 § 4.5 arrêtait la mission sur les constats jusqu'au geste du HQ. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-280 : l'exception. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.88, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : le volet reste dans son lot. *Révisée le 2026-12-27* (décideur, Q2.99 a) : qui lit un constat tu.
- **Justification** : seul le codeur commite le code métier. Tout passe par des fichiers, pour que la perte d'une session ne perde rien (SRC-1 § 4.5).
- **Priorité** : Must — relâchée, un constat se perdrait entre deux agents, et la mission continuerait sur un code que personne n'a corrigé.
- **Cas d'utilisation** : UC-14

### BR-109 — Les volets sont bornés dans chaque lot

- **Statut** : Validé
- **Règle** : Quand la borne des volets d'un lot est atteinte, le système doit arrêter la mission sur un problème majeur au lieu d'ouvrir un volet.
- **Critère de conformité** : chaque lot, de correction compris, a droit à [seuil à fixer] volets (OD-56), réglés dans la configuration du projet et dans le cadre, le cadre primant. À zéro, le premier rouge est un problème majeur (BR-180). Pour une borne de trois, les trois premiers rouges du lot ouvrent chacun un volet ; le quatrième rend la mission, avec les quatre causes côte à côte et une évaluation du travail (BR-322). Les volets se comptent par leurs causes enregistrées, jamais par un compteur qu'un geste remet à zéro. Ceux que nunki ouvre sur l'avis de l'agent arbitre comptent aussi (BR-141, BR-189). Aller au-delà est une décision de l'arbitre humain, un volet à la fois, par la reprise (UC-20) ; nunki ne l'accorde jamais seul. Ce qui suit le dernier lot a sa propre borne (BR-333).
- **Exemples** :
  - BR-109.E1 (nominal) — Étant donné une borne de trois volets par lot, et aucun volet ouvert dans « L1 », quand une porte de « L1 » est rouge, alors « L1 » retourne au codeur en volet.
  - BR-109.E2 (limite) — Étant donné une borne de zéro volet, quand une porte de « L1 » est rouge, alors c'est un problème majeur, qui nomme la cause, et aucun volet n'est ouvert.
  - BR-109.E3 (limite) — Étant donné « m1 » rendue à l'arbitre humain, les volets de « L1 » épuisés, quand il la reprend en accordant un volet, alors un seul volet est ouvert, et la décision est écrite.
  - BR-109.E4 (limite) — Étant donné une borne de trois volets par lot, les trois de « L1 » dépensés, quand « L1 » est rouge pour la quatrième fois, alors « m1 » est rendue sur un problème majeur, et la remise met les quatre causes côte à côte.
  - BR-109.E5 (limite) — Étant donné la même borne, et « L1 » terminé après deux volets, quand « L2 » est rouge pour la première fois, alors il reste encore deux volets à « L2 » après celui-ci.
- **Source** : SRC-1 § 4.5 (« La boucle est bornée, et la borne est un paramètre : trois volets par défaut » ; « la mettre à zéro n'est pas « sans limite » mais « aucune itération : le premier rouge remonte » » ; « les volets se comptent par la longueur de leurs causes enregistrées, jamais par un compteur qu'un verbe remet à zéro, et la dépasser est une décision du HQ, un volet par `retry`, écrite »), § 7 ; OD-10 a (décideur, 2026-12-22, Q2.73 a) : la remise au quatrième rouge, comme le code. *Révisée le 2026-12-22* (décideur, Q2.34, Q2.37 a) : la borne atteinte est un problème majeur. *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 : la borne se compte par lot, là où SRC-1 § 4.5 la comptait sur toute la vie de la mission ; sa valeur relève d'OD-56.
- **Justification** : une boucle sans borne peut consommer une nuit de fenêtre (SRC-1 § 7). Comptée sur toute une fonctionnalité, la borne arrêterait une mission dont chaque lot avance.
- **Priorité** : Must — relâchée, un lot que le codeur ne sait pas réparer tournerait jusqu'à vider la fenêtre du compte, sans que personne le voie.
- **Cas d'utilisation** : UC-14, UC-20

### BR-110 — Les tours de sécurité sont bornés par le niveau d'exigence

- **Statut** : Remplacé par BR-334 (2026-12-23, *Proposition IA* de l'analyste métier, lot Q, d'après Q2.88, Q2.91 et Q2.92 : les volets d'un lot et les lots de correction bornent les contrôles de sécurité, plus un nombre de tours)
- **Règle** : Quand les tours de sécurité de son niveau d'exigence sont épuisés, le système ne doit plus lancer l'agent sécurité pour la mission, sauf pour un tour ajouté (BR-204).
- **Critère de conformité** : un tour est un verdict que l'agent sécurité conclut. Le prototype n'en a aucun, le niveau standard un, le niveau critique trois. Tours épuisés, du code à attaquer changé depuis reçoit un tour ajouté (BR-204). Le dernier verdict décide : « rien à signaler » mène la mission à vérifiée ; des constats repartent au codeur ou vont à l'agent arbitre (BR-188, BR-189). La borne ne vérifie jamais seule. Les commits venus après le dernier tour, qui ne touchent que des tests, sont nommés « non attaqués par l'agent sécurité » (BR-107). Une mission qui expose une surface ne peut pas être un prototype (BR-66).
- **Exemples** :
  - BR-110.E1 (nominal) — Étant donné « m1 » au niveau critique, un tour joué, puis un volet, quand la vérification arrive à la sécurité, alors l'agent sécurité est lancé pour le deuxième tour.
  - BR-110.E2 (limite) — Étant donné « m1 » au niveau standard, son tour joué avec « rien à signaler », puis un volet qui n'ajoute que des tests, quand la vérification arrive à la sécurité, alors l'agent n'est pas relancé, et « m1 » est vérifiée.
  - BR-110.E3 (échec) — Étant donné « m1 » au niveau standard, son tour et un tour ajouté joués, le dernier avec un constat `MEDIUM`, puis un volet qui n'ajoute que des tests, quand la vérification arrive à la sécurité, alors l'agent n'est pas relancé, et « m1 » n'est pas vérifiée : le constat va à l'agent arbitre.
- **Source** : SRC-1 § 4.5 (« Les tours de sécurité sont bornés par le niveau d'exigence. Un tour est un verdict que l'agent sécurité conclut (`CLEAR` ou `FINDINGS`) : aucun au niveau `prototype`, un au niveau `standard`, trois au niveau `critical` » ; « la borne ne vérifie jamais seule »). *Révisée le 2026-12-22* (décideur, Q2.35 a, Q2.41 c, Q2.50 a) : le tour de plus, le tour d'une fusion de la base, et les constats qui vont à l'agent arbitre au lieu du HQ. *Révisée le 2026-12-22* (décideur, Q2.65 a) : un tour ajouté par changement du code de production, quelle qu'en soit la cause. *Révisée aussi* par Q2.73 a (OD-28 a) : la surface exposée d'un prototype. *Révisée le 2026-12-22* (décideur, Q2.76) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : ce que l'intégrateur change hors des tests.
- **Justification** : un tour coûte cher, et le niveau d'exigence dit combien en vaut la mission. Une borne qui vérifierait seule ferait un vert de ce que personne n'a tranché.
- **Priorité** : Must — relâchée, des tours épuisés pourraient vérifier une mission dont le dernier tour a des constats : un vert creux.
- **Cas d'utilisation** : UC-14

### BR-204 — Du code à attaquer changé après un contrôle de sécurité est contrôlé de nouveau

- **Statut** : Validé
- **Règle** : Quand du code à attaquer a changé dans un lot après le dernier commit que l'agent security a contrôlé, le système doit lui faire contrôler ce changement avant que le lot soit terminé.
- **Critère de conformité** : le code à attaquer est tout ce qu'un commit change hors des tests : le code de production, script de lancement et ordre des migrations compris. Ce que le système ne sait pas classer en est. Sont des tests la zone de tests et la zone des tests fonctionnels. Ni l'auteur du changement ni sa cause ne comptent. Un changement qui ne touche que des tests n'ouvre aucun contrôle (BR-107). Plusieurs volets venus avant l'étape de sécurité partagent un seul contrôle. Si le dernier commit contrôlé n'est plus sur la branche (BR-297), un contrôle est dû de même. Ces contrôles n'ont pas de borne à eux : la borne des volets du lot les borne (BR-109). Une interruption ne rejoue pas un contrôle conclu (BR-89). Une mission dont la forme n'appelle pas l'agent security n'en doit aucun. Après le dernier lot, le contrôle complet de la fonctionnalité juge tout (BR-335).
- **Exemples** :
  - BR-204.E1 (nominal) — Étant donné le lot « L1 », dont le contrôle a rapporté un `HIGH` sur « c4 », et le codeur qui le corrige en volet, dans le code de production, au commit « c5 », quand la vérification arrive à la sécurité, alors l'agent security contrôle ce changement sur « c5 ».
  - BR-204.E3 (nominal) — Étant donné « rien à signaler » sur « c1 », puis un volet pour une contre-épreuve rouge qui change une fonction au commit « c2 », quand la vérification arrive à la sécurité, alors l'agent security contrôle ce changement sur « c2 ».
  - BR-204.E4 (limite) — Étant donné le même verdict, puis un volet qui n'ajoute que des tests au commit « c2 », quand la vérification arrive à la sécurité, alors aucun contrôle ne se joue, et « c2 » est nommé « non attaqué par l'agent security ».
  - BR-204.E6 (échec) — Étant donné un contrôle qui rapporte de nouveau un constat bloquant, et aucun volet restant à « L1 », quand la vérification lit le verdict, alors c'est un problème majeur, et aucun contrôle ne suit.
  - BR-204.E8 (limite) — Étant donné « rien à signaler » sur « c1 », puis un volet qui ne change que le script de lancement au commit « c2 », quand la vérification arrive à la sécurité, alors l'agent security contrôle ce changement sur « c2 ».
- **Source** : décideur, 2026-12-22, Q2.65 a (« chaque volet qui touche du code de production a son tour, les volets bornant la boucle »), Q2.76 b (ce qui n'est pas un test est attaqué aussi) ; OD-14, tranchée. La règle réunit Q2.41 c et Q2.50 a, et remplace BR-224. *Proposition IA* de l'analyste métier, lot N et lot O (2026-12-22) : ce qui est du code de production, et le terme « code à attaquer ». *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.88 : la sécurité relit ce qui a changé) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : plus de tour du niveau d'exigence, donc plus de tour ajouté (BR-334).
- **Justification** : personne ne lit la pull request avant la fusion (Q2.36). Du code que l'agent security n'a pas vu y entrerait sans que personne l'ait attaqué, quelle que soit la raison de son écriture.
- **Priorité** : Must — relâchée, du code que l'agent security n'a jamais vu serait fusionné sans que personne le lise.
- **Cas d'utilisation** : UC-14, UC-19, UC-23

### BR-224 — Une fusion de la base par le codeur reçoit son propre tour de sécurité, une fois les tours épuisés

- **Statut** : Remplacé par BR-204 (2026-12-22, décideur, Q2.65 a : tout changement du code de production après le dernier tour a le sien, la fusion de la base comprise)
- **Règle** : Quand le codeur fusionne la base après un conflit et qu'il ne reste aucun tour de son niveau d'exigence, le système doit lancer l'agent sécurité une fois pour cette fusion.
- **Critère de conformité** : le volet qu'ouvre un conflit avec la base (BR-206) doit un tour, un seul. S'il reste un tour du niveau d'exigence, c'est ce tour qui attaque la fusion, et rien ne s'ajoute. Sinon, le tour de la fusion se joue quand la vérification arrive à la sécurité, sur le commit de tête, à la place de l'étape de sécurité (BR-92). Son compte est gardé avec le volet dans l'état de la mission : une interruption ne le rejoue pas une fois conclu (BR-89, BR-96). Un nouveau conflit, plus tard, est un nouveau volet, avec son propre tour ; la borne des volets borne donc ces tours (BR-109). Ce tour ne prend pas le tour de plus de BR-204, et n'en rend pas un second. Son verdict devient le dernier verdict. Ses constats suivent les règles ordinaires : nunki lève seul des `LOW` et des `INFO` (BR-151), un rapport bloquant repart seul au codeur, en volet (BR-188), et le reste va à l'agent arbitre (BR-189). La correction d'un de ces constats est attaquée par le tour de plus s'il n'a pas été joué ; sinon plus rien ne l'attaque, et le rapport va à l'agent arbitre (BR-204, BR-189). Une mission dont la forme n'appelle pas l'agent sécurité ne doit pas ce tour.
- **Exemples** :
  - BR-224.E1 (nominal) — Étant donné « m1 » au niveau standard, son seul tour joué, et le codeur qui fusionne la base en volet au commit « c7 », quand la vérification arrive à la sécurité, alors l'agent sécurité est lancé une fois sur « c7 ».
  - BR-224.E2 (limite) — Étant donné ce tour qui rapporte un `HIGH`, un volet restant et le tour de plus non joué, quand le codeur le corrige au commit « c8 », alors le tour de plus attaque « c8 », et aucun autre tour n'est dû.
  - BR-224.E3 (limite) — Étant donné « m1 » au niveau critique, un de ses trois tours encore à jouer, quand le codeur a fusionné la base, alors ce tour attaque la fusion, et aucun tour ne s'ajoute.
  - BR-224.E4 (limite) — Étant donné une fusion de la base déjà attaquée par son tour, quand la base avance encore avec un conflit et qu'un volet reste, alors ce nouveau volet a son propre tour.
  - BR-224.E5 (échec) — Étant donné ce tour qui rapporte un `HIGH` et aucun volet restant, quand la vérification lit le verdict, alors c'est un problème majeur, et aucun tour ne suit.
- **Source** : décideur, 2026-12-22, Q2.50 a (« un tour de sécurité pour cette fusion »), Q2.43 a. SRC-1 § 4.5 (« Les tours de sécurité sont bornés par le niveau d'exigence ») n'en joue aucun au-delà de la borne : la règle s'en écarte par Q2.50 a. *Proposition IA* : le compte à part de celui de BR-204, et le tour du niveau d'exigence qui suffit quand il en reste un.
- **Justification** : résoudre un conflit écrit du code neuf, à la rencontre de deux travaux. Personne ne l'a attaqué, et personne ne lit la pull request avant la fusion (Q2.36).
- **Priorité** : Must — relâchée, le code d'une résolution de conflit entrerait dans la branche cible sans que l'agent sécurité l'ait vu.
- **Cas d'utilisation** : UC-14, UC-19, UC-23

### BR-111 — Une étape que la forme n'appelle pas est absente par déclaration validée

- **Statut** : Validé
- **Règle** : Si la forme ou le niveau d'exigence d'une mission n'appelle pas une étape, alors le système doit la dire absente par déclaration validée, jamais sautée ni verte.
- **Critère de conformité** : une mission sans surface exposée n'appelle pas l'agent security. Une mission sans services n'en lève aucun, et l'agent QA est dû quand même. Une mission sans spécification n'exécute pas de critères (BR-84), et l'agent QA juge face aux lots du cadre (BR-331). Seul un prototype n'appelle ni l'agent code reviewer, ni l'agent QA (BR-323) ; il n'a pas d'agent security non plus (BR-66). La sécurité mécanique est toujours jouée. Le résumé de la vérification nomme chaque étape absente. Une mission déclarée sans services ou sans agent security, dont un commit touche un chemin que le projet réserve à ces étapes, rend la porte de périmètre rouge, et la porte dit pourquoi.
- **Exemples** :
  - BR-111.E1 (nominal) — Étant donné « m1 » en code seul, quand elle est vérifiée, alors le résumé dit l'agent security absent par déclaration validée, et l'agent QA joué.
  - BR-111.E2 (échec) — Étant donné « m1 » déclarée sans agent security, dont un commit touche un chemin que le projet réserve à l'authentification, quand la porte de périmètre se joue, alors elle est rouge, et dit pourquoi.
- **Source** : SRC-1 § 2 (« une mission sans surface exposée n'appelle pas l'agent sécurité » ; la sécurité mécanique « jouée comme portes du HQ sur chaque mission » ; les « chemins qui interdisent de sous-déclarer » : un commit sous l'un d'eux « rend rouge, à la porte de périmètre, une mission déclarée `integration: none` ou `security: gates`, avec le message qui dit pourquoi »), § 4.5 (« elle est absente par déclaration validée, et le résumé de `nunki verify` le dit en ces mots »). *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.87) : l'intégrateur disparaît ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : l'agent QA dû sans services et sans spécification, et ce dont un prototype se passe.
- **Justification** : un vert doit dire ce qui a été joué. Une étape tue serait lue comme passée (SRC-1 § 2 : forcer une étape donnerait « le vert creux que ce projet refuse »).
- **Priorité** : Must — relâchée, un résumé laisserait croire qu'une étape a été jouée : un vert creux.
- **Cas d'utilisation** : UC-14

### BR-112 — Une campagne de mutation n'est verte que sur une mesure faite

- **Statut** : Validé
- **Règle** : Si une campagne de mutation n'a pas mesuré, alors le système ne doit jamais rendre la porte de mutation verte.
- **Critère de conformité** : aux niveaux standard et critique, chaque lot, de correction compris, doit une campagne, puis une contre-épreuve ; un prototype ne doit rien. Le système lance la campagne lui-même, quand les autres portes du lot sont vertes, sur ce que le lot change ; elle se rejoue au retour d'un volet (BR-107). Il joue la contre-épreuve du lot sur son commit de tête, quand ses autres étapes sont vertes. À la fin de la fonctionnalité, aucune campagne n'est due, sauf celle qu'un recadrage rend due (BR-249) : une contre-épreuve, sur le haut de la stack, mesure de nouveau ce qui a changé depuis les campagnes des lots, ce que le codeur a résolu dans un conflit avec la base compris (BR-330). Une campagne n'a mesuré que si elle a dit être allée au bout ; sinon, rien n'est enregistré, et la vérification suivante en lance une vraie. Une campagne arrêtée à son délai, ou à une limite de la mission (BR-99), est incomplète : elle ne rend jamais la porte verte, garde les survivants déjà rapportés, et suit BR-148. Au niveau critique, la porte est verte quand chaque survivant a une issue ; un survivant sans issue retourne au codeur en volet (BR-108 ; UC-18). Au niveau standard, elle l'est quand la part de mutants tués atteint le seuil de mutation du cadre, 80 % par défaut. Cette part est celle des mutants essayés moins les survivants restés sans issue, rapportés aux essayés. Un survivant sans issue y est compté dans la note de la porte, et ne la rend pas rouge à lui seul. Une issue tranchée, équivalent ou accepté tel quel (BR-182), compte comme une issue aux deux niveaux, et la note la compte à part des mutants tués. Une mission prototype, sans campagne, ne va pas plus loin que la pull request (BR-190).
- **Exemples** :
  - BR-112.E1 (nominal) — Étant donné « m1 » au niveau critique, dont chaque survivant a une issue, quand la porte de mutation se joue, alors elle est verte.
  - BR-112.E2 (échec) — Étant donné une campagne dont le conteneur a disparu avant qu'elle dise être allée au bout, quand la porte de mutation se joue, alors elle n'est pas verte, rien n'est enregistré, et une nouvelle campagne est due.
  - BR-112.E3 (limite) — Étant donné « m1 » au niveau standard, un seuil de 80 %, et 80 % des mutants tués, quand la porte de mutation se joue, alors elle est verte.
  - BR-112.E4 (limite) — Étant donné « m1 » au niveau prototype, quand les portes de son lot se jouent, alors aucune campagne n'est due.
  - BR-112.E5 (limite) — Étant donné « m1 » au niveau standard, un seuil de 80 %, 90 % des mutants tués, et un survivant sans issue, quand la porte de mutation se joue, alors elle est verte, et sa note compte ce survivant.
  - BR-112.E6 (limite) — Étant donné « L1 » terminé, quand la campagne de « L2 » se joue, alors elle ne mute que ce que « L2 » change.
- **Source** : SRC-1 § 4.4 (porte 7 : « Pas de seuil au niveau `critical` : la porte est verte quand chaque survivant a reçu une des trois issues » ; « Au niveau `standard`, elle est verte quand la part de mutants tués […] atteint `mutation_threshold` » ; « Une campagne qui n'a rien mesuré n'est jamais verte, à aucun niveau » ; « Une campagne n'est une mesure qu'une fois qu'elle a dit l'être » ; « Une campagne, puis une contre-épreuve » ; « C'est `nunki` qui la lance, pas l'humain » ; « Une campagne arrêtée court est incomplète, et c'est au HQ de choisir »), § 4.1 (le seuil de mutation : « un pourcentage entier de 1 à 100, 80 par défaut »). *Révisée le 2026-12-22* (décideur, Q2.34, Q2.38 a, Q2.47 a) : la campagne incomplète va à l'agent arbitre, un survivant accepté tel quel compte comme une issue, et un prototype s'arrête à la pull request. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot P (2026-12-22), d’après la seconde relecture critique : la campagne arrêtée à une limite de la mission. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.88, Q2.93 b) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : une campagne par lot, avant la code review, et ce que mesure la contre-épreuve de la fin.
- **Justification** : une porte de mutation qui ne peut pas dire « je n'ai pas pu mesurer » ment (SRC-1 § 4.4).
- **Priorité** : Must — relâchée, une campagne tuée en route serait lue comme « rien n'a survécu » : un vert creux.
- **Cas d'utilisation** : UC-14

### BR-113 — Une mesure qui dépasse son seuil rend sa porte de mesure rouge

- **Statut** : Validé
- **Règle** : Si une mesure de ce qu'un lot change dépasse son seuil, alors le système doit rendre sa porte de mesure rouge.
- **Critère de conformité** : les portes de mesure sont deux : le score de complexité risquée de chaque fonction que le lot change, et la part de code dupliqué dans ce qu'il change. Leurs seuils, et le sens de leur borne : [seuil à fixer] (OD-30). Seul compte ce qui est nouveau depuis le commit d'où part le lot ; en haut de la stack, depuis la base (BR-330). Une porte de mesure qui n'a pas pu se jouer suit BR-93. Une porte rouge renvoie le lot au codeur, en volet (BR-108).
- **Exemples** :
  - BR-113.E1 (nominal) — Étant donné « L1 », dont chaque fonction changée reste sous le seuil de complexité risquée, quand la porte de mesure se joue, alors elle est verte.
  - BR-113.E2 (échec) — Étant donné une fonction changée par « L1 » au-dessus du seuil de complexité risquée, quand la porte de mesure se joue, alors elle est rouge, et nomme la fonction et son score.
  - BR-113.E3 (limite) — Étant donné une fonction au-dessus du seuil, que « L1 » n'a pas changée, quand la porte de mesure se joue, alors elle ne la compte pas.
- **Source** : périmètre 16 (« Ce que swarm-forge confie à un rôle, nunki le confie à une porte partout où une mesure peut le vérifier : par exemple, le score CRAP (Change Risk Anti-Patterns) et les doublons » ; « Les seuils de ces portes sont à fixer en phases 2 et 3 ») ; décideur, 2026-12-15, Q2.2 a ; OD-30. Que seul le nouveau compte : *Proposition IA*, par analogie avec SRC-1 § 4.4 (« ce qui est nouveau depuis la base appartient à la mission, ce qui préexiste appartient au projet »). *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.88) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la mesure se joue lot par lot.
- **Justification** : une mesure ne se lasse pas, là où un rôle de nettoyage coûte un agent (périmètre 16).
- **Priorité** : Should — relâchée, du code trop complexe ou dupliqué passerait : coûteux, mais visible à la relecture.
- **Cas d'utilisation** : UC-14

### BR-114 — Une mission n'est vérifiée que si les critères d'acceptation de ses lots passent

- **Statut** : Validé
- **Règle** : Le système ne doit déclarer vérifiée une mission que si chaque critère d'acceptation de ses lots a été exécuté, et est passé, sur le commit de tête.
- **Critère de conformité** : les critères s'exécutent une fois tous les lots terminés, à l'étape de l'agent QA (BR-331), sur le haut de la stack. L'agent QA écrit les scénarios et leurs étapes dans la zone des tests fonctionnels (BR-104). Le système les fait exécuter par l'outil que le projet déclare, et lit son rapport ; il n'écrit rien dans le dépôt. Un scénario exécuté qui échoue est un écart du code, et ouvre un lot de correction, sauf si l'agent arbitre l'a déjà écarté et que l'agent QA l'a laissé tel quel (BR-332). Quatre défauts sont ceux de l'agent QA, et lui coûtent une tentative (BR-95) : un critère sans scénario ; un scénario dont les étapes diffèrent de celles de la spécification figée (BR-62) ; un scénario absent du rapport ; une étape non définie, en attente ou sautée. Une mission sans spécification n'a pas cette étape, par déclaration validée, et ne va pas plus loin que la pull request (BR-84, BR-85). Un prototype, qui n'a pas d'agent QA (BR-323), et une mission de durcissement, dont le lot ne cite aucun critère (BR-276), ne l'ont pas non plus.
- **Exemples** :
  - BR-114.E1 (nominal) — Étant donné le lot « L1 » de « m1 » qui cite « AC-3 », et un scénario de « AC-3 » aux étapes de la spécification figée, exécuté et passé, quand la porte se joue, alors elle est verte.
  - BR-114.E2 (échec) — Étant donné un scénario de « AC-3 » dont une étape diffère de la spécification figée, quand la porte se joue, alors elle est rouge, nomme « AC-3 » et l'étape, et l'agent QA est relancé.
  - BR-114.E3 (échec) — Étant donné un scénario de « AC-3 » dont une étape est restée en attente, quand la porte se joue, alors elle est rouge, et l'agent QA est relancé.
  - BR-114.E4 (limite) — Étant donné « m1 » sans spécification, quand ses contrôles se jouent, alors cette étape est dite absente par déclaration validée.
  - BR-114.E5 (échec) — Étant donné un scénario de « AC-3 » complet, exécuté, et qui échoue, quand la porte se joue, alors elle est rouge, et un lot de correction s'ouvre.
- **Source** : périmètre 19 (« nunki lit et valide mécaniquement une spécification écrite avec le guide, et exécute ses critères ») ; BO-8 ; BO-11 ; décideur, 2026-12-19, Q2.21 a et Q2.22 a ; *proposition de SRC-2* (« En bref » 3 et 4 ; « Nouveau dans ce brouillon » 1, 3 et 4 ; § 4.2, « 9. acceptation »), gardée (décideur, 2026-12-22, Q2.74 a) ; OD-22. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après UC-27 : la mission de durcissement. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.87, Q2.92) : l'agent QA joue les tests fonctionnels, à la fin ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : il écrit les scénarios et toutes leurs étapes, qu'OD-7 a partageait entre le codeur et l'intégrateur, ses propres défauts lui coûtent une tentative, et un prototype n'a pas cette étape. Décideur, 2026-12-27, Q2.96 a et c : l'agent QA écrit les scénarios, et un prototype n'exécute pas ses critères. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la seconde relecture (T4) : le scénario écarté puis laissé tel quel.
- **Justification** : sans critère exécuté, la conformité n'est pas prouvée (SRC-2, « Nouveau dans ce brouillon » 1). Écrits par un autre que le codeur, les scénarios disent la spécification, et non ce que le code fait déjà.
- **Priorité** : Must — relâchée, une mission serait dite conforme à une spécification dont les critères n'ont pas tourné : un vert creux (BO-7, BO-8).
- **Cas d'utilisation** : UC-14

### BR-115 — L'agent code reviewer juge chaque lot, face à la spécification figée

- **Statut** : Validé
- **Règle** : Quand les portes d'un lot sont vertes, le système doit faire juger ce lot par l'agent code reviewer.
- **Critère de conformité** : la règle vaut pour chaque lot, de correction compris, d'une mission qui n'est pas un prototype (BR-323). L'agent cherche ce qu'une porte ne voit pas : un bug, un test qui ne prouve rien, un lot qui s'éloigne du sens de la spécification, du code qu'aucun critère ne demande, un mot contraire au glossaire. Il lit ce que le lot change, les critères qu'il cite, le glossaire, les décisions d'architecture et les règles de conception. Sans critère cité, il juge face aux lots du cadre figé (BR-84, BR-276). Il peut faire exécuter du code, sur une copie ; il ne change rien. Il rend « conforme », ou des écarts, chacun avec une sévérité, pour le commit de tête du lot (BR-105). Un rapport qui porte un écart `HIGH`, ou dont la sévérité ne se lit pas, est bloquant, et repart seul au codeur, en volet (BR-108). Les autres écarts vont à l'agent arbitre (BR-314), comme ceux que le codeur conteste (BR-321). Le nombre de ses verdicts n'a pas de borne à lui : la borne des volets du lot suffit (BR-109). Un verdict qui manque est une tentative échouée, et le lot n'est pas terminé (BR-94). Ni le verdict ni son texte ne sont publiés (BR-168).
- **Exemples** :
  - BR-115.E1 (nominal) — Étant donné « m1 » au niveau standard, et les portes du lot « L1 » vertes, quand la vérification continue, alors l'agent code reviewer est lancé sur « L1 », avant l'agent security.
  - BR-115.E2 (limite) — Étant donné « m1 » au niveau prototype, quand elle est vérifiée, alors le résumé dit l'agent code reviewer absent par déclaration validée.
  - BR-115.E3 (échec) — Étant donné un écart `HIGH` rapporté sur « L1 », et un volet restant, quand la vérification le lit, alors « L1 » retourne au codeur en volet, sans demander d'avis.
  - BR-115.E4 (limite) — Étant donné un seul écart `LOW` rapporté sur « L1 », quand la vérification le lit, alors l'écart va à l'agent arbitre, et aucun volet ne s'ouvre avant son avis.
- **Source** : décideur, 2026-12-22, Q2.88, Q2.89 (« L'agent code reviewer prend la place de l'agent d'évaluation »), Q2.92 (« à chaque lot, l'agent code reviewer vérifie aussi que le lot va dans le sens de la spécification ») ; périmètre 17 ; *proposition de SRC-2* (« En bref » 4 et 10 ; § 4.2, « L'agent relecteur »), gardée (décideur, 2026-12-22, Q2.74 a) ; OD-9 a (décideur, 2026-12-22, Q2.73 a) : seuls les écarts `HIGH` renvoient. *Révisée le 2026-12-22* (décideur, Q2.75) : l'agent est lancé pour toute mission qui n'est pas un prototype. *Révisée le 2026-12-23* ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : plus de nombre de tours, qu'OD-9 a prévoyait avant de ne renvoyer que les `HIGH`, puisque chaque lot borne ses volets ; et l'agent qui fait exécuter du code sans rien changer. Décideur, 2026-12-27, Q2.96 b : un écart sous `HIGH` va à l'agent arbitre.
- **Justification** : une porte vérifie qu'un test passe. Elle ne voit ni un test qui pilote une doublure, ni du code qu'aucun critère ne demande (SRC-2 § 4.2). Vu lot par lot, un écart coûte un lot, pas la fonctionnalité.
- **Priorité** : Must — relâchée, un écart que les portes ne voient pas serait livré sans que personne l'ait lu, puisque nunki fusionne sans relecture humaine (BO-8).
- **Cas d'utilisation** : UC-14

### BR-314 — Un écart de la code review qui ne repart pas seul va à l'agent arbitre

- **Statut** : Validé
- **Règle** : Quand un écart de la code review d'un lot ne bloque pas, ou que le codeur le conteste, le système doit le soumettre à l'agent arbitre.
- **Critère de conformité** : un écart ne bloque pas quand il est sous `HIGH` (BR-115). La contestation suit BR-321. L'agent arbitre n'est jamais l'agent code reviewer : qui critique ne tranche pas. Deux avis sont possibles, avec leur raison : « acceptable » et « à corriger ». « À corriger » ouvre un volet, avec la raison pour cause (BR-109), ou un lot de correction quand l'écart porte sur l'intégration de la base (BR-330, BR-332) ; sur un écart contesté, le lot reprend dans le même volet. Sous `HIGH`, nunki applique « acceptable », et la vérification continue : le décideur a admis que seuls les écarts `HIGH` repartent d'office (Q2.96 b). Un écart `HIGH`, ou dont la sévérité ne se lit pas, jugé « acceptable » est un problème majeur, car aucune règle déclarée ne le couvre (BR-180). Un écart que le codeur a corrigé n'est pas soumis : l'agent code reviewer relit ce qui a changé (BR-107). La décision est écrite et signée comme toute autre (BR-177). Un avis absent ou illisible suit BR-176. Aucun humain n'est attendu hors d'un problème majeur (BR-179).
- **Exemples** :
  - BR-314.E1 (nominal) — Étant donné la code review du lot « L1 », avec un seul écart `LOW` sur le glossaire, quand l'agent arbitre le juge acceptable avec sa raison, alors nunki garde la décision, et la vérification continue.
  - BR-314.E2 (limite) — Étant donné le même écart et un volet restant à « L1 », quand l'agent arbitre le juge à corriger, alors « L1 » retourne au codeur en volet, avec sa raison.
  - BR-314.E3 (échec) — Étant donné un écart `HIGH` de « L1 », renvoyé au codeur, qui le conteste avec sa raison, quand l'agent arbitre le juge acceptable, alors rien n'est accepté, et c'est un problème majeur.
- **Source** : décideur, 2026-12-27, Q2.96 b (« un écart de code review qui n'est pas `HIGH` va à l'agent arbitre »), qui revoit OD-9 a (décideur, 2026-12-22, Q2.73 a) ; décideur, 2026-12-21, Q2.34 (nunki n'attend personne) ; par analogie, BR-189. *Proposition IA* de l'analyste métier, lot N (2026-12-22) : les avis possibles, l'écart `HIGH` jugé acceptable, et celui jugé « corrigé », clos sans humain : ce n'est pas un écart accepté. *Révisée le 2026-12-22* (décideur, Q2.75) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : l'écart contesté. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.88, Q2.89, Q2.93 e) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : plus de tours ni d'avis « corrigé », puisque l'agent code reviewer relit après chaque volet.
- **Justification** : un écart mineur ne vaut pas un volet d'office, ni un humain ; mais quelqu'un d'autre que le codeur doit en juger.
- **Priorité** : Should — relâchée, l'écart attendrait un humain, ou passerait sans décision écrite : coûteux, mais visible au résumé.
- **Cas d'utilisation** : UC-14

### BR-316 — Un jugement sur le fond peut arrêter plus tôt, jamais prolonger

- **Statut** : Validé
- **Règle** : Le système ne doit laisser aucun jugement de l'agent code reviewer prolonger, relever ou lever une limite d'une mission.
- **Critère de conformité** : le travail des agents a deux contrôles, et aucun ne remplace l'autre. Le contrôle quantitatif est tenu par nunki, sur des nombres, sans juger le fond : les trois limites (BR-67), l'arrêt quand l'une est atteinte (BR-99, BR-95, BR-109, BR-333) et le run bloqué (BR-100). Le contrôle qualitatif est tenu par l'agent code reviewer, qui lit le travail réel : pendant un lot, sur un signal (BR-317), puis quand ses portes sont vertes (BR-115). Une limite atteinte arrête la mission, même si le travail est jugé bon. Un jugement défavorable arrête le run, même si aucune limite n'est proche (BR-318, BR-319). Un jugement absent ne change aucune limite (BR-320). Un jugement écarté ne rend une tentative qu'une fois par lot (BR-321) ; ensuite, le budget et le temps de travail bornent les jugements contestés. L'agent code reviewer ne corrige rien et ne tranche aucun désaccord : l'agent arbitre donne alors son avis, et c'est un autre agent (BR-321). Aucun humain n'est attendu hors d'un problème majeur (BR-179).
- **Exemples** :
  - BR-316.E1 (nominal) — Étant donné « m1 » loin de ses limites, et le lot « L1 » jugé « progresse » sur un signal de coût, quand le système lit ce jugement, alors le run continue, et aucune limite ne change.
  - BR-316.E2 (limite) — Étant donné « m1 » jugée « progresse » une minute plus tôt, quand son budget de tokens est atteint, alors « m1 » est rendue sur un problème majeur, et le budget ne change pas.
- **Source** : décideur, 2026-12-22, Q2.70 (« Conjointement le qualitatif + le quantitatif permettent de mieux contrôler le travail des agents » ; la qualité peut arrêter plus tôt, jamais prolonger) et Q2.75 a. *Proposition IA* de l'analyste métier, lot O (2026-12-22) : la règle réunit le modèle en un seul endroit. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot P (2026-12-22), d’après la seconde relecture critique : ce qui borne les jugements contestés. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.84, Q2.89, Q2.92) : l'agent code reviewer juge, sur un signal puis à la fin de chaque lot, et les lots de correction ont leur borne.
- **Justification** : un nombre ne voit pas un agent qui tourne en rond en dépensant peu. Un agent qui juge bon son sujet ne sait pas s'arrêter. Ensemble, ils bornent le coût et le sens.
- **Priorité** : Must — relâchée, l'avis d'un agent ferait dépenser plus que ce que le décideur a accepté, sans qu'il le sache (BO-4).
- **Cas d'utilisation** : UC-14

### BR-317 — Pendant un lot, le travail du codeur n'est jugé que sur un signal

- **Statut** : Validé
- **Règle** : Quand le même échec revient dans un lot, ou qu'un lot coûte anormalement cher, le système doit faire juger le travail du codeur par l'agent code reviewer.
- **Critère de conformité** : il n'y a que deux signaux, et nunki les voit seul, sans juger le fond. Le même échec : une porte ou un contrôle du lot est rouge une seconde fois pour la même cause nommée, le même test ou le même chemin, en tentative ou en volet ; chaque répétition est un signal. Le coût anormal : la dépense du lot passe [seuil à fixer] (OD-54) ; ce signal ne vient qu'une fois par lot. Un lot de correction compte comme un lot. Sans signal, aucun jugement n'est demandé : la code review du lot suffit (BR-115). Un run en cours continue pendant qu'il est jugé. Si aucun run n'est en cours, le jugement vient avant le lancement suivant. L'agent lit le travail réel : ce que le lot et l'arbre du slot ont changé, travail non commité compris, les tests, l'état que le codeur écrit, les décisions prises, hors du détail d'un constat tu (BR-346), et la spécification figée, ou les lots du cadre quand il n'y en a pas. Le récit du codeur ne suffit jamais. L'agent ne change rien dans le slot. Il rend un jugement parmi quatre, avec sa raison et l'état du travail qu'il a lu : « progresse », « tourne en rond », « hors du cadre », « impossible tel que cadré ». Le jugement est gardé dans l'état de la mission, et le suivi le montre. Un jugement rendu après la fin du run qu'il lisait n'arrête rien, et va au fichier de suivi. Un seul jugement se fait à la fois : deux signaux venus ensemble n'en demandent qu'un. Sa dépense compte dans le budget et le temps de travail, mais ne fait jamais un signal à elle seule. Un jugement n'est pas un verdict : il ne remplace pas la code review du lot. La garantie de BR-106 vaut aussi pour lui. Un prototype n'a pas de jugement (BR-323).
- **Exemples** :
  - BR-317.E1 (nominal) — Étant donné « L1 », déjà retourné au codeur parce que le test « t-4 » échoue, quand la batterie est de nouveau rouge sur « t-4 », alors l'agent code reviewer juge le travail avant le volet suivant.
  - BR-317.E2 (nominal) — Étant donné le run du lot « L1 » de « m1 » en cours, quand la dépense de « L1 » passe le seuil, alors l'agent code reviewer est lancé, le run continue, et le suivi montre ensuite le jugement.
  - BR-317.E3 (limite) — Étant donné « L1 », déjà jugé pour son coût, quand sa dépense monte encore, alors aucun autre jugement n'est demandé pour ce coût.
  - BR-317.E4 (échec) — Étant donné un journal du codeur qui dit le lot presque fini, et une branche sans aucun changement, quand le travail est jugé, alors l'agent code reviewer lit la branche, et son jugement dit ce qu'il y a trouvé.
  - BR-317.E5 (limite) — Étant donné « L1 » fini sans aucun signal, quand la vérification relit le run, alors aucun jugement n'est demandé, et les portes de « L1 » se jouent.
- **Source** : décideur, 2026-12-22, Q2.75 a (« à chaque part de budget consommée, à la fin de chaque lot et à la fin de la mission »). *Proposition IA* de l'analyste métier, lot O (2026-12-22) : les quatre jugements, le run qui continue, un seul jugement à la fois, et la part passée pendant le run d'un autre rôle. Aucune source ne chiffre la part. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot P (2026-12-22), d’après la seconde relecture critique : le dernier lot sans jugement de fin de lot. La règle s'écarte ici de la lettre de Q2.75 a (« à la fin de chaque lot »), à confirmer à G2. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.84 a, Q2.89) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : ce qu'est le même échec, un seul signal de coût par lot, et le jugement fait entre deux runs. Cela remplace la part de budget et la fin de lot de Q2.75 a.
- **Justification** : un agent peut dépenser une nuit sur une fausse piste en changeant des fichiers à chaque minute : les nombres le disent vivant, seul un lecteur voit qu'il n'avance pas.
- **Priorité** : Must — relâchée, un codeur qui tourne en rond ou sort du cadre viderait son budget sans que personne le voie.
- **Cas d'utilisation** : UC-14, UC-15

### BR-318 — Un codeur jugé en rond ou hors du cadre est arrêté, puis relancé avec la raison

- **Statut** : Validé
- **Règle** : Quand l'agent code reviewer juge que le codeur tourne en rond ou sort du cadre, le système doit arrêter le run, garder son travail, et relancer le lot avec la raison du jugement.
- **Critère de conformité** : le run s'arrête comme à une limite : une fin de tour propre, puis l'arrêt du conteneur, et tout le travail reste, non commité compris (BR-99). C'est une tentative échouée du lot, jamais un volet. Si aucun run n'est en cours, le jugement ne coûte rien : l'échec qui a fait le signal est déjà compté, et la raison part avec le run suivant. La tentative suivante part d'une session neuve (BR-95), et lit au fichier de suivi la raison du jugement et ce qu'il faut reprendre, datés et attribués à l'agent code reviewer. Si c'était la dernière tentative, c'est un problème majeur (BR-95), et la remise porte les jugements. L'agent code reviewer dit ce qui ne va pas ; il n'écrit aucune correction. Aucun humain n'est attendu, et rien n'est notifié (BR-210).
- **Exemples** :
  - BR-318.E1 (nominal) — Étant donné le lot « L2 » de « m1 », tentative 1, quand l'agent code reviewer juge que le codeur tourne en rond, alors le run s'arrête, son travail reste, et « L2 » repart à la tentative 2 avec cette raison.
  - BR-318.E2 (limite) — Étant donné « L2 » à sa dernière tentative, quand le même jugement tombe, alors « m1 » est rendue sur un problème majeur, et la remise porte le jugement.
  - BR-318.E3 (limite) — Étant donné « L1 », sans run en cours, jugé hors du cadre après le même échec vu deux fois, quand le volet suivant part, alors le codeur lit la raison du jugement, et aucune tentative n'est comptée pour ce jugement.
- **Source** : décideur, 2026-12-22, Q2.75 a ; Q2.70 (« se rendre compte que l'agent codeur est dans une boucle sans valeur et qu'il faut le recadrer »). *Proposition IA* de l'analyste métier, lot O (2026-12-22) : une tentative et non un volet, et le jugement de fin de lot au même prix. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot P (2026-12-22), d’après la seconde relecture critique : le dernier lot, que juge le verdict de fin de mission (BR-317). *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.84, Q2.89) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : plus de jugement de fin de lot, et celui qui vient entre deux runs ne coûte rien.
- **Justification** : une session qui s'est perdue ne se retrouve pas seule. Une session neuve, avec la raison, repart du travail utile. La tentative comptée borne la boucle.
- **Priorité** : Must — relâchée, le jugement n'arrêterait rien, et le budget se dépenserait sur un travail sans valeur.
- **Cas d'utilisation** : UC-14

### BR-319 — Une mission jugée impossible est un problème majeur, une fois ce jugement confirmé

- **Statut** : Validé
- **Règle** : Quand le jugement « impossible tel que cadré » est confirmé, le système doit arrêter la mission sur un problème majeur.
- **Critère de conformité** : ce jugement arrête le run, et le travail reste, comme en BR-318, mais aucune tentative n'est consommée. L'agent arbitre rend un avis, « confirmé » ou « écarté », avec sa raison. Si le codeur a déclaré le même obstacle dans son bloc de reprise, le jugement est confirmé sans lui. Confirmé, c'est le premier cas : aucune règle déclarée ne couvre un cadre qui ne peut pas être tenu (BR-180). Écarté, le lot reprend à la même tentative, avec les deux raisons, et aucun humain n'est appelé. Le même obstacle ne se soumet qu'une fois : jugé de nouveau, il n'arrête plus rien tant que le codeur ne le déclare pas, et les limites bornent la suite (BR-316). Un avis absent suit BR-176. La remise dit ce qui, dans le cadre ou dans la spécification, rend la mission impossible, ce que l'agent a lu, et qui l'a confirmé. L'arbitre humain recadre (UC-11), ou reprend la mission en disant pourquoi le cadre tient (BR-257). L'agent code reviewer lit cette raison aux jugements suivants. Aucun agent ne change ni le cadre ni la spécification.
- **Exemples** :
  - BR-319.E1 (nominal) — Étant donné « m1 » dont un critère demande un service que le cadre ne déclare pas, jugée impossible telle que cadrée, quand l'agent arbitre le confirme, alors « m1 » est rendue sur un problème majeur qui nomme ce critère, et aucune tentative n'est consommée.
  - BR-319.E2 (limite) — Étant donné le codeur qui a déclaré ce même obstacle, quand l'agent code reviewer juge « m1 » impossible telle que cadrée, alors « m1 » est rendue tout de suite, sans demander d'avis.
  - BR-319.E3 (échec) — Étant donné le même jugement, quand l'agent arbitre l'écarte, alors le lot reprend à la même tentative, avec les deux raisons, et aucun humain n'est appelé.
- **Source** : décideur, 2026-12-22, Q2.75 a ; Q2.37 a (un cas que les règles ne couvrent pas). *Proposition IA* de l'analyste métier, lot O (2026-12-22) : aucune tentative consommée, et la reprise sans recadrage. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.80, Q2.89) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : ce qui suit un jugement écarté, ou un avis absent.
- **Justification** : rejouer des tentatives sur un cadre faux les dépense toutes, pour rendre la mission quand même. Seul un humain change le cadre.
- **Priorité** : Should — relâchée, la mission revient à l'humain quand même, une fois ses tentatives dépensées : coûteux, mais visible.
- **Cas d'utilisation** : UC-14, UC-20

### BR-320 — Sans jugement lisible, le travail continue, et cela se dit

- **Statut** : Validé
- **Règle** : Si l'agent code reviewer ne rend pas de jugement lisible pendant un lot, alors le système doit laisser le codeur continuer, et le dire.
- **Critère de conformité** : un jugement manque quand le run de l'agent ne rend rien, tombe, se bloque (BR-100), rend un texte qui ne se lit pas, un jugement hors des quatre, ou sans raison. Rien n'est appliqué, rien n'est lu comme « progresse », et ni tentative ni volet n'est consommé. C'est une exception à BR-94, BR-96, BR-97 et BR-100, pour ces seuls jugements : un jugement qui manque n'est pas rejoué, et ne mène à aucun problème majeur. Le run continue, ou le suivant part. Le suivi dit quel signal n'a pas été jugé, quand et pourquoi ; le résumé de la vérification aussi. Les limites bornent toujours la mission (BR-316). La règle ne vaut pas pour la code review du lot : elle est due, et sans elle le lot n'est pas terminé (BR-115).
- **Exemples** :
  - BR-320.E1 (nominal) — Étant donné un jugement rendu et lisible, « progresse », quand le système le lit, alors le suivi dit le travail jugé, sur quel signal, et quand.
  - BR-320.E2 (échec) — Étant donné le run de « L1 » en cours, jugé sur un signal de coût, quand l'agent code reviewer finit sans jugement lisible, alors le run continue, et le suivi dit que ce signal n'a pas été jugé, avec la raison.
  - BR-320.E3 (limite) — Étant donné la même mission, sans aucun jugement lisible, quand son budget est atteint, alors elle est arrêtée comme toute autre.
- **Source** : décideur, 2026-12-22, Q2.75 a. *Proposition IA* de l'analyste métier, lot O (2026-12-22) : ce qu'est un jugement illisible, et l'exception du verdict de fin de mission. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot P (2026-12-22), d’après la seconde relecture critique : le dernier lot, que juge le verdict de fin de mission (BR-317). *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.84, Q2.89) : le jugement ne vient plus que sur un signal, et la code review du lot reste due.
- **Justification** : une panne de l'agent code reviewer n'est pas une faute du codeur. Mais un silence lu comme un accord serait un contrôle creux.
- **Priorité** : Must — relâchée, un travail que personne n'a jugé passerait pour jugé, en silence.
- **Cas d'utilisation** : UC-14, UC-15

### BR-321 — Le codeur qui conteste un agent qui juge, ou un check rouge, va devant l'agent arbitre

- **Statut** : Validé
- **Règle** : Quand le codeur conteste un jugement ou un écart de l'agent code reviewer, un écart de l'agent QA, ou un check rouge de la forge, le système doit soumettre la contestation à l'agent arbitre.
- **Critère de conformité** : contester, c'est nommer dans son bloc de reprise le jugement, l'écart ou le check, avec sa raison ; sans raison, ou sur un point que l'agent arbitre a déjà tranché, c'est une tentative échouée (BR-94). Pour un check, le point est un résultat : un résultat neuf se conteste de nouveau (BR-348). La contestation valide finit le run sans consommer de tentative. Celui qui critique ne tranche jamais : l'agent arbitre est un autre agent. Il reçoit la critique, ou ce que la forge dit du check, la contestation et le travail. Un écart de la code review se tranche par les avis de BR-314. Sur un jugement, un écart de l'agent QA ou un check rouge, deux avis sont possibles : « fondé » ou « écarté », avec sa raison. Un check rouge est fondé quand sa cause est dans le code, hors d'un test de l'agent QA déjà écarté ; écarté, il suit BR-348. nunki les applique sans règle déclarée (BR-174). « Fondé » : le lot reprend à la même tentative, avec les deux raisons. Un jugement « écarté » perd sa demande, et le lot reprend. La tentative qu'il avait coûtée, s'il en a coûté une, est rendue, une seule fois par lot ; ensuite, le lot reprend à la tentative en cours. Un écart « écarté » de l'agent QA ferme le lot de correction qu'il a ouvert (BR-332), sauf s'il y reste un autre constat à corriger. Un avis absent suit BR-176. Un jugement qui a rendu la mission, faute de tentative ou parce qu'elle est dite impossible, ne se conteste plus ainsi : l'arbitre humain l'a en main.
- **Exemples** :
  - BR-321.E1 (nominal) — Étant donné « L2 » relancé à la tentative 2 pour un jugement « hors du cadre », que le codeur conteste avec sa raison, quand l'agent arbitre l'écarte, alors la tentative est rendue, et « L2 » repart à la tentative 1 sans la demande du jugement.
  - BR-321.E2 (limite) — Étant donné la même contestation, quand l'agent arbitre dit le jugement fondé, alors « L2 » reprend à la tentative 2, avec les deux raisons.
  - BR-321.E3 (échec) — Étant donné un jugement déjà dit fondé, quand le codeur le conteste de nouveau, alors c'est une tentative échouée, et l'agent arbitre n'est pas interrogé.
  - BR-321.E4 (limite) — Étant donné « L2 », à qui une tentative a déjà été rendue, et un second jugement contesté à la tentative 2, quand l'agent arbitre l'écarte, alors la demande de ce jugement est retirée, et « L2 » reprend à la tentative 2.
  - BR-321.E5 (limite) — Étant donné le lot de correction « C1 », ouvert pour un seul écart de l'agent QA, que le codeur conteste avec sa raison, quand l'agent arbitre l'écarte, alors « C1 » se ferme sans rien poser sur la stack, et l'agent QA est relancé avec cette raison.
  - BR-321.E6 (limite) — Étant donné le lot de correction « C1 », ouvert pour « lint » rouge, que le codeur conteste avec sa raison, sans rien commiter, quand l'agent arbitre le dit fondé, alors « C1 » reprend à la même tentative, avec les deux raisons.
- **Source** : décideur, 2026-12-22, Q2.75 a (« L'agent arbitre reste distinct et tranche les désaccords ») ; par analogie, BR-184. *Proposition IA* de l'analyste métier, lot O (2026-12-22) : la forme de la contestation, les deux avis, la tentative rendue, et une seule contestation par point. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot P (2026-12-22), d’après la seconde relecture critique : une seule tentative rendue par lot. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.89, Q2.93 e) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : l'écart de l'agent QA se conteste aussi, un point déjà tranché ne se conteste plus, et le lot de correction qui porte un autre constat continue. *Révisée le 2026-12-27* (décideur, Q2.103 b) : le check rouge. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la seconde relecture (T2 et T7) : ce qu'est le point pour un check, et le test déjà écarté.
- **Justification** : qui critique ne peut pas être juge de sa critique. Une seule contestation par point empêche le débat de tourner sans fin.
- **Priorité** : Should — relâchée, un jugement faux coûte des tentatives et finit devant l'humain : coûteux, mais visible.
- **Cas d'utilisation** : UC-14

### BR-322 — Une mission arrêtée par une limite est rendue avec une évaluation du travail

- **Statut** : Validé
- **Règle** : Quand une limite arrête une mission, le système doit joindre à sa remise une évaluation de ce qui est fait, de ce qui manque et de ce qui est conseillé.
- **Critère de conformité** : la règle vaut pour les trois limites, celle des volets et celle des lots de correction comprises. La remise est écrite et notifiée tout de suite ; elle n'attend pas l'évaluation, qui s'y ajoute. Si le dernier jugement porte sur l'état présent du travail, il est joint. Sinon, l'agent code reviewer fait une évaluation finale, une seule fois par arrêt. C'est le seul run permis au-delà d'une limite. Il a son propre plafond, [seuil à fixer] tokens et [seuil à fixer] minutes (OD-55), et s'arrête quand il l'atteint. Sa dépense compte dans la consommation de la mission, est aussi montrée à part, et n'arrête rien de plus. Il n'est pas rejoué, et ne change ni l'arrêt, ni la limite, ni le travail. S'il ne peut pas partir (une retenue, une fenêtre du compte, un harnais ou un moteur muet) ou ne rend rien de lisible, le dernier jugement est joint, avec le commit qu'il lisait et sa date ; s'il n'y en a aucun, la remise le dit. Une reprise faite avant sa fin l'arrête. Le conseil n'est pas une décision : l'arbitre humain relève, recadre ou abandonne. Un prototype n'a pas d'évaluation, et la remise le dit.
- **Exemples** :
  - BR-322.E1 (nominal) — Étant donné « m1 » arrêtée à son budget, et du travail venu après le dernier jugement, quand elle est rendue, alors l'arrêt est notifié, puis une seule évaluation finale dit dans la remise ce qui est fait, ce qui manque et ce qui est conseillé.
  - BR-322.E2 (limite) — Étant donné l'évaluation finale qui atteint son propre plafond sans rien rendre, quand elle s'arrête, alors la remise porte le dernier jugement, avec le commit qu'il lisait, et aucune autre évaluation ne part.
  - BR-322.E3 (échec) — Étant donné « m1 » arrêtée avant tout jugement, et une fenêtre du compte épuisée, quand l'arbitre humain lit la remise, alors il lit qu'aucune évaluation n'existe, et pourquoi.
- **Source** : *Proposition IA* de l'analyste métier, lot O (2026-12-22), d'après Q2.70 et Q2.75 a (décideur, 2026-12-22) : une limite s'atteint à tout moment, et la remise doit aider à choisir entre relever et abandonner. L'évaluation finale, hors de la limite mais bornée, est une proposition. Aucune source ne chiffre son plafond. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot P (2026-12-22), d’après la seconde relecture critique : l'autre run permis au-delà d'une limite. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.85 a, Q2.89, Q2.92) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : l'agent code reviewer fait l'évaluation finale, et la lecture du texte de chaque pull request n'est plus un run permis au-delà d'une limite.
- **Justification** : une limite dit qu'on a trop dépensé, jamais si le travail vaut d'être continué. C'est la première question de l'arbitre humain.
- **Priorité** : Should — relâchée, l'arbitre humain lit lui-même le travail avant de décider : coûteux, mais visible.
- **Cas d'utilisation** : UC-14, UC-16, UC-20

### BR-323 — Seul un prototype se passe de l'agent code reviewer et de l'agent QA

- **Statut** : Validé
- **Règle** : Si le cadre d'une mission qui n'est pas un prototype déclare l'agent code reviewer ou l'agent QA absent, alors le système doit refuser ce cadre.
- **Critère de conformité** : le refus a lieu au cadrage, au démarrage et au recadrage. Il nomme le niveau d'exigence. La règle vaut aussi pour une mission en code seul, sans services, sans spécification, ou de durcissement (BR-276). Un prototype n'a ni code review, ni QA, ni agent security (BR-66), ni jugement sur un signal : le résumé dit ces agents absents par déclaration validée (BR-111). Un recadrage qui fait passer un prototype au niveau standard les rend dus (BR-249).
- **Exemples** :
  - BR-323.E1 (nominal) — Étant donné un cadre au niveau standard, en code seul, quand le décideur cadre « m1 », alors la forme de « m1 » appelle l'agent code reviewer et l'agent QA, sans qu'il ait à les demander.
  - BR-323.E2 (échec) — Étant donné un cadre au niveau standard qui déclare l'agent code reviewer absent, quand le décideur démarre « m1 », alors le démarrage est refusé, et dit que seul un prototype s'en passe.
  - BR-323.E3 (limite) — Étant donné un cadre au niveau prototype, quand le décideur cadre « m1 », alors le cadre est accepté, et dit ces deux agents absents.
- **Source** : décideur, 2026-12-22, Q2.75 a (« il est obligatoire, sauf pour un prototype »). *Proposition IA* de l'analyste métier, lot O (2026-12-22) : où le refus a lieu. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.87, Q2.89) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : l'agent QA suit la même règle que l'agent code reviewer. Décideur, 2026-12-27, Q2.96 c : un prototype n'exécute donc pas ses critères.
- **Justification** : personne ne lit la pull request avant la fusion (Q2.36). Sans ces agents, personne n'aurait jugé le fond.
- **Priorité** : Must — relâchée, une mission serait fusionnée sans que personne ait jugé son travail sur le fond, en silence.
- **Cas d'utilisation** : UC-10, UC-11, UC-14

### BR-324 — Une consommation illisible laisse la mission bornée par son temps et ses essais

- **Statut** : Validé
- **Règle** : Tant que la consommation d'une mission ne se lit pas, le système doit la borner par son temps de travail et par ses essais.
- **Critère de conformité** : la consommation est dite non mesurée, jamais zéro (BR-122). Ce qui se lit est compté, et le total est dit « au moins » ; s'il atteint le budget, la mission s'arrête (BR-99). Le temps de travail se mesure toujours pendant un run : nunki l'observe lui-même depuis le lancement, hors du temps gelé, et la durée que rend le harnais le remplace à la fin du run. Le contrôle de blocage reste (BR-100). Le coût anormal d'un lot se lit alors sur son temps de travail (BR-317), au-delà de [seuil à fixer] (OD-54). Le suivi et la remise disent que le budget n'est pas mesuré, et ce qui borne la mission. Si la consommation se lit de nouveau, le budget compte ce qui se lit.
- **Exemples** :
  - BR-324.E1 (nominal) — Étant donné un harnais qui rend la consommation pendant le run, quand on suit « m1 », alors sa dépense est montrée face à son budget.
  - BR-324.E2 (échec) — Étant donné un harnais qui ne rend aucune consommation, quand le temps de travail de « m1 » est atteint pendant un run, alors l'agent est arrêté, et la remise dit la consommation non mesurée, et la limite qui a arrêté « m1 ».
  - BR-324.E3 (limite) — Étant donné deux runs de « m1 », dont un sans consommation lisible, quand on suit « m1 », alors le total de l'autre est dit « au moins », et le run non mesuré est nommé.
- **Source** : décideur, 2026-12-22, Q2.70 ; BR-122 ; SRC-1 § 7. *Proposition IA* de l'analyste métier, lot O (2026-12-22) : le temps observé par nunki, et les parts de temps au lieu des parts de budget. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.84) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : le coût d'un lot lu sur son temps de travail remplace les parts de temps.
- **Justification** : un budget qu'on ne sait pas lire n'arrête rien. Le lire comme zéro ferait croire la mission bornée quand elle ne l'est plus.
- **Priorité** : Must — relâchée, une mission dépenserait sans fin derrière un budget qui paraît tenu.
- **Cas d'utilisation** : UC-14, UC-15

### BR-325 — Ce qu'une mission a consommé est gardé face à ses limites

- **Statut** : Validé
- **Règle** : Quand une mission finit, le système doit garder ce qu'elle a réellement consommé, face à chacune de ses limites.
- **Critère de conformité** : finir, c'est être fusionnée, abandonnée ou archivée ; chaque arrêt sur une limite est gardé aussi. Le système garde les tokens par sorte et par rôle, la part des agents qui jugent, le temps de travail par lot et par étape, les tentatives et les volets de chaque lot, les lots de correction, et chaque limite avec ses recadrages. Ce qui n'a pas été mesuré est dit non mesuré. Ces chiffres sont dans le compte rendu (BR-270), se comparent d'une mission à l'autre du projet, et servent au cadrage (IR-27). nunki ne change jamais une limite d'après eux : le décideur les règle.
- **Exemples** :
  - BR-325.E1 (nominal) — Étant donné « m1 » fusionnée, qui a pris 6 heures de travail sur 10 et un lot de correction sur trois, quand le décideur la relit, alors il lit ces chiffres face aux limites, lot par lot.
  - BR-325.E2 (limite) — Étant donné « m2 » dont la consommation n'a pas été lue, quand elle est archivée, alors son compte rendu la dit non mesurée, et garde son temps de travail et ses essais.
- **Source** : décideur, 2026-12-22, Q2.70 (« Au fil des essais on fera du tuning pour trouver les bonnes valeurs »). *Proposition IA* de l'analyste métier, lot O (2026-12-22) : ce qui est gardé. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.89, Q2.92) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : les volets par lot, et les lots de correction.
- **Justification** : une limite sans mesure se règle au hasard. Trop basse, elle coupe un bon travail ; trop haute, elle ne borne rien.
- **Priorité** : Should — relâchée, le décideur règle ses limites de mémoire : coûteux, mais visible.
- **Cas d'utilisation** : UC-10, UC-15, UC-24

### BR-328 — Un lot ne commence que quand le précédent est terminé

- **Statut** : Validé
- **Règle** : Le système ne doit lancer le codeur sur un lot que quand le lot précédent est terminé.
- **Critère de conformité** : un lot est « fini » quand le codeur le dit (BR-94). Il est « terminé » quand tous ses contrôles sont verts sur son commit de tête, dans l'ordre de BR-92, ou absents par déclaration validée (BR-111), et qu'aucune proposition d'équivalence n'attend (BR-185). L'envoi du lot et ses checks sur la forge viennent après : il reste terminé, même si le suivant doit attendre un check déclaré pour les lots (BR-339). Un seul lot d'une mission avance à la fois. Le lot terminé est enregistré, avec son commit de tête, avant que le suivant parte : après une interruption, ses contrôles ne se rejouent pas, et le codeur du lot suivant n'est lancé qu'une fois. Un lot terminé ne redevient jamais un lot en cours : ce qui est trouvé plus tard ouvre un lot de correction (BR-332).
- **Exemples** :
  - BR-328.E1 (nominal) — Étant donné un projet qui ne déclare aucun check pour les lots, et le lot « L1 » de « m1 » dont chaque contrôle est vert, quand la vérification l'enregistre, alors « L1 » est terminé, et le codeur est lancé sur « L2 ».
  - BR-328.E2 (échec) — Étant donné « L1 », dit fini par le codeur, dont la code review est rouge, quand la vérification décide, alors « L2 » ne part pas, et « L1 » retourne au codeur en volet.
  - BR-328.E3 (limite) — Étant donné « L1 » enregistré terminé, puis la machine qui s'arrête, quand nunki reprend « m1 », alors aucun contrôle de « L1 » n'est rejoué, et un seul run part sur « L2 ».
- **Source** : décideur, 2026-12-22, Q2.91 (« Un lot ne commence que quand le précédent est revu, vert et terminé » ; écartés : « commencer un lot sur un lot non validé ; des lots en parallèle, pour l'instant »). *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : l'interruption, et le lot terminé qui le reste. *Révisée le 2026-12-27* (décideur, OD-58 b) : les checks de la forge viennent après.
- **Justification** : un lot posé sur un lot faux est à refaire avec lui. 25 missions mesurées sur 39 ont eu au moins un renvoi (Q2.91).
- **Priorité** : Must — relâchée, un défaut du premier lot passerait dans tous les suivants, et chaque correction les toucherait tous.
- **Cas d'utilisation** : UC-14

### BR-329 — Chaque lot a sa branche, posée sur celle du lot précédent

- **Statut** : Validé
- **Règle** : Quand un lot commence, le système doit créer sa branche sur le commit de tête du lot précédent.
- **Critère de conformité** : au démarrage, le système crée la branche de la fonctionnalité depuis la base. La branche du premier lot part d'elle ; celle de chaque lot suivant part du commit de tête du lot d'avant. Celle d'un lot de correction part du haut de la stack, avec la base intégrée et les tests de l'agent QA s'ils y sont. Les commits de fin de fonctionnalité (l'intégration de la base, les tests de l'agent QA) vont au-dessus du dernier lot, jamais dans la branche d'un lot terminé. La branche d'un lot terminé ne change plus : un commit d'agent qui s'y ajoute rend la porte de périmètre rouge (BR-297, BR-298). Une branche créée en partie se crée de nouveau au même commit, jamais deux fois. Là où une règle parle de la branche de la mission, c'est celle du lot en cours, puis le haut de la stack.
- **Exemples** :
  - BR-329.E1 (nominal) — Étant donné « L1 » terminé sur « c2 », quand « L2 » commence, alors sa branche part de « c2 ».
  - BR-329.E2 (limite) — Étant donné « m1 » qui démarre sur la base « b1 », quand « L1 » commence, alors la branche de la fonctionnalité et celle de « L1 » partent du même commit de « b1 ».
  - BR-329.E3 (échec) — Étant donné un commit ajouté à la branche de « L1 », terminé, pendant « L2 », quand la porte de périmètre se joue, alors elle est rouge, et nomme ce commit.
- **Source** : décideur, 2026-12-22, Q2.91 (« la fonctionnalité est une stack, une pull request par lot »), Q2.93 c (la pull request d'un lot, « posée sur la précédente »). *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : d'où part chaque branche, et la place des commits de fin de fonctionnalité.
- **Justification** : chaque lot se relit et part seul, et la base ne reçoit la fonctionnalité qu'entière.
- **Priorité** : Must — relâchée, un lot partirait sans le précédent, ou un commit que personne n'a jugé entrerait dans un lot déjà terminé.
- **Cas d'utilisation** : UC-10, UC-14

### BR-330 — La base est intégrée en haut de la stack avant l'agent QA

- **Statut** : Validé
- **Règle** : Quand tous les lots prévus sont terminés, le système doit intégrer la base en haut de la stack, sans rebase, avant de lancer l'agent QA.
- **Critère de conformité** : nunki apporte la base au slot, et fait l'intégration ; aucun agent n'atteint la forge. Si la base n'a pas bougé, il n'y a rien à intégrer. En cas de conflit, le codeur le résout, dans la limite des tentatives (BR-95), y compris dans un test de l'agent QA. Les portes se rejouent ensuite sur le commit intégré ; l'agent code reviewer ne lit que ce que le codeur a résolu. Un rouge ouvre un lot de correction (BR-332). L'intégration n'en est pas un, et ne compte pas dans leur borne (BR-333). Ce que la base apporte n'est pas un commit d'agent (BR-206). La base intégrée devient celle de la mission, et elle est gardée dans l'état. L'intégration est faite en entier ou pas du tout, et une intégration faite ne se refait pas après une interruption. Une base qui avance ensuite suit la livraison : sans conflit, BR-205 ; avec un conflit, un lot de correction, qui commence par intégrer cette base.
- **Exemples** :
  - BR-330.E1 (nominal) — Étant donné les deux lots de « m1 » terminés, et sa base qui a avancé sans conflit, quand la vérification continue, alors la base est intégrée en haut de la stack, les portes se jouent, puis l'agent QA est lancé.
  - BR-330.E2 (échec) — Étant donné la même base, en conflit avec la stack, quand la vérification l'intègre, alors le codeur résout le conflit, et l'agent QA n'est lancé qu'une fois vertes les portes et la code review de ce qu'il a résolu.
  - BR-330.E3 (limite) — Étant donné la base intégrée et enregistrée, puis la machine qui s'arrête, quand nunki reprend « m1 », alors la base n'est pas intégrée une seconde fois.
- **Source** : décideur, 2026-12-22, Q2.92 (« `dev` est intégrée dans la stack avant le test fonctionnel ») ; Q2.43 a (sans rebase, et le codeur résout le conflit). *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : ce qui se rejoue, le rouge qui ouvre un lot de correction, l'interruption, et l'intégration qui n'est pas un lot de correction.
- **Justification** : un test fonctionnel joué sans la base ne dit rien de ce qui sera fusionné.
- **Priorité** : Must — relâchée, la fonctionnalité serait dite conforme sur un code qui n'est pas celui que la base recevra.
- **Cas d'utilisation** : UC-14

### BR-331 — L'agent QA juge la fonctionnalité finie, face à la spécification figée

- **Statut** : Validé
- **Règle** : Quand tous les lots sont terminés et la base intégrée, le système doit faire juger la fonctionnalité par l'agent QA.
- **Critère de conformité** : l'agent QA n'intervient qu'à ce moment. Il n'a écrit aucun code de la mission, et n'en corrige aucun (BR-104). Il écrit les tests fonctionnels d'après la spécification figée, et des tests de bout en bout, puis les joue avec les services approuvés et l'application lancée. Sans spécification, ou sans critère cité, il juge face aux lots du cadre. Il rend « conforme », ou des écarts, pour le commit de tête (BR-105). Un écart est un test qui échoue et qui nomme le critère ou le lot en cause ; ce que l'agent dit sans test n'en est pas un, et va au résumé. Les tests fonctionnels ne se jouent qu'à son étape : ni la batterie d'un lot, ni les portes rejouées sur ses commits ne les jouent. Un écart n'est donc jamais sa tentative échouée, sauf s'il est écarté (BR-332). Un test dont l'écart a été écarté ne bloque aucun lot, et l'agent QA le corrige à son passage suivant, ou le retire s'il n'est le scénario d'aucun critère cité. Ses commits passent les portes de fin de run ; puis les portes se rejouent sur son commit de tête, avant le contrôle complet de la fonctionnalité. Son manque ou son erreur (un verdict absent, un test inachevé, une porte que ses seuls commits rendent rouge) lui coûte une tentative (BR-95, BR-114), et n'ouvre pas de lot de correction. Lui seul peut atteindre un fournisseur réel déclaré (BR-116). Interrompu, il reprend la même tentative.
- **Exemples** :
  - BR-331.E1 (nominal) — Étant donné tous les lots de « m1 » terminés et la base intégrée, quand les portes sont vertes, alors l'agent QA est lancé, et rend « conforme » sur le commit de tête.
  - BR-331.E2 (échec) — Étant donné un test de bout en bout qui échoue, et qui nomme « AC-4 », quand la vérification lit le verdict, alors un lot de correction s'ouvre, avec ce test pour cause.
  - BR-331.E3 (limite) — Étant donné « L1 » terminé et « L2 » encore en cours, quand la vérification décide, alors l'agent QA n'est pas lancé.
- **Source** : décideur, 2026-12-22, Q2.87 (« un agent QA, qui n'a pas écrit le code et ne le corrige pas, joue les tests fonctionnels d'après la spécification et les tests de bout en bout »), Q2.91, Q2.92 (« L'agent QA n'intervient qu'à la fin de la fonctionnalité »). *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : l'écart prouvé par un test, les portes rejouées sur ses commits, ce que coûte sa propre erreur, et le jugement sans spécification. *Révisée le 2026-12-27* : *Proposition IA* de l'analyste métier, lot R (2026-12-27), d'après la relecture critique (S4) : où se jouent les tests fonctionnels. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la relecture critique (point 2) : l'écart écarté, et ce que devient son test.
- **Justification** : chaque lot est jugé seul. Personne d'autre ne vérifie que, réunis, ils font ce que la spécification demande.
- **Priorité** : Must — relâchée, une fonctionnalité dont chaque part est verte serait fusionnée sans marcher dans son ensemble (BO-8).
- **Cas d'utilisation** : UC-14

### BR-332 — Un rouge qui n'est celui d'aucun lot en cours ouvre un lot de correction

- **Statut** : Validé
- **Règle** : Quand un rouge n'est celui d'aucun lot en cours, le système doit ouvrir un lot de correction en haut de la stack.
- **Critère de conformité** : il s'ouvre une fois les lots prévus terminés ; seul un check déclaré pour les lots l'ouvre avant le lot suivant (BR-345). Ouvrent un lot de correction une porte rouge après l'intégration de la base, un écart de l'agent QA ou un critère qui échoue, un constat du contrôle complet de la fonctionnalité, bloquant ou que l'agent arbitre juge à corriger (BR-188, BR-189), la contre-épreuve, une décision retirée sur un lot terminé (BR-305), le renvoi d'un humain (BR-263), puis, après la vérification, un check exigé rouge et un conflit avec la base. Le lot a pour cause le constat, daté, dans le fichier de suivi du codeur, comme un volet (BR-108). Les causes connues au même moment font un seul lot. Il suit le chemin de tout lot, avec ses tentatives et ses volets. Personne ne le valide : le cadre figé ne change pas. Si la forge a mis la branche de la fonctionnalité à jour, le système rapatrie d'abord dans le slot le commit de cette mise à jour, une fois vérifié (BR-205) : le lot part de lui, quelle que soit sa cause, et l'envoi suivant reste une simple avance, jamais forcée. Une fois tous les lots terminés, l'agent QA, puis le contrôle complet de la fonctionnalité, se jouent en entier, même s'ils avaient déjà conclu. Le codeur peut contester un écart de l'agent QA, ou un check rouge : l'agent arbitre donne son avis (BR-321). Une cause écartée ou levée quitte le lot, qui continue pour les autres. S'il n'en reste aucune, il est fermé sans suite : il ne pose rien sur la stack, et la vérification reprend au contrôle qui l'avait ouvert, ou au lot suivant si c'était un check déclaré pour les lots (BR-348). Que le lot continue ou se ferme, l'agent QA reçoit à son passage suivant la raison de chaque écart écarté, et corrige le test, ou le retire s'il n'est le scénario d'aucun critère cité (BR-104, BR-114). Un écart écarté est une tentative échouée de cet agent, qui reste comptée aux passages suivants, jusqu'à ce qu'un lot de correction soit terminé ; un test écarté qu'il laisse tel quel et qui échoue encore en est une autre, et n'ouvre aucun lot. Ce qu'aucune action d'agent ne ferme est un problème majeur, sans lot de correction (BR-280, BR-298). Une interruption n'en ouvre pas un second pour la même cause.
- **Exemples** :
  - BR-332.E1 (nominal) — Étant donné les deux lots de « m1 » terminés, et l'agent QA qui rapporte un écart sur « AC-4 », quand la vérification le lit, alors le lot de correction « C1 » s'ouvre au-dessus de « L2 », avec cet écart pour cause.
  - BR-332.E2 (limite) — Étant donné « C1 », ouvert pour un constat du contrôle complet de la fonctionnalité, puis terminé, quand la vérification continue, alors l'agent QA est rejoué en entier, puis le contrôle complet de la fonctionnalité.
  - BR-332.E3 (échec) — Étant donné « C1 » dont la batterie est rouge, quand la vérification décide, alors « C1 » retourne au codeur en volet, et aucun autre lot de correction ne s'ouvre.
  - BR-332.E4 (limite) — Étant donné « C1 », ouvert pour deux écarts de l'agent QA, dont l'un est écarté, quand la vérification continue, alors « C1 » reste ouvert pour l'autre.
  - BR-332.E5 (échec) — Étant donné le test « w-4 », dont l'écart a été écarté, et que l'agent QA a laissé tel quel, quand « w-4 » échoue encore, alors c'est une tentative échouée de l'agent QA, et aucun lot de correction ne s'ouvre.
- **Source** : décideur, 2026-12-22, Q2.91 (« un écart revient au codeur dans un nouveau lot de correction »), Q2.93 d (« après un lot de correction, le test fonctionnel et la sécurité complète sont rejoués »), Q2.93 e (l'agent arbitre, sur appel). *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : les autres causes, un lot par contrôle rouge, l'absence de validation, et l'écart contesté puis écarté. *Révisée le 2026-12-27* (décideur, OD-58 b) ; *Proposition IA* de l'analyste métier, lot R (2026-12-27), d'après la relecture critique (S6, S10) : le check d'un lot, le commit de la forge pour chaque lot de correction, et le lot fermé sans suite. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la relecture critique (point 2) : le test dont l'écart a été écarté, corrigé ou retiré par l'agent QA. *Révisée le 2026-12-27* (décideur, Q2.103 b) : le check rouge contesté. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la seconde relecture (T4 et T5) : le scénario d'un critère ne se retire pas, et la tentative reste comptée.
- **Justification** : un lot terminé, déjà parti, n'est jamais réécrit. La correction se lit et se juge comme le reste, posée au-dessus.
- **Priorité** : Must — relâchée, une correction de fin entrerait dans la fonctionnalité sans aucun des contrôles d'un lot.
- **Cas d'utilisation** : UC-14, UC-21, UC-23

### BR-333 — Une mission a trois lots de correction au plus

- **Statut** : Validé
- **Règle** : Quand la borne des lots de correction d'une mission est atteinte, le système doit arrêter la mission sur un problème majeur au lieu d'en ouvrir un autre.
- **Critère de conformité** : la borne est de trois par défaut, réglée dans la configuration du projet et dans le cadre, le cadre primant. Toutes les causes comptent (BR-332), sauf un écart contesté puis écarté, et un check rouge dont la cause a été écartée, une fois par check et par pull request (BR-348). Les lots de correction se comptent dans l'état enregistré, jamais par un compteur qu'un geste remet à zéro. La remise met les causes côte à côte (BR-180). Aller au-delà est une décision de l'arbitre humain, un lot à la fois, par la reprise (UC-20) ; le renvoi d'un humain en est une aussi (UC-21). nunki ne l'accorde jamais seul.
- **Exemples** :
  - BR-333.E1 (nominal) — Étant donné deux lots de correction déjà terminés, quand l'agent QA rapporte un écart, alors un troisième s'ouvre.
  - BR-333.E2 (limite) — Étant donné trois lots de correction déjà terminés, quand le contrôle complet de la fonctionnalité rapporte un constat bloquant, alors aucun autre ne s'ouvre, et c'est un problème majeur qui nomme les quatre causes.
  - BR-333.E3 (limite) — Étant donné une borne de zéro au cadre, quand l'agent QA rapporte un écart, alors c'est un problème majeur, tout de suite.
- **Source** : décideur, 2026-12-22, Q2.92 (« les lots de correction sont bornés à trois pour commencer, à ajuster aux essais, puis c'est un problème majeur »). *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après BR-109 : ce qui compte, et qui peut aller au-delà. *Acceptée le 2026-12-27* (décideur, Q2.102) : toutes les causes comptent, et le renvoi d'un humain peut en ouvrir un de plus. Restent des *propositions IA* que Q2.102 ne montrait pas : l'écart contesté puis écarté ne compte pas, et la reprise d'une mission rendue peut aussi en ouvrir un de plus. *Révisée le 2026-12-27* (décideur, Q2.103 b) : le check rouge dont la cause a été écartée. *Proposition IA*, lot S (2026-12-27) : une fois par check et par pull request, pour que la boucle reste bornée.
- **Justification** : une fonctionnalité que trois corrections ne rendent pas conforme a un défaut que le codeur ne voit pas.
- **Priorité** : Must — relâchée, une mission enchaînerait les corrections jusqu'à vider la fenêtre du compte, sans que personne le voie.
- **Cas d'utilisation** : UC-14, UC-20

### BR-334 — Chaque lot d'une surface exposée a son contrôle de sécurité

- **Statut** : Validé
- **Règle** : Quand la code review d'un lot est verte et que la mission a une surface exposée, le système doit faire contrôler le lot par l'agent security.
- **Critère de conformité** : le contrôle porte sur ce que le lot change. Au niveau standard, il est léger : l'agent lit ces changements et cherche les failles qu'ils ouvrent, sans intrusion ni fuzzing. Au niveau critique, ce contrôle est complet, intrusion et fuzzing compris, toujours sur ce que le lot change. Un prototype n'en a aucun : il n'a pas de surface exposée (BR-66). L'agent rend « rien à signaler », ou des constats, chacun avec une sévérité, pour le commit de tête du lot (BR-105). Un rapport que le niveau d'exigence dit bloquant ouvre un volet (BR-188) ; un autre va à l'agent arbitre (BR-189). Un changement venu après lui suit BR-204. Aucun nombre de tours ne le borne : la borne des volets suffit (BR-109).
- **Exemples** :
  - BR-334.E1 (nominal) — Étant donné « m1 » au niveau standard, à surface exposée, quand la code review de « L1 » est verte, alors l'agent security fait le contrôle léger de ce que « L1 » change.
  - BR-334.E2 (limite) — Étant donné « m1 » au niveau critique, quand la code review de « L1 » est verte, alors le contrôle de « L1 » est complet.
  - BR-334.E3 (échec) — Étant donné ce contrôle qui rapporte un `HIGH`, quand la vérification le lit, alors « L1 » n'est pas terminé, et retourne au codeur en volet.
- **Source** : décideur, 2026-12-22, Q2.88 (la sécurité est une étape de chaque lot ; l'intrusion et le fuzzing long restent à la fin). *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après la fiche du flux : le contrôle léger au niveau standard et complet au niveau critique, et la fin du nombre de tours. Remplace BR-110. *Acceptée le 2026-12-27* (décideur, Q2.102) : au niveau critique, l'intrusion et le fuzzing à chaque lot.
- **Justification** : une faille vue dans le lot qui la crée coûte un volet ; vue à la fin, elle coûte un lot de correction et rejoue tout.
- **Priorité** : Must — relâchée, la pull request d'un lot s'ouvrirait sur du code que personne n'a lu en cherchant une faille.
- **Cas d'utilisation** : UC-14

### BR-335 — Le contrôle complet de la fonctionnalité attend un QA vert

- **Statut** : Validé
- **Règle** : Quand l'agent QA a rendu « conforme » et que les critères passent, le système doit faire faire à l'agent security le contrôle complet de la fonctionnalité.
- **Critère de conformité** : ce contrôle porte sur toute la fonctionnalité, base intégrée, avec l'application lancée, intrusion et fuzzing compris. Il n'est jamais lancé sur un QA rouge. Il est dû dès que la mission a une surface exposée, quel que soit le contrôle de ses lots (BR-334). Il se rejoue en entier après chaque lot de correction, une fois le QA rejoué et vert (BR-332). Un rapport bloquant ouvre un lot de correction ; un autre va à l'agent arbitre (BR-188, BR-189). Un constat déjà tranché dans un lot garde sa décision si son code n'a pas changé (BR-347). Rien n'est alors fusionné, et rien du constat n'est publié (BR-168). Interrompu avant de conclure, il reprend la même tentative ; conclu, il ne se rejoue pas pour une interruption (BR-89).
- **Exemples** :
  - BR-335.E1 (nominal) — Étant donné « m1 » à surface exposée, et l'agent QA « conforme » sur « f1 », quand la vérification continue, alors l'agent security fait le contrôle complet de la fonctionnalité sur « f1 ».
  - BR-335.E2 (échec) — Étant donné l'agent QA qui rapporte un écart, quand la vérification décide, alors l'agent security n'est pas lancé, et un lot de correction s'ouvre.
  - BR-335.E3 (limite) — Étant donné « m1 » sans surface exposée, quand le QA est vert, alors le contrôle complet de la fonctionnalité est dit absent par déclaration validée, et la contre-épreuve se joue.
- **Source** : décideur, 2026-12-22, Q2.83 b (« la sécurité complète attend un QA vert »), Q2.88, Q2.92, Q2.93 d. *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : l'interruption, et le contrôle dû aussi au niveau critique. *Révisée le 2026-12-27* (décideur, Q2.97 a) : le constat déjà tranché.
- **Justification** : un code que le QA renvoie va changer, et le contrôle fait sur lui serait perdu (Q2.83).
- **Priorité** : Must — relâchée, une faille née de lots réunis serait fusionnée sans que personne l'ait cherchée.
- **Cas d'utilisation** : UC-14

### BR-336 — Le codeur n'a que des services approuvés et jetables

- **Statut** : Validé
- **Règle** : Le système ne doit donner au codeur ni fournisseur réel, ni identifiant réel.
- **Critère de conformité** : le codeur écrit les tests unitaires et d'intégration, et le raccordement. Il travaille avec les services dont le rendu est approuvé (BR-75), levés pour sa mission, et détruits avec leurs données, sauf celles d'un service déclaré partagé (BR-117). Un fournisseur réel que la mission déclare n'est ouvert qu'à l'agent QA (BR-116). Une mission sans services n'en donne aucun.
- **Exemples** :
  - BR-336.E1 (nominal) — Étant donné « m1 » et son service approuvé « db », quand le codeur est lancé sur « L1 », alors « db » est levé pour « m1 », et le codeur y joue ses tests d'intégration.
  - BR-336.E2 (échec) — Étant donné « m1 » qui déclare le fournisseur réel « paiement », quand le codeur est lancé, alors ni « paiement » ni son identifiant ne lui sont donnés.
  - BR-336.E3 (limite) — Étant donné « m1 » sans services, quand le codeur est lancé, alors aucun service n'est levé.
- **Source** : décideur, 2026-12-22, Q2.87 (« le codeur […] fait le raccordement et les tests d'intégration avec des services jetables » ; « les vraies API externes et leurs identifiants restent hors de portée du codeur »).
- **Justification** : le codeur raccorde ce qu'il écrit, sans attendre un autre agent. Une vraie API garderait la trace de ses essais.
- **Priorité** : Must — relâchée, un agent qui écrit du code sans relecture agirait sur un système réel.
- **Cas d'utilisation** : UC-14

### BR-337 — Le suivi dit où en est la stack, et ce qui reste sur chaque borne

- **Statut** : Validé
- **Règle** : Quand on suit une mission, le système doit dire l'état de chaque lot de sa stack, et ce qui est dépensé sur chaque borne.
- **Critère de conformité** : chaque lot est dit terminé, en cours ou à venir, dans l'ordre de la stack, un lot de correction compris, avec sa cause ; celui qui n'a rien posé est dit fermé sans suite (BR-332). Quand le lot suivant attend un check de la forge, le suivi nomme ce check (BR-339). Pour le lot en cours, le suivi dit son étape, sa tentative et ses volets, face à leurs bornes. Il dit aussi les lots de correction ouverts, face à la leur (BR-333). Un lot que le codeur dit fini reste en cours tant qu'il n'est pas terminé (BR-328). Après le dernier lot, le suivi dit de même l'étape de la fin de la fonctionnalité.
- **Exemples** :
  - BR-337.E1 (nominal) — Étant donné « L1 » terminé, « L2 » à la tentative 2 avec un volet dépensé, et « L3 » pas commencé, quand la session HQ suit « m1 », alors elle lit « L1 » terminé, « L2 » en cours avec sa tentative et son volet face à leurs bornes, et « L3 » à venir.
  - BR-337.E2 (limite) — Étant donné « L2 » dit fini par le codeur, et sa code review en cours, quand la session HQ suit « m1 », alors « L2 » est dit en cours, à la code review, jamais terminé.
- **Source** : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 et Q2.92 (décideur, 2026-12-22) et la fiche du flux. *Révisée le 2026-12-27* : *Proposition IA* de l'analyste métier, lot R (2026-12-27), d'après la relecture critique (S10) : le lot fermé sans suite, et le check attendu.
- **Justification** : une mission est une pile de lots, et chacune de ses bornes peut l'arrêter. Une étape en un mot ne dit pas à quelle distance elle en est.
- **Priorité** : Should — relâchée, la session HQ relit l'état de la mission pour le savoir : coûteux, mais visible.
- **Cas d'utilisation** : UC-15

### BR-116 — Un fournisseur réel ne sert qu'une mission à la fois

- **Statut** : Validé
- **Règle** : Si un fournisseur réel que la mission déclare est pris par une autre mission du projet, alors le système ne doit pas lancer son agent QA.
- **Critère de conformité** : un fournisseur réel est un service tiers que le décideur déclare tel au cadrage ; rien n'est deviné des domaines. Seul l'agent QA peut l'atteindre (BR-336). Il est pris tant qu'une autre mission, qui le déclare, est à l'étape de son agent QA, avec un run enregistré. Un arrêt de cette mission, rendue, retenue ou abandonnée, le libère dès qu'aucun de ses runs ne s'en sert. Un run gelé n'est pas fini : il le garde jusqu'à sa reprise et sa fin, car il repartira exactement où il était (BR-136). Un run dont le système ne sait pas s'il vit encore le garde aussi (BR-19). Une mission reprise le prend de nouveau quand son agent QA est dû, ou attend son tour. Aucune tentative n'est consommée : la vérification et le suivi disent qu'il est pris, par qui, et si le run qui le tient est gelé, et le moniteur regarde de nouveau chaque minute. Deux vérifications ne trouvent jamais ensemble un fournisseur libre. Une mission finie, recadrée ou tombée ne laisse aucun fournisseur pris.
- **Exemples** :
  - BR-116.E1 (nominal) — Étant donné le fournisseur réel « paiement » libre, quand l'agent QA de « m1 » est dû, alors il est lancé, et « paiement » est pris par « m1 ».
  - BR-116.E2 (échec) — Étant donné « paiement » pris par « m2 », quand l'agent QA de « m1 » est dû, alors il n'est pas lancé, la vérification dit que « m2 » le tient, et aucune tentative n'est consommée.
  - BR-116.E3 (limite) — Étant donné « paiement » libre, et deux missions dont l'agent QA est dû au même moment, quand leurs moniteurs vérifient ensemble, alors une seule lance son agent QA.
  - BR-116.E4 (limite) — Étant donné « m2 » qui tenait « paiement », puis abandonnée, quand l'agent QA de « m1 » est dû, alors il est lancé.
  - BR-116.E5 (limite) — Étant donné « m2 » retenue pendant le run de son agent QA, quand ce run finit, alors « paiement » est libre, et l'agent QA de « m1 » est lancé, même si « m2 » reste retenue.
  - BR-116.E6 (limite) — Étant donné « m2 » dont l'agent QA est gelé, quand celui de « m1 » est dû, alors il n'est pas lancé, et le suivi de « m1 » dit que le run gelé de « m2 » tient « paiement ».
- **Source** : SRC-1 § 7 (« Une mission d'intégration qui déclare un fournisseur réel verrouille ce fournisseur pour les autres missions du projet le temps de ses runs » ; « rien n'est deviné des domaines » ; « Le verrou se déduit de l'état » ; « aucune mission finie, recadrée ou tombée ne laisse de verrou derrière elle » ; « Un verrou court […] pour que deux moniteurs ne trouvent pas ensemble un fournisseur libre » ; « Un intégrateur dont un fournisseur est pris n'est pas lancé : `nunki verify` le dit (`busy`), sans tentative consommée, et le moniteur de la mission regarde à nouveau chaque minute »), § 4.1 (ligne « le bloc structuré de `MISSION.md` » : `shared: true` pour un fournisseur réel). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : ce que devient le fournisseur quand la mission qui le tient s'arrête. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.87) : l'agent QA à la place de l'intégrateur ; que lui seul l'atteigne : *Proposition IA* de l'analyste métier, lot Q (2026-12-23).
- **Justification** : deux missions sur le même palier de test se marchent dessus, et leurs tests échouent pour une cause qui n'est pas la leur (SRC-1 § 7).
- **Priorité** : Must — relâchée, deux missions fausseraient leurs tests système l'une l'autre, et un faux défaut irait au codeur.
- **Cas d'utilisation** : UC-14

### BR-117 — Un service qui fixe le nom de ses données n'est pas levé, sauf déclaré partagé

- **Statut** : Validé
- **Règle** : Si un service que la mission lèverait fixe lui-même le nom de ses données sans être déclaré partagé, alors le système doit refuser de lever les services de la mission.
- **Critère de conformité** : le refus a lieu au démarrage de la mission, avant tout run : rien ne démarre. Il se rejoue à chaque lancement d'un agent à qui les services sont donnés, le codeur, l'agent QA, ou l'agent security pour un contrôle complet, car la configuration du projet a pu changer depuis : rien n'est levé, et c'est un problème majeur (BR-180), sans consommer de tentative. Le refus nomme le service, ses données, et les deux remèdes : le déclarer partagé dans la configuration du projet, ce que seul le décideur fait, ou changer le fichier de services. En cours de mission, la remise dit donc le décideur attendu (BR-121). Un service déclaré partagé est levé, et ses données sont communes aux slots. Le contrôle met un tel service en rouge (BR-54).
- **Exemples** :
  - BR-117.E1 (nominal) — Étant donné le service « db » dont les données prennent le nom du slot, quand le codeur de « m1 » est lancé, alors « db » est levé.
  - BR-117.E4 (échec) — Étant donné le service « db » qui fixe lui-même le nom de ses données, non déclaré partagé, quand le décideur démarre « m1 », alors rien ne démarre, et le système nomme « db », ses données et les deux remèdes.
  - BR-117.E2 (échec) — Étant donné le service « db », déclaré partagé au démarrage de « m1 », puis dont le décideur retire la déclaration, quand le lot « L2 » est dû, alors rien n'est levé, et c'est un problème majeur, sans consommer de tentative, qui nomme « db » et les deux remèdes.
  - BR-117.E3 (limite) — Étant donné le même service « db », déclaré partagé dans la configuration du projet, quand l'agent QA de « m1 » est dû, alors « db » est levé.
- **Source** : décideur, 2026-12-17, Q2.14 a (« Le contrôle met ce service en rouge, et le lancement le refuse, sauf si tu l'as déclaré partagé dans la configuration du projet ») et Q2.7 a. Que le refus rende la mission à l'humain sans consommer de tentative : *Proposition IA*, par analogie avec BR-75. Que « le lancement » de Q2.14 soit le démarrage de la mission, avant tout run, et que le refus se rejoue quand les services se lèvent : lecture de l'orchestrateur, le 2026-12-19, d'après les mots du décideur. *Révisée le 2026-12-22* (décideur, Q2.37 a) : comme pour BR-75, la remise à l'humain est un problème majeur. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : qui déclare un service partagé. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.87) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : qui reçoit les services.
- **Justification** : ces données échappent au slot, sont partagées avec les autres missions, et survivent à sa destruction, contre « une mission n'hérite de rien » (Q2.14).
- **Priorité** : Must — relâchée, une mission hériterait en silence des données d'une autre.
- **Cas d'utilisation** : UC-14

### BR-118 — Chaque mission a un moniteur qui la fait avancer sans la session HQ

- **Statut** : Validé
- **Règle** : Tant qu'une mission a un run à surveiller, une étape due que rien ne retient, une attente qui finira seule ou une notification due, le système doit tenir un moniteur qui la fait avancer.
- **Critère de conformité** : le moniteur est un processus à part, un par mission, détaché du terminal. Le démarrage, la vérification, la reprise et la relance d'une mission rendue le lancent, ou le relancent s'il est mort. Un recadrage, un renvoi ou le retrait d'une décision qui rendent une étape due le relancent aussi, même s'il s'était arrêté en disant pourquoi, sauf si la mission reste rendue ou retenue : la reprise le relancera. nunki relance aussi, seul, un moniteur qui a disparu (BR-225). Chaque minute pendant un run ou une campagne, il mesure les fenêtres du compte (BR-98), et la dépense de la mission face à ses limites (BR-99). Pendant un run du codeur, il mesure ce que coûte le lot, et fait juger le travail sur un signal (BR-317). Sans run, il rappelle la vérification, puis dort jusqu'à la prochaine échéance ; une écriture de l'état le réveille plus tôt, et un changement du compte désigné aussi, même fait dans la configuration du projet (BR-232). Il prend le slot à son nom : une vérification qu'un humain demande alors dit que le moniteur tient le slot, et le moniteur attend son tour quand un humain conduit. Il vit aussi pendant une livraison par nunki : il attend les checks et les réponses de la forge, puis reprend la livraison (BR-196, BR-199). Quand la mission attend un humain, il s'arrête une fois la notification acceptée, sans objet ou abandonnée (BR-221), et l'évaluation finale jointe à la remise s'il y en a une (BR-322), et dit pourquoi. Il s'arrête de même quand la mission n'a plus rien que le système sache lancer. Le suivi dit s'il veille (UC-15). Le décideur peut le couper, pour conduire à la main : la coupure est gardée jusqu'à ce qu'il la lève. D'ici là, ni nunki, ni aucun de ces gestes ne relance ce moniteur (BR-225). Un moniteur qui disparaît à chaque relance n'est plus relancé avant la reprise de la mission (BR-225).
- **Exemples** :
  - BR-118.E1 (nominal) — Étant donné le run du lot « L1 » de « m1 » qui finit la nuit, la session HQ fermée, quand le moniteur le voit fini, alors il rappelle la vérification, et les contrôles de « L1 » se jouent.
  - BR-118.E2 (limite) — Étant donné le moniteur de « m1 » qui tient son slot, quand la session HQ demande de vérifier « m1 », alors la vérification est refusée, et dit que le moniteur tient le slot.
  - BR-118.E3 (limite) — Étant donné une vérification demandée par la session HQ, qui tient le slot de « m1 », quand le moniteur veut vérifier « m1 », alors il attend son tour, sans erreur.
  - BR-118.E4 (limite) — Étant donné « m1 » rendue à l'arbitre humain, quand le canal a accepté la notification de cet arrêt, alors le moniteur s'arrête, et dit pourquoi.
  - BR-118.E5 (limite) — Étant donné nunki qui attend les checks de « m1 », la session HQ fermée, quand la forge les dit verts, alors le moniteur reprend la livraison de « m1 ».
  - BR-118.E6 (limite) — Étant donné « m1 » dont la livraison a fini à la pull request, et son moniteur arrêté, quand un humain nommé la renvoie au codeur, alors le moniteur est relancé, et le run du codeur part.
  - BR-118.E7 (échec) — Étant donné « m1 » dont le décideur a coupé le moniteur, quand un humain nommé la renvoie au codeur, alors le moniteur reste coupé, et la réponse le dit.
- **Source** : SRC-1 § 4.3 (« Chaque mission a son moniteur » : « lancé par `nunki mission start`, `nunki verify`, `nunki mission resume` et `nunki mission retry` » ; « Chaque minute pendant un run, il mesure les deux fenêtres et arrête le run au seuil ; sans run, il appelle `verify` » ; « Il prend le verrou du slot au nom de `nunki mission monitor`, si bien qu'un `nunki verify` tapé pendant ce temps dit qui le tient ; un verrou pris est un humain qui conduit, et le moniteur attend son tour » ; « Il s'arrête dès que la mission attend un humain » ; « `HQ_NO_MONITOR` dans l'environnement le coupe »). *Révisée le 2026-12-22* (décideur, Q2.36 a) : le moniteur vit pendant la livraison par nunki ; Q2.42 a : il ne s'arrête qu'une fois l'arrêt notifié (BR-221). *Révisée aussi* par Q2.52 a (décideur, 2026-12-22) : nunki relance un moniteur disparu (BR-225). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-232 : le changement de compte réveille le moniteur. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : l'étape qu'un recadrage, un renvoi ou un retrait rend due. *Révisée le 2026-12-22* (décideur, Q2.70, Q2.75) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : les limites et l'évaluation pendant un run. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.84, Q2.91) : le jugement sur un signal, et les contrôles d'un lot avant le suivant.
- **Justification** : un verbe rend la main, et nunki n'a pas de service système. Sans moniteur, une mission dont le run finit la nuit attendrait le matin (SRC-1 § 4.3).
- **Priorité** : Must — relâchée, une mission attendrait en silence qu'une session HQ revienne (BO-1).
- **Cas d'utilisation** : UC-14

### BR-119 — Une mission retenue ne lance aucun run ni aucune campagne

- **Statut** : Validé
- **Règle** : Tant qu'une mission est retenue, le système ne doit lancer pour elle aucun run ni aucune campagne de mutation.
- **Critère de conformité** : la retenue est écrite dans l'état ; elle vaut aussi entre deux runs, quand aucun processus ne tourne. Ce n'est pas une étape : la mission n'est ni abandonnée ni finie, et son flux reste exactement où il était. Sans interruption demandée, le run en cours va à sa fin, et ni run ni campagne ne le suit. La retenue porte sa raison et son auteur, toujours une personne, même quand la session HQ l'a posée sur son ordre, par un frein compris (BR-135, BR-288). nunki n'en pose pas lui-même : une limite atteinte ou une panne qui dure est un problème majeur, qui nomme sa règle et personne (BR-97, BR-99). Elle est montrée partout où la mission est montrée, et à la reprise. Seule une campagne que l'humain lance lui-même, en la nommant, passe. Seule la reprise lève la retenue (BR-136).
- **Exemples** :
  - BR-119.E1 (nominal) — Étant donné « m1 » retenue entre deux lots, quand le moniteur rappelle la vérification, alors aucun run n'est lancé, et la vérification dit la retenue, sa raison et son auteur.
  - BR-119.E2 (limite) — Étant donné « m1 » retenue, les autres portes de « L1 » vertes et sa campagne due, quand la vérification continue, alors aucune campagne n'est lancée.
  - BR-119.E3 (limite) — Étant donné « m1 » retenue pendant que le run du lot « L1 » tourne, sans interruption demandée, quand ce run finit, alors il est relu, et aucun autre run ne part.
- **Source** : SRC-1 § 4.3 (« Toujours, la mission est retenue : `nunki` ne lance plus aucun run pour elle, ni aucune campagne de mutation » ; « `nunki mission mutants`, qu'un humain tape par son nom, en lance toujours une » ; « C'est une écriture dans l'état, pas un signal » ; « La retenue n'est pas une étape du flux » ; « Une retenue porte sa raison »), § 7 (la retenue posée par nunki à un plafond). *Révisée le 2026-12-22* (décideur, Q2.37 a, Q2.48 a) : nunki ne pose plus de retenue. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : l'auteur d'une retenue posée par la session HQ. *Révisée le 2026-12-22* (décideur, Q2.77) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : une retenue n'a plus jamais la session HQ pour auteur. *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.88 : ce qu'une retenue empêche entre deux étapes d'un lot.
- **Justification** : une mission retenue qui relançait une campagne au tic suivant a été mesurée (SRC-1 § 4.3, #166). Une retenue qui laisse travailler ne retient rien.
- **Priorité** : Must — relâchée, une mission retenue continuerait de travailler, sans que l'humain le sache (BO-4).
- **Cas d'utilisation** : UC-14, UC-17

### BR-120 — Suivre une mission ne change rien à la mission

- **Statut** : Validé
- **Règle** : Le système ne doit rien changer à une mission quand on la suit.
- **Critère de conformité** : lire l'étape, l'état, le journal d'un run ou la campagne en vol, et attendre un arrêt, ne prend jamais le slot, ne lance ni n'arrête aucun run ni aucune campagne, et n'est jamais refusé pour un verrou (BR-17). Une seule exception, écrite : regarder un run en cours au-delà du seuil d'une fenêtre lui donne sa fin de tour propre, comme le moniteur le ferait (BR-98).
- **Exemples** :
  - BR-120.E1 (nominal) — Étant donné « m1 » au lot « L2 », quand la session HQ demande où en est « m1 », alors l'état de « m1 » ne change pas.
  - BR-120.E2 (limite) — Étant donné une vérification de « m1 » qui tient son slot, quand la session HQ demande où en est « m1 », alors la réponse vient sans attendre.
  - BR-120.E3 (limite) — Étant donné une campagne de « m1 » en vol, quand la session HQ demande où elle en est, alors aucune campagne n'est lancée.
- **Source** : SRC-1 § 4.2 (« Les verbes lecteurs — `status`, `logs`, `watch`, `check` — passent toujours »), § 4.3 (un run au-delà du seuil reçoit la fin de tour propre « de `nunki mission watch` »), § 4.4 (`nunki mission mutants <id> --status` « ne fait que lire »), § 4.5 (`wait` « lit et ne conduit jamais : aucun verrou, aucun lancement »).
- **Justification** : regarder ne doit jamais coûter un run, ni attendre la fin d'un travail de plusieurs heures.
- **Priorité** : Must — relâchée, regarder une mission la ferait avancer ou la bloquerait, sans que la session HQ le sache.
- **Cas d'utilisation** : UC-15

### BR-121 — Le suivi dit le geste attendu, et de qui

- **Statut** : Validé
- **Règle** : Quand une mission attend un geste, le système doit dire, à chaque suivi, quel geste, et de qui.
- **Critère de conformité** : la ligne d'une mission dit son étape en un mot, son détail, qui est attendu, et pour quoi. Qui est attendu est l'arbitre humain, par son nom, jamais « l'humain » comme un nom (BR-64). Quand seul le décideur a le geste, c'est lui qui est attendu, par son nom : approuver des services (BR-77), en déclarer un partagé (BR-117), ordonner un push (BR-157), accepter le risque d'un avis de vulnérabilité (BR-296), mettre de côté un état illisible (BR-295). Son nom est celui que le projet déclare (BR-289) ; absent ou illisible, le suivi le dit, sans en inventer un. Sur un problème majeur, le geste est nommé par ce qu'il faut faire : trancher des survivants, lever ou renvoyer des constats, reprendre une mission rendue, relever un plafond. Une retenue dit sa raison et son auteur. Une attente dit son échéance, et que personne n'est attendu. Une mission dont un point est chez l'agent arbitre dit qu'aucun humain n'est attendu (BR-179).
- **Exemples** :
  - BR-121.E1 (nominal) — Étant donné « m1 », d'arbitre humain « Arnaud », rendue sur un problème majeur, les tentatives du lot « L2 » épuisées, quand la session HQ la suit, alors la ligne dit qu'« Arnaud » est attendu pour reprendre « m1 », et pourquoi.
  - BR-121.E2 (limite) — Étant donné « m1 » en attente de la remise à zéro de la fenêtre du compte, quand la session HQ la suit, alors la ligne dit l'attente et son échéance, et que personne n'est attendu.
  - BR-121.E3 (limite) — Étant donné « m1 », d'arbitre humain « Lea », rendue parce que le rendu de ses services n'est pas approuvé, quand la session HQ la suit, alors la ligne dit que le décideur, « Arnaud », est attendu pour l'approuver.
- **Source** : SRC-1 § 4.2 (« Ce que les listes disent »), § 4.3 (« `FOLLOWUP_HQ.md` est adressé à cette personne par son nom » ; « Rien n'est inventé »), § 4.5 (« `<id> · <étape> · <détail> · awaits <qui>: <quoi>` »). *Révisée le 2026-12-22* (décideur, Q2.34, Q2.37 a) : un humain n'est attendu que sur un problème majeur, dont un plafond du cadre atteint (BR-99 ; Q2.48 a). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : le geste que seul le décideur a. *Révisée le 2026-12-22* (décideur, Q2.60 a, Q2.61 a, Q2.62 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : le nom du décideur attendu, et ses gestes. *Révisée le 2026-12-22* (décideur, Q2.77) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : le frein n'est plus un geste de la session HQ seule.
- **Justification** : « en attente de l'humain » cesse de suffire dès qu'ils sont deux (SRC-1 § 4.3).
- **Priorité** : Must — relâchée, une mission attendrait un geste que personne ne sait devoir faire : une attente silencieuse (BO-1).
- **Cas d'utilisation** : UC-15

### BR-122 — Ce qui n'est pas mesuré est dit non mesuré, jamais zéro

- **Statut** : Validé
- **Règle** : Si le harnais ne rend pas une mesure, alors le système doit la dire non mesurée, jamais zéro.
- **Critère de conformité** : la consommation se dit par compte, sorte par sorte (entrée, sortie, cache écrit, cache lu), face aux limites du cadre (BR-67). Un run dont le harnais ne rend pas la durée prend celle que nunki a observée, et le suivi le dit. Un run que ni l'un ni l'autre n'a chronométré, ou une campagne qu'aucune relecture n'a chronométrée, est compté à part, jamais pour zéro. Ce qui borne alors la mission suit BR-324. Une fenêtre que le harnais ne mesure pas est dite non mesurée.
- **Exemples** :
  - BR-122.E1 (nominal) — Étant donné trois runs de « m1 » relus, chacun avec sa consommation, quand la session HQ suit « m1 », alors elle voit leur somme, sorte par sorte.
  - BR-122.E2 (échec) — Étant donné un compte dont le harnais ne rend aucune mesure de fenêtre, quand la session HQ suit « m1 », alors la fenêtre est dite non mesurée, jamais à 0 %.
  - BR-122.E3 (limite) — Étant donné un run relu sans durée, et que nunki n'a pas observé non plus, quand la session HQ suit « m1 », alors ce run est compté à part, comme non chronométré.
- **Source** : SRC-1 § 4.3 (« `nunki mission status` l'affiche, ou dit « non mesuré » — jamais zéro — quand le harnais ne la rend pas »), § 7 (« en quatre sortes (entrée, sortie, cache écrit, cache lu) » ; « n'est jamais compté zéro : `nunki mission status` le compte à part »). *Révisée le 2026-12-22* (décideur, Q2.70) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : la durée que nunki observe lui-même.
- **Justification** : un zéro dit « rien dépensé » ; « non mesuré » dit « je ne sais pas ». Les confondre ment (SRC-3 § 4).
- **Priorité** : Must — relâchée, une mission paraîtrait n'avoir rien dépensé, et un plafond serait jugé sur un faux zéro.
- **Cas d'utilisation** : UC-15

### BR-123 — Un état qui ne se lit pas n'est jamais lu comme « rien en cours »

- **Statut** : Validé
- **Règle** : Si le système ne peut pas lire l'état d'une mission, alors il doit le dire, et ne jamais répondre que rien ne tourne.
- **Critère de conformité** : un état illisible est dit tel, avec le fichier et la raison. Un run dont le moteur de conteneurs ne dit rien est dit inconnu, jamais mort ni fini (BR-19). Un run gelé est dit gelé (BR-134). La mission est alors rendue sur un problème majeur (BR-294). « Rien en cours » n'est répondu que sur un état lu, sans run.
- **Exemples** :
  - BR-123.E1 (nominal) — Étant donné « m1 » sans run, son état lu, quand la session HQ la suit, alors la réponse est qu'aucun run ne tourne.
  - BR-123.E2 (échec) — Étant donné l'état de « m1 » qui ne se lit pas, quand la session HQ la suit, alors la réponse nomme le fichier et la raison, et ne dit pas qu'aucun run ne tourne.
  - BR-123.E3 (échec) — Étant donné un run de « m1 », et un moteur de conteneurs qui ne répond pas, quand la session HQ la suit, alors le run est dit inconnu.
- **Source** : SRC-3 § 4 (« A check that cannot say "I do not know" will lie ») ; SRC-1 § 4.3 (« Un conteneur gelé n'est pas un conteneur qui tourne » ; « un contrôle qui ne peut pas dire « je ne sais pas » ment ») ; BR-19. *Révisée le 2026-12-22* (décideur, Q2.60 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la suite d'un état illisible.
- **Justification** : « rien en cours » est une réponse sur laquelle la session HQ agit : elle relancerait ou abandonnerait une mission qui tourne.
- **Priorité** : Must — relâchée, une mission en cours paraîtrait arrêtée, et la session HQ agirait sur un faux état.
- **Cas d'utilisation** : UC-15

### BR-124 — Chaque sorte d'arrêt a sa propre sortie

- **Statut** : Validé
- **Règle** : Quand l'attente d'une mission rend, le système doit rendre la sortie propre à la sorte d'arrêt.
- **Critère de conformité** : deux sortes d'arrêt différentes n'ont jamais la même sortie. Attendent le geste d'un humain : un problème majeur sur des constats de sécurité ; tout autre problème majeur, sauf les deux qui suivent ; un moniteur arrêté sur une erreur ou une porte qui n'a pas pu se jouer, qui ont la même sortie, et sont des problèmes majeurs (BR-180), dont un état de mission illisible (BR-294) ; une mission qu'un humain a retenue ou gelée ; une mission vérifiée qui attend l'ordre de pousser ; une livraison finie avant la fusion, qui attend que la pull request soit fusionnée, ou ouverte à la main ; une pull request fermée sans fusion. N'attendent aucune décision : une mission fusionnée ; une mission abandonnée ; une mission archivée ; une fenêtre du compte épuisée, après laquelle nunki repart seul (BR-98) ; le délai de l'attente passé. Est à part : rien ne fait avancer la mission, faute de moniteur, alors que l'étape n'est pas un arrêt et qu'aucune campagne de la mission ne tourne. Quand une sorte qui attend un humain et une autre valent ensemble, la sortie est celle qui attend un humain. Une mission vérifiée que nunki est en train de livrer n'est pas à un arrêt : l'attente continue. Un point soumis à l'agent arbitre n'est pas un arrêt. L'attente lit, et ne conduit jamais (BR-120).
- **Exemples** :
  - BR-124.E1 (nominal) — Étant donné un projet sans livraison déclarée, et « m1 » vérifiée, quand la session HQ attend son arrêt, alors l'attente rend tout de suite la sortie de « vérifiée, attend l'ordre de pousser ».
  - BR-124.E2 (échec) — Étant donné « m1 » dont le moniteur s'est arrêté sur une porte qui n'a pas pu se jouer, quand la session HQ attend, alors la sortie est celle du moniteur arrêté sur une erreur, avec la raison, et non celle d'un autre problème majeur.
  - BR-124.E3 (limite) — Étant donné « m1 » au codage, sans moniteur et sans campagne en vol, quand la session HQ attend, alors la sortie dit que rien ne fait avancer « m1 ».
  - BR-124.E4 (limite) — Étant donné un délai d'attente d'une heure, et « m1 » qui travaille encore, quand l'heure passe, alors l'attente rend la sortie du délai passé, et rien ne change.
  - BR-124.E5 (limite) — Étant donné « m1 » dont la fenêtre du compte est épuisée, et « m2 » que le décideur a retenue, quand la session HQ attend l'une puis l'autre, alors les deux sorties diffèrent : la première dit que nunki repartira seul, la seconde qu'un humain est attendu.
  - BR-124.E6 (limite) — Étant donné « m1 » fusionnée, et « m2 » dont la pull request a été fermée sans fusion, quand la session HQ attend l'une puis l'autre, alors chacune a sa propre sortie, et aucune n'est celle de « vérifiée ».
  - BR-124.E7 (limite) — Étant donné « m1 » vérifiée, que nunki est en train de livrer, quand la session HQ attend son arrêt, alors l'attente continue jusqu'à la fin de la livraison.
- **Source** : SRC-1 § 4.5 (« Savoir quand la mission s'arrête » : `nunki mission wait` « sort avec un code par sorte d'arrêt : 0 vérifiée (ou déjà poussée, ou archivée), 10 `FINDINGS`, 11 rendue à l'humain (une décision attendue comprise), 12 suspendue ou fenêtre du compte épuisée, 13 moniteur arrêté sur une erreur ou porte injouable, 14 aucun moniteur alors que l'étape n'est pas un arrêt et qu'aucune campagne de la mission ne tourne, 15 délai `--timeout` atteint »). *Révisée le 2026-12-22* (décideur, Q2.34, Q2.37 a) : la décision attendue n'est plus un arrêt, et les remises à l'humain sont des problèmes majeurs. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-8 et IR-13 : la retenue et la fenêtre épuisée n'ont plus la même sortie, que SRC-1 leur donnait ; l'ordre de pousser attendu, la fusion attendue, la mission fusionnée, la pull request fermée sans fusion et la mission archivée ont chacune la leur, comme BR-209 les distingue ; la mission gelée, et la livraison en cours, qui n'est pas un arrêt. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après UC-24 : la mission abandonnée. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : le moniteur arrêté sur une erreur est un problème majeur. *Révisée le 2026-12-22* (décideur, Q2.60 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : l'état illisible est un problème majeur.
- **Justification** : une session HQ qui attend doit savoir, sans relire, si elle a un geste à faire, et lequel. Une fenêtre épuisée lue comme une retenue ferait appeler le décideur pour rien ; une pull request fermée lue comme une fusion ferait croire la mission livrée.
- **Priorité** : Must — relâchée, une remise à l'humain se lirait comme une mission vérifiée, et la mission attendrait en silence.
- **Cas d'utilisation** : UC-15, UC-24

### BR-125 — Le mot du moniteur ne vaut que pour l'état sur lequel il l'a dit

- **Statut** : Validé
- **Règle** : Le système ne doit tenir le dernier mot du moniteur pour actuel que si l'état de la mission n'a pas changé depuis.
- **Critère de conformité** : l'état porte une révision, avancée à chaque écriture. Le moniteur écrit pourquoi il s'arrête, avec la révision de l'état sur lequel il s'arrête. L'attente ne prend ce mot pour actuel que sur cette révision ; sinon, elle lit l'état.
- **Exemples** :
  - BR-125.E1 (nominal) — Étant donné le moniteur de « m1 » arrêté sur une erreur à la révision 12, et l'état de « m1 » à la révision 12, quand la session HQ attend, alors l'attente rend l'arrêt du moniteur.
  - BR-125.E2 (limite) — Étant donné le moniteur arrêté sur une erreur à la révision 12, puis une vérification qui écrit la révision 13, quand la session HQ attend, alors l'attente ne rend pas l'erreur ancienne, et lit l'état présent.
- **Source** : SRC-1 § 4.5 (« L'état porte une révision, avancée à chaque écriture ; le moniteur consigne pourquoi il s'arrête avec la révision de l'état sur lequel il s'arrête, et `wait`, qui lit le moniteur avant l'état, ne tient ce mot pour actuel que sur cette révision »).
- **Justification** : un mot ancien pris pour l'état présent ferait faire à la session HQ un geste qui ne sert plus.
- **Priorité** : Must — relâchée, l'attente rendrait une erreur déjà réglée, et la session HQ agirait sur un état qui n'est plus, sans que rien ne le dise.
- **Cas d'utilisation** : UC-15

### BR-126 — Le texte écrit par un agent est montré comme du texte

- **Statut** : Validé
- **Règle** : Le système doit montrer échappé tout texte écrit par un agent, ou par l'auteur d'un commit.
- **Critère de conformité** : les caractères de contrôle, bidirectionnels et invisibles sont rendus visibles, jamais bruts. Un texte d'agent ne peut pas se faire passer pour une ligne du système. Cela vaut pour le suivi, l'attente, la vérification et le journal du moniteur.
- **Exemples** :
  - BR-126.E1 (nominal) — Étant donné un constat de l'agent security en texte simple, quand la session HQ suit « m1 », alors le constat est montré tel quel.
  - BR-126.E2 (échec) — Étant donné un constat qui porte un caractère de contrôle, quand la session HQ suit « m1 », alors ce caractère est rendu visible, et la ligne du système reste entière.
- **Source** : SRC-1 § 4.5 (« Tout texte écrit par un agent ou un auteur de commit est affiché échappé : caractères de contrôle, bidirectionnels et invisibles rendus visibles, jamais bruts »). *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.87) : l'intégrateur disparaît.
- **Justification** : la session HQ agit sur ce qu'elle lit. Un texte d'agent lu comme une ligne du système lui ferait faire un geste que le système n'a pas demandé.
- **Priorité** : Must — relâchée, un texte d'agent se lirait comme une ligne du système, sans que rien ne le montre.
- **Cas d'utilisation** : UC-15

### BR-127 — Le journal d'un run garde ce que le système ne sait pas lire

- **Statut** : Validé
- **Règle** : Quand le système rend le journal d'un run, il doit garder et marquer chaque ligne qu'il ne sait pas lire.
- **Critère de conformité** : la forme du flux appartient au harnais, et c'est son adaptateur qui le rend. Une ligne que le système sait lire et choisit de ne pas montrer est comptée, et le compte est dit une fois. « Je n'ai pas su lire » et « j'ai lu, et ça ne vaut pas une ligne » sont deux faits différents.
- **Exemples** :
  - BR-127.E1 (nominal) — Étant donné le journal d'un run de « m1 » que le système lit en entier, quand la session HQ le demande, alors il est rendu, et les événements de progression cachés sont comptés une fois.
  - BR-127.E2 (limite) — Étant donné une ligne du journal que le système ne sait pas lire, quand la session HQ demande le journal, alors la ligne est gardée, et marquée comme illisible.
- **Source** : SRC-1 § 4.3 (« une ligne que `nunki` ne sait pas lire est gardée et marquée, parce qu'un log rendu en jetant l'inattendu cache précisément le run qui a mal tourné ; et une ligne qu'il sait lire et choisit de ne pas montrer […] est comptée et dite une fois » ; « c'est l'adaptateur de harnais qui rend son propre flux »).
- **Justification** : un journal rendu en jetant l'inattendu cache précisément le run qui a mal tourné (SRC-1 § 4.3).
- **Priorité** : Should — relâchée, la session HQ chercherait dans le flux brut ce que le rendu a jeté : coûteux, mais visible.
- **Cas d'utilisation** : UC-15

### BR-209 — Chaque arrêt qui attend un humain est notifié

- **Statut** : Validé
- **Règle** : Quand une mission s'arrête et attend le geste d'un humain, le système doit le notifier par le canal de notification du projet.
- **Critère de conformité** : sont notifiés : chaque problème majeur, dans ses quatre cas (BR-180), dont une limite de la mission atteinte (BR-99), un moniteur arrêté sur une erreur (BR-225) et un état de mission illisible (BR-294) ; la fin d'une livraison qui s'arrête avant la fusion, que la mission attende l'ordre de pousser ou la fusion de sa fonctionnalité (BR-190) ; une pull request de la stack fermée sans fusion (BR-285). La fin d'une livraison se notifie une fois, au point où elle s'arrête, pas à chaque étape. Tout autre arrêt où le suivi dit qu'un humain est attendu (BR-121) est notifié aussi, sauf ce qu'écarte BR-210.
- **Exemples** :
  - BR-209.E1 (nominal) — Étant donné la dernière tentative du lot « L2 » de « m1 » qui échoue, quand « m1 » est rendue à l'arbitre humain, alors une notification part par le canal du projet.
  - BR-209.E2 (limite) — Étant donné un projet dont la livraison s'arrête à la pull request, quand nunki a ouvert celle de la fonctionnalité de « m1 », alors une notification dit que « m1 » attend sa fusion, et ce n'est pas un problème majeur.
  - BR-209.E3 (limite) — Étant donné « m1 » à la limite de son budget, quand elle est rendue sur ce problème majeur, alors une notification dit la limite atteinte.
- **Source** : *Proposition de SRC-2* (« En bref » 11 : chaque arrêt est notifié). Décideur, 2026-12-21, Q2.34 ; 2026-12-22, Q2.37 a, Q2.42 a. BR-181, BR-190 et BR-196 disent déjà que le décideur est prévenu. OD-2 b (décideur, 2026-12-22, Q2.73 a) : prévenir partout où quelqu'un est attendu. *Proposition IA* pour le moniteur arrêté sur une erreur. *Révisée le 2026-12-22* (décideur, Q2.48 a) : le plafond du cadre est un problème majeur, et l'environnement à reconstruire n'attend plus personne. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-254 et BR-255 : les arrêts d'un plan. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : le moniteur arrêté sur une erreur est l'un des problèmes majeurs. *Révisée le 2026-12-22* (décideur, Q2.60 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : l'état illisible est l'un des problèmes majeurs. *Révisée aussi* par Q2.67 a (décideur, 2026-12-22) : le frein que la session HQ serre d'elle-même. *Révisée le 2026-12-22* (décideur, Q2.77) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : le frein, toujours ordonné par un humain, n'est plus notifié. *Révisée le 2026-12-23* (décideur, Q2.94 a) : les arrêts d'un plan n'existent plus.
- **Justification** : personne ne regarde l'écran pendant une mission (Q2.34). Un arrêt dont personne n'est prévenu dure jusqu'à ce que quelqu'un pense à regarder.
- **Priorité** : Must — relâchée, une mission arrêtée attendrait en silence (BO-1).
- **Cas d'utilisation** : UC-16

### BR-210 — Ce qui n'attend pas un geste nouveau d'un humain n'est pas notifié

- **Statut** : Validé
- **Règle** : Si une mission attend ce que nunki sait lever seul, ou ce qu'un humain vient lui-même de demander, alors le système ne doit rien notifier.
- **Critère de conformité** : ne sont pas notifiés, parce que nunki les lève seul : la remise à zéro d'une fenêtre du compte (BR-98), un harnais en panne, une forge muette ou un moteur de conteneurs muet sous son plafond d'attente (BR-97, BR-199, BR-283), un check en cours, un fournisseur réel pris (BR-116), un environnement que nunki reconstruit (BR-223), un tour attendu pour fusionner (BR-198), un volet, un lot de correction (BR-332), un point chez l'agent arbitre (BR-184). Un moniteur disparu que nunki relance ne l'est pas (BR-225). Un fournisseur que garde un run gelé non plus : la reprise qui le libère est à l'humain qui a gelé, et le suivi le dit (BR-116). Ne le sont pas non plus : une retenue, un gel ou un frein d'urgence, qu'un humain a toujours faits ou ordonnés (BR-288), un moniteur que le décideur a coupé, un geste refusé, que le refus dit à qui l'a fait, et la fin d'un push que le décideur a ordonné, que le geste lui rend (UC-22). Un lot qui dure n'est pas un arrêt : le suivi le dit (BR-101). Un lot terminé, et sa pull request ouverte pendant que la mission continue, non plus. Un jugement qui relance le lot, ou un jugement absent, n'en est pas un non plus (BR-318, BR-320). Une mission fusionnée n'attend personne, même quand son slot n'a pas pu être détruit (BR-268). Quand une attente passe son plafond et devient un problème majeur, elle est notifiée (BR-209).
- **Exemples** :
  - BR-210.E1 (nominal) — Étant donné une fenêtre du compte au-delà de son seuil, quand « m1 » attend sa remise à zéro, alors rien n'est notifié.
  - BR-210.E2 (limite) — Étant donné la forge muette, dont le plafond d'attente passe, quand cela devient un problème majeur, alors une notification part, et aucune n'est partie avant.
  - BR-210.E3 (limite) — Étant donné « m1 » que la session HQ retient sur l'ordre d'« Arnaud », quand la retenue est enregistrée, alors rien n'est notifié.
- **Source** : décideur, 2026-12-21, Q2.34 ; 2026-12-22, Q2.36 a (« Il ne t'appelle que sur un problème majeur »). OD-2 b (décideur, 2026-12-22, Q2.73 a) (distinguer l'attente de la fenêtre du compte d'une retenue). BR-179. *Proposition IA* pour la liste. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-251, BR-253 et BR-268 : l'attente d'une dépendance, et la mission fusionnée non archivée. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : le moteur muet, le fournisseur d'un run gelé, et la retenue ordonnée par un humain. *Révisée le 2026-12-22* (décideur, Q2.70, Q2.75, Q2.77) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : le jugement en cours de mission, et le frein. *Révisée le 2026-12-23* (décideur, Q2.94 a) : l'attente d'une dépendance n'existe plus ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : le lot de correction, et la pull request d'un lot.
- **Justification** : un décideur appelé pour rien cesse de lire les messages, et manque celui qui compte.
- **Priorité** : Should — relâchée, le décideur recevrait des messages sans geste à faire : coûteux, mais visible.
- **Cas d'utilisation** : UC-16

### BR-211 — Le message dit la mission, le cas, la cause, les gestes possibles et où les faire

- **Statut** : Validé
- **Règle** : Quand le système notifie un arrêt, il doit dire dans le message la mission, le cas, la cause, qui est attendu, les gestes possibles, où ils se font, et qu'une réponse au message n'en est pas un.
- **Critère de conformité** : le message nomme le projet et la mission, car un identifiant de mission ne vaut que dans son projet. Il dit la sorte d'arrêt ; pour un problème majeur, lequel des quatre cas (BR-180). Il dit la cause en une phrase de nunki, et qui est attendu, par son nom : l'arbitre humain (BR-64), ou le décideur quand lui seul a le geste (BR-121). Il nomme les gestes possibles, les mêmes que dit le suivi (BR-121), et dit où chacun se fait : par nunki, auprès du HQ du projet, ou sur la forge quand il s'agit de la pull request. Il dit en toutes lettres que répondre au message n'est pas un geste, et ne change rien à la mission (BR-219). L'arbitre humain a accès au HQ, le cadrage l'a vérifié (BR-291). Il porte l'adresse de la pull request à fusionner, ou de celle qui a été fermée, quand il y en a une. Pour un état de mission qui ne se lit pas, il le dit, nomme le décideur attendu, et les deux suites : réparer, ou mettre de côté (BR-295). Il porte l'heure de l'arrêt et de quoi le reconnaître : deux messages du même arrêt se reconnaissent, deux arrêts ne se confondent pas.
- **Exemples** :
  - BR-211.E1 (nominal) — Étant donné « m1 » dont l'arbitre humain est « Arnaud », rendue parce que les tentatives du lot « L2 » sont épuisées, quand l'arrêt est notifié, alors le message dit le projet, « m1 », la borne d'essais atteinte sur « L2 », qu'« Arnaud » est attendu, et les gestes : reprendre, recadrer ou clore.
  - BR-211.E2 (limite) — Étant donné deux projets qui ont chacun une mission « m1 » arrêtée, quand les deux arrêts sont notifiés, alors chaque message nomme son projet.
  - BR-211.E3 (limite) — Étant donné « m1 » dont la livraison s'arrête à la pull request, quand l'arrêt est notifié, alors le message dit que la fusion se fait sur la forge, à l'adresse de la pull request de la fonctionnalité, et que répondre au message ne fusionne rien.
- **Source** : *Proposition de SRC-2* (§ 4.7 : la mission, la raison de l'arrêt et le geste à faire). BR-121 et BR-181 (ce que dit la remise). *Proposition IA* pour le projet, la personne attendue, l'heure et ce qui fait reconnaître un arrêt. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-15 : l'endroit du geste, la réponse qui n'en est pas un, et la priorité, qui était *Should*. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-253, BR-254 et BR-255 : ce que dit l'arrêt d'un plan. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : qui est attendu, et les missions qui attendent. *Révisée le 2026-12-22* (décideur, Q2.53 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : l'arbitre humain fait ses gestes au HQ. *Révisée le 2026-12-23* (décideur, Q2.94 a) : ce que disait l'arrêt d'un plan est retiré.
- **Justification** : loin de son écran, le décideur doit savoir s'il doit revenir, et pour quoi. S'il répond au message en croyant agir, la mission attend toujours, et rien ne le lui dit.
- **Priorité** : Must — relâchée, le décideur croirait avoir agi en répondant, et la mission attendrait en silence (BO-1).
- **Cas d'utilisation** : UC-16

### BR-212 — Un message ne porte que les mots de nunki

- **Statut** : Validé
- **Règle** : Le système ne doit mettre dans un message de notification que ses propres mots, les noms que le décideur a validés et l'adresse de la pull request.
- **Critère de conformité** : un message ne porte aucun texte écrit par un agent, par l'auteur d'un commit, par un outil, par un service ou par la forge. Il n'en porte donc ni citation, ni journal, ni raison recopiée. Il ne porte aucun secret, ni ce qui donne accès au canal de notification lui-même. Pour un constat de sécurité, il dit seulement qu'un constat est à trancher : ni titre, ni sévérité, ni fichier, ni nombre, ni avis de l'agent arbitre. Cela vaut même quand le projet a choisi de publier le détail des constats : ce choix ne porte que sur la pull request (BR-168). Le message renvoie au suivi, où l'arbitre humain lit tout. Il y a accès, le cadrage l'a vérifié (BR-291).
- **Exemples** :
  - BR-212.E1 (nominal) — Étant donné « m1 » rendue sur un constat au-dessus du niveau déclaré, quand l'arrêt est notifié, alors le message dit qu'un constat de sécurité de « m1 » est à trancher, et rien d'autre du constat.
  - BR-212.E2 (limite) — Étant donné un projet qui publie le détail des constats dans ses pull requests, quand un tel arrêt est notifié, alors le message n'en dit pas plus.
  - BR-212.E3 (échec) — Étant donné une porte qui n'a pas pu se jouer, et dont l'outil a écrit un message d'erreur, quand l'arrêt est notifié, alors le message nomme la porte, et ne cite pas l'outil.
- **Source** : *Proposition IA*. BR-126 (le texte d'un agent), BR-168 (le détail des constats est tu par défaut) ; décideur, 2026-11-29, Q1.29 a. *Révisée le 2026-12-22* (décideur, Q2.53 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : l'arbitre humain lit le suivi au HQ.
- **Justification** : le canal de notification peut être hors de la machine du décideur. Ce qui y part ne se reprend pas.
- **Priorité** : Must — relâchée, un détail de sécurité ou un secret sortirait de la machine sans retour possible.
- **Cas d'utilisation** : UC-16

### BR-213 — Le canal de notification est le choix du projet

- **Statut** : Validé
- **Règle** : Le système ne doit notifier que par le canal de notification que le projet a déclaré.
- **Critère de conformité** : le décideur déclare le canal dans la configuration du projet, hors du dépôt et hors de portée des agents, pendant la préparation du dépôt ou plus tard (UC-1). nunki n'en impose, n'en choisit et n'en suppose aucun. L'envoi part de l'hôte, jamais du conteneur d'un agent. Le canal est lu au moment de l'envoi, pas figé au cadre : un canal corrigé pendant une mission sert dès l'essai suivant.
- **Exemples** :
  - BR-213.E1 (nominal) — Étant donné un canal déclaré par le projet, quand « m1 » s'arrête sur un problème majeur, alors la notification part par ce canal, et par aucun autre.
  - BR-213.E2 (limite) — Étant donné un canal qui échoue, que le décideur remplace dans la configuration du projet, quand vient l'essai suivant, alors il passe par le nouveau canal.
- **Source** : *Proposition de SRC-2* (« En bref » 11, § 4.7 : déclaré par le projet, lancé sur l'hôte, aucun canal imposé) ; liste C du périmètre. *Proposition IA* pour le canal lu à l'envoi. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : où se déclare le canal.
- **Justification** : seul le décideur sait où il lit ses messages, et ce qu'il accepte de laisser sortir de sa machine.
- **Priorité** : Must — relâchée, un message sortirait de la machine par une voie que le décideur n'a pas choisie.
- **Cas d'utilisation** : UC-16

### BR-214 — Sans canal de notification, aucune mission ne démarre

- **Statut** : Validé
- **Règle** : Si le projet n'a déclaré aucun canal de notification, alors le système doit refuser de démarrer une mission.
- **Critère de conformité** : le refus dit qu'aucun canal n'est déclaré, et comment en déclarer un. Il passe avant que rien ne soit figé, créé ni lancé : la mission reste non démarrée (BR-86). Cadrer reste possible sans canal. Une configuration du projet qui ne se lit pas fait refuser aussi, avec sa propre raison, jamais dite une absence de canal. Le contrôle du projet rend rouge la ligne du canal absent, et nomme le même geste (UC-25). La règle ne porte que sur le démarrage : une mission déjà démarrée continue quand le canal est retiré, et ses notifications dues suivent BR-217.
- **Exemples** :
  - BR-214.E1 (nominal) — Étant donné un projet qui a déclaré son canal de notification, quand le décideur démarre « m1 », alors le canal ne fait rien refuser, et « m1 » démarre.
  - BR-214.E2 (échec) — Étant donné un projet sans canal de notification, quand le décideur démarre « m1 », alors le démarrage est refusé, dit comment déclarer un canal, et aucun slot n'est créé.
  - BR-214.E3 (limite) — Étant donné « m1 » démarrée, quand le décideur retire le canal de la configuration du projet, alors « m1 » continue, et le suivi dit qu'aucun canal n'est déclaré.
- **Source** : décideur, 2026-12-22, Q2.51 b (« le démarrage est refusé »), Q2.42 a. *Révisée le 2026-12-22* (décideur, Q2.51 b) : la règle disait que la mission démarre et que l'absence est dite. *Proposition IA* pour la configuration illisible et pour la mission déjà démarrée. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : UC-1, où le canal se déclare.
- **Justification** : sans canal, un problème majeur attendrait en silence : personne ne regarde l'écran (Q2.34).
- **Priorité** : Must — relâchée, une mission s'arrêterait sans que personne puisse l'apprendre.
- **Cas d'utilisation** : UC-1, UC-10, UC-16, UC-25

### BR-215 — Une notification due survit à une interruption

- **Statut** : Validé
- **Règle** : Quand le système enregistre un arrêt à notifier, il doit enregistrer avec lui la notification due.
- **Critère de conformité** : l'arrêt et sa notification due s'écrivent ensemble, avant tout envoi. La notification reste due jusqu'à ce que le canal l'accepte, qu'elle soit sans objet (BR-220), ou qu'elle soit abandonnée (BR-217). Après une interruption, le système la reprend de l'état. Coupée avant l'envoi, elle part. Coupée entre l'envoi et l'enregistrement, elle repart : elle peut arriver deux fois, et le message dit le même arrêt (BR-211). Machine en veille : rien ne part pendant la veille, et la notification part au réveil. Si l'état ne se lit pas ou ne s'écrit pas, la notification du moniteur qui s'arrête pour cela part quand même, sans cette garde contre la répétition ; le message dit que l'état ne se lit pas ou ne s'écrit pas. Dès que la remise est gardée à part (BR-294), l'arrêt n'est plus notifié de nouveau.
- **Exemples** :
  - BR-215.E1 (nominal) — Étant donné la notification de l'arrêt de « m1 » due, et la machine qui s'endort avant l'envoi, quand elle se réveille et que l'arrêt tient, alors la notification part.
  - BR-215.E2 (limite) — Étant donné un message accepté par le canal, et le système coupé avant de l'enregistrer, quand il reprend, alors le message repart, et dit le même arrêt.
  - BR-215.E3 (échec) — Étant donné l'état de « m1 » qui ne se lit pas, quand le moniteur s'arrête pour cela, alors une notification dit que l'état de « m1 » ne se lit pas.
- **Source** : *Proposition IA*. BR-89 (l'état enregistré à chaque transition). *Révisée le 2026-12-22* (décideur, Q2.60 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la remise gardée à part.
- **Justification** : entre un message en double et un message perdu, le double se voit, le perdu non.
- **Priorité** : Must — relâchée, une interruption au mauvais moment laisserait un arrêt que personne n'apprend.
- **Cas d'utilisation** : UC-16

### BR-216 — Un arrêt fait une notification, et chacun la sienne

- **Statut** : Validé
- **Règle** : Le système doit tenir une notification, et une seule, pour chaque arrêt à notifier.
- **Critère de conformité** : deux processus qui constatent le même arrêt, comme le moniteur et une vérification, ne font qu'une notification due. Deux missions arrêtées en même temps ont chacune la leur : aucune n'est fondue dans une autre, et l'échec ou la lenteur de l'une ne retient pas l'autre. Une mission reprise, puis arrêtée de nouveau, même pour la même cause, fait un nouvel arrêt, donc une nouvelle notification. Une vérification qui relit une mission toujours au même arrêt n'en fait pas. Seule une interruption entre l'envoi et l'enregistrement peut répéter un message (BR-215).
- **Exemples** :
  - BR-216.E1 (nominal) — Étant donné « m1 » et « m2 » arrêtées au même moment, quand les arrêts sont notifiés, alors deux messages partent, un par mission.
  - BR-216.E2 (limite) — Étant donné le moniteur et une vérification qui constatent ensemble l'arrêt de « m1 », quand il est notifié, alors un seul message part.
  - BR-216.E3 (limite) — Étant donné « m1 » reprise, puis arrêtée de nouveau pour la même cause, quand l'arrêt est enregistré, alors une nouvelle notification part.
- **Source** : *Proposition IA*. BR-17 et BR-132 (les écritures concurrentes).
- **Justification** : des messages en double lassent ; un arrêt caché derrière un autre attend sans être vu.
- **Priorité** : Must — relâchée, l'arrêt d'une mission pourrait se perdre derrière celui d'une autre.
- **Cas d'utilisation** : UC-16

### BR-217 — Un canal qui échoue est réessayé, jusqu'à un plafond

- **Statut** : Validé
- **Règle** : Si le canal de notification échoue ou ne répond pas, alors le système doit réessayer jusqu'à un plafond.
- **Critère de conformité** : un canal qui ne répond pas dans [seuil à fixer] a échoué : son silence n'est jamais lu comme une acceptation. Une configuration du projet qui ne se lit pas à l'envoi est un essai échoué, jamais une absence de canal. Un canal retiré pendant la mission est aussi un essai échoué, avec sa propre raison : aucun canal déclaré. La mission continue, et un canal déclaré avant le plafond sert dès l'essai suivant (BR-213). Le système réessaie au rythme de [seuil à fixer], pendant [seuil à fixer] au plus depuis le premier échec. Ces valeurs n'ont pas de source : elles relèvent d'OD-45. Au-delà, la notification est abandonnée, et le suivi le dit (BR-218). Après une veille, une interruption ou un temps sans moniteur, au moins un essai est fait avant tout abandon, même si le plafond a passé.
- **Exemples** :
  - BR-217.E1 (nominal) — Étant donné un canal qui échoue une fois, quand le deuxième essai réussit, alors la notification est dite acceptée, et n'est plus envoyée.
  - BR-217.E2 (échec) — Étant donné un canal qui ne répond pas jusqu'au plafond, quand il passe, alors la notification est abandonnée, et le suivi dit pourquoi.
  - BR-217.E3 (limite) — Étant donné un plafond qui passe pendant la veille de la machine, quand elle se réveille, alors un essai est fait avant tout abandon.
  - BR-217.E4 (limite) — Étant donné une notification due, et le canal retiré de la configuration, quand le décideur en déclare un autre avant le plafond, alors la notification part par lui à l'essai suivant.
- **Source** : *Proposition IA*. Par analogie, BR-97 et BR-199 (une attente bornée, un silence qui n'est jamais une réponse). *Proposition de SRC-2* (§ 4.7) ne prévoit aucun nouvel essai : l'échec y est seulement consigné. *Révisée le 2026-12-22* (décideur, Q2.51 b) : le canal retiré pendant une mission.
- **Justification** : une panne brève du canal ne doit pas faire perdre un arrêt. Un essai sans fin garderait un processus en vie pour rien.
- **Priorité** : Must — relâchée, un échec bref du canal laisserait un arrêt que personne n'apprend.
- **Cas d'utilisation** : UC-16

### BR-218 — Le sort d'une notification se lit au suivi

- **Statut** : Validé
- **Règle** : Quand une mission est à un arrêt à notifier, le système doit dire à chaque suivi où en est sa notification.
- **Critère de conformité** : le suivi dit l'une de ces réponses : due, avec le nombre d'essais et la dernière raison d'échec ; acceptée par le canal, avec l'heure ; abandonnée, avec la raison ; sans objet (BR-220). Quand aucun canal n'est déclaré, le suivi le dit à toute étape de la mission, et c'est la raison de l'essai échoué (BR-217). « Acceptée » ne se dit que sur une réponse du canal. Le système ne dit jamais un message lu ou reçu. L'échec est aussi écrit au journal de nunki. Le texte que le canal a rendu est montré échappé (BR-126), et rien de ce qui donne accès au canal n'est montré.
- **Exemples** :
  - BR-218.E1 (nominal) — Étant donné une notification acceptée par le canal, quand on suit « m1 », alors le suivi la dit acceptée, avec l'heure.
  - BR-218.E2 (échec) — Étant donné une notification abandonnée, quand on suit « m1 », alors le suivi dit que l'arrêt n'a été notifié à personne, et pourquoi.
- **Source** : *Proposition de SRC-2* (§ 4.7 : l'échec est écrit au journal, et le suivi liste toujours les arrêts). *Proposition IA* pour les quatre réponses. *Révisée le 2026-12-22* (décideur, Q2.51 b) : l'absence de canal ne vaut plus que pour un canal retiré pendant la mission.
- **Justification** : un échec que rien ne montre recrée l'attente que la notification veut supprimer.
- **Priorité** : Must — relâchée, une notification perdue se lirait comme envoyée.
- **Cas d'utilisation** : UC-16, UC-15

### BR-219 — Une notification ne décide jamais du sort d'une mission

- **Statut** : Validé
- **Règle** : Le système ne doit rien changer au flux d'une mission à cause de sa notification.
- **Critère de conformité** : envoyée, répétée, échouée, abandonnée ou restée sans réaction, la notification laisse l'étape, les tentatives, les volets et la retenue tels quels. Son échec n'est pas un problème majeur : il ne fait pas un nouvel arrêt, et n'appelle aucune autre notification. L'envoi ne tient pas le slot : l'humain peut faire son geste pendant ce temps, et l'écriture du résultat n'en efface rien. Sans réaction, la mission reste arrêtée, sans limite de durée ; rien n'est tranché, livré ni clos à la place de l'humain, et un message accepté n'est pas répété. Une réponse venue par le canal n'est jamais un geste.
- **Exemples** :
  - BR-219.E1 (nominal) — Étant donné « m1 » rendue à l'arbitre humain, quand sa notification est abandonnée, alors « m1 » est toujours rendue, sur le même problème majeur, et rien n'est consommé.
  - BR-219.E2 (limite) — Étant donné un message accepté, et le décideur qui ne réagit pas, quand le temps passe, alors « m1 » reste arrêtée, et rien n'est livré.
  - BR-219.E3 (limite) — Étant donné un envoi en cours, quand l'arbitre humain reprend « m1 », alors la reprise passe, et le résultat de l'envoi ne l'efface pas.
- **Source** : *Proposition de SRC-2* (§ 4.7 : un échec « n'arrête rien de plus »). C-10 (seule une règle du décideur, ou un humain, tranche) ; BR-180 (la liste fermée). *Proposition IA* pour le reste.
- **Justification** : un message est une aide. Le sort d'une mission ne peut pas dépendre d'un service que nunki ne tient pas.
- **Priorité** : Must — relâchée, une panne du canal, ou un silence, changerait une mission sans que personne l'ait décidé.
- **Cas d'utilisation** : UC-16

### BR-220 — Un arrêt levé avant l'envoi n'est pas notifié

- **Statut** : Validé
- **Règle** : Si un arrêt est levé avant que sa notification parte, alors le système ne doit pas l'envoyer.
- **Critère de conformité** : le système relit l'état juste avant chaque essai. L'arrêt est levé quand la mission est reprise, recadrée, poussée, fusionnée ou close, ou quand ce qui l'arrêtait n'est plus. La notification est alors sans objet, et aucun essai ne suit. Si un autre arrêt a pris sa place, seul cet autre est notifié. Un arrêt levé pendant l'envoi peut avoir son message : il n'est pas rappelé.
- **Exemples** :
  - BR-220.E1 (nominal) — Étant donné un canal qui échoue, et « m1 » reprise entre deux essais, quand vient l'essai suivant, alors rien ne part.
  - BR-220.E2 (limite) — Étant donné « m1 » reprise, puis arrêtée pour une autre cause avant l'essai suivant, quand il vient, alors le seul message dit la nouvelle cause.
- **Source** : *Proposition IA*. BR-125 (le mot d'un processus ne vaut que pour l'état sur lequel il l'a dit).
- **Justification** : un message pour un arrêt déjà levé fait revenir le décideur pour rien.
- **Priorité** : Should — relâchée, le décideur serait appelé pour rien : coûteux, mais visible.
- **Cas d'utilisation** : UC-16

### BR-221 — Le moniteur ne s'arrête pas avant le sort de la notification

- **Statut** : Validé
- **Règle** : Tant qu'une notification est due et que son plafond d'essais n'est pas atteint, le moniteur de la mission ne doit pas s'arrêter de lui-même.
- **Critère de conformité** : le moniteur envoie la notification due. Il ne s'arrête, sur un arrêt qui attend un humain comme sur une erreur, qu'une fois la notification acceptée, sans objet ou abandonnée. Il écrit ensuite pourquoi il s'arrête (BR-125). Pendant ces essais, il ne lance rien pour la mission, et ne tient pas le slot. Quand une vérification constate l'arrêt et qu'aucun moniteur ne veille, elle le relance pour la notification (BR-118). Si le décideur a coupé le moniteur, la vérification fait elle-même un essai, dit son résultat, et laisse la notification due s'il échoue. Quand le moniteur disparaît à chaque relance, nunki envoie la notification sans lui (BR-225).
- **Exemples** :
  - BR-221.E1 (nominal) — Étant donné « m1 » rendue la nuit et un canal qui échoue d'abord, quand le canal accepte au deuxième essai, alors le moniteur l'enregistre, puis s'arrête.
  - BR-221.E2 (limite) — Étant donné le moniteur de « m1 » coupé par le décideur, quand une vérification constate un problème majeur, alors elle envoie elle-même la notification.
- **Source** : *Proposition IA*. BR-118 dit que le moniteur s'arrête quand la mission attend un humain : cette règle précise à quel moment.
- **Justification** : un moniteur arrêté dès l'arrêt ne laisserait personne pour réessayer un canal en panne.
- **Priorité** : Must — relâchée, un seul échec du canal, la nuit, suffirait à perdre la notification.
- **Cas d'utilisation** : UC-16, UC-14

### BR-222 — Un moniteur disparu est montré comme tel

- **Statut** : Validé
- **Règle** : Si le moniteur d'une mission a disparu sans dire pourquoi, alors le système doit le dire à chaque suivi.
- **Critère de conformité** : le suivi d'une mission, et la liste des missions, disent qu'aucun moniteur ne veille, que rien ne fait avancer la mission, et si une notification reste due. Rien n'est dit notifié. Le suivi le dit jusqu'à ce que nunki l'ait relancé (BR-225), puis dit la relance et son heure. Suivre ne change rien (BR-120) : ce n'est pas le suivi qui relance le moniteur. Un moniteur coupé par le décideur est dit coupé, pas disparu. Si le système ne sait pas si le moniteur vit, il dit qu'il ne le sait pas.
- **Exemples** :
  - BR-222.E1 (nominal) — Étant donné le moniteur de « m1 » disparu pendant un run, quand on suit « m1 », alors le suivi dit qu'aucun moniteur ne veille et que rien ne fait avancer « m1 ».
  - BR-222.E2 (limite) — Étant donné une notification due et le moniteur disparu avant l'envoi, quand on suit « m1 » avant la relance, alors le suivi dit la notification encore due, et suivre n'envoie rien.
- **Source** : *Proposition IA*. BR-124 (aucun moniteur, alors que la mission n'est pas à un arrêt, est une sortie à part). SRC-1 § 4.3 (`nunki mission status` dit si le moniteur veille). *Révisée le 2026-12-22* (décideur, Q2.52 a) : nunki relance le moniteur ; la règle garde ce que le suivi montre.
- **Justification** : entre la disparition et la relance, rien ne fait avancer la mission. Qui la suit doit le savoir.
- **Priorité** : Must — relâchée, une mission que rien ne fait avancer se lirait comme une mission en cours.
- **Cas d'utilisation** : UC-16, UC-15

### BR-225 — nunki relance seul un moniteur disparu

- **Statut** : Validé
- **Règle** : Si le moniteur d'une mission a disparu sans dire pourquoi, alors le système doit le relancer lui-même.
- **Critère de conformité** : la relance vaut tant que BR-118 demande un moniteur à la mission. Elle n'attend ni une session HQ, ni un geste, ni un humain qui regarde. Elle a lieu au plus tard [seuil à fixer] après la disparition, ou après le retour de la machine quand elle a redémarré ou dormi ; cette valeur n'a pas de source, elle relève d'OD-46. Le moniteur relancé reprend de l'état enregistré (BR-89) : il surveille le run vivant, rejoue ce qui est dû, et envoie la notification restée due si l'arrêt tient (BR-215). La disparition ne coûte ni tentative ni volet. Il n'y a jamais deux moniteurs pour une mission : quand nunki, une vérification et une reprise le relancent en même temps, un seul veille. Si le système ne sait pas si le moniteur vit, il n'en lance pas un second, et regarde de nouveau. Un moniteur que le décideur a coupé n'est pas relancé : la coupure est gardée, et tient après un redémarrage, jusqu'à ce que le décideur la lève (BR-118). Un moniteur qui s'est arrêté en disant pourquoi n'a pas disparu (BR-125), et nunki ne le relance pas de lui-même. S'il s'est arrêté sur une erreur, c'est tout de suite un problème majeur, une panne que nunki ne sait pas lever seul (BR-180), et la reprise le relance (BR-259). Un état de mission illisible en est un aussi (BR-294). Un moniteur qui disparaît à chaque relance, [seuil à fixer] fois de suite, est une panne que nunki ne sait pas lever : un problème majeur (BR-180). nunki cesse alors de le relancer jusqu'à la reprise de la mission, et envoie lui-même la notification de cet arrêt, sans ce moniteur, par les mêmes essais (BR-209, BR-217). Chaque relance est écrite au journal de nunki. Le moyen de tenir la règle relève de la phase 6.
- **Exemples** :
  - BR-225.E1 (nominal) — Étant donné le moniteur de « m1 » disparu pendant un run, et aucune session HQ ouverte, quand nunki le constate, alors il le relance, et « m1 » avance sans qu'un humain ait rien fait.
  - BR-225.E2 (limite) — Étant donné la machine qui redémarre pendant le run de « m1 », quand elle est revenue, alors le moniteur de « m1 » est relancé, et le run interrompu est rejoué sans consommer de tentative.
  - BR-225.E3 (limite) — Étant donné le moniteur de « m1 » coupé par le décideur, quand la machine redémarre, alors il n'est pas relancé, et le suivi le dit coupé.
  - BR-225.E4 (limite) — Étant donné le moniteur de « m1 » disparu, et une vérification demandée au moment où nunki le relance, quand les deux ont fini, alors un seul moniteur veille sur « m1 ».
  - BR-225.E5 (échec) — Étant donné le moniteur de « m1 » qui disparaît à chaque relance jusqu'au seuil, quand le seuil est atteint, alors « m1 » est rendue sur un problème majeur, le moniteur n'est plus relancé, et nunki notifie l'arrêt sans lui.
  - BR-225.E6 (échec) — Étant donné le moniteur de « m1 » qui s'arrête en disant une erreur, quand nunki le lit, alors il ne le relance pas, et « m1 » est rendue tout de suite sur un problème majeur qui nomme cette erreur.
- **Source** : décideur, 2026-12-22, Q2.52 a (« nunki le constate et le relance seul ; le moyen en phase 6 ») ; Q2.34. SRC-1 § 4.3 (`HQ_NO_MONITOR` coupe le moniteur ; le démarrage, la vérification, la reprise et la relance le lancent) ne le relançait que sur un geste. *Proposition IA* : le délai de la relance, et la disparition répétée tenue pour une panne. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : le moniteur arrêté sur une erreur, face au moniteur disparu. *Révisée le 2026-12-22* (décideur, Q2.60 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : le moniteur arrêté par un état illisible.
- **Justification** : le moniteur est ce qui fait avancer la mission et ce qui prévient. Disparu, il ne peut pas le dire lui-même.
- **Priorité** : Must — relâchée, un redémarrage de la machine laisserait chaque mission arrêtée, en silence (BO-1).
- **Cas d'utilisation** : UC-14, UC-16

### BR-128 — Les gestes sur un agent passent toujours

- **Statut** : Validé
- **Règle** : Le système doit exécuter une consigne ou son retrait, un gel, une retenue, une reprise ou un frein d'urgence quel que soit le verrou du slot.
- **Critère de conformité** : ces gestes ne prennent pas le slot, et ne sont jamais refusés parce qu'une vérification, le moniteur ou un autre geste le tient. Ils passent depuis n'importe quel terminal : si la session HQ est morte, le décideur les fait lui-même. Ils s'appliquent au conteneur, jamais à un mécanisme que l'agent pourrait ne pas voir (C-9).
- **Exemples** :
  - BR-128.E1 (nominal) — Étant donné « m1 » au lot « L1 », sans autre geste en cours, quand la session HQ la retient, sur l'ordre d'« Arnaud », avec sa raison, alors la retenue est enregistrée.
  - BR-128.E2 (limite) — Étant donné une vérification de « m1 » qui tient son slot, quand la session HQ gèle l'agent, sur l'ordre d'« Arnaud », alors le gel a lieu sans attendre.
  - BR-128.E3 (limite) — Étant donné la session HQ morte, quand le décideur serre le frein d'urgence de « m1 » depuis un autre terminal, alors le conteneur de l'agent est tué.
- **Source** : SRC-1 § 4.2 (« `say`, `pause`, `resume`, `stop`, `kill` aussi : ce sont des gestes sur un run en cours, pas des transitions concurrentes »), § 4.3 (« Ils s'appliquent au conteneur, pas à un hook que l'agent pourrait ne pas voir, et ils passent toujours, verrou de slot ou pas, depuis n'importe quel terminal — si la session HQ est morte, l'humain les tape lui-même ») ; C-9 ; BR-17. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-18 : le retrait d'une consigne (BR-226).
- **Justification** : un geste qui attendrait un verrou tenu par une session morte n'arrêterait rien.
- **Priorité** : Must — relâchée, l'humain ne pourrait pas arrêter un agent pendant qu'une vérification tourne : un dommage irrattrapable (BO-4).
- **Cas d'utilisation** : UC-17

### BR-129 — Une consigne va au run suivant du codeur

- **Statut** : Validé
- **Règle** : Quand la session HQ laisse une consigne, le système doit la déposer pour le run suivant du codeur, jamais pour le run en cours, ni pour un agent qui juge.
- **Critère de conformité** : il n'y a pas de canal pendant un run. La consigne est déposée dans le fichier de suivi de la mission, datée et signée de son auteur ; le codeur le lit avant tout, au run suivant. Laissée avant le premier run, elle est lue par lui. Une consigne vide est refusée. Si la consigne presse, la session HQ, sur l'ordre d'un humain, retient la mission en interrompant le tour, puis la reprend : le run relancé la lit. Une consigne n'efface rien de ce que le fichier de suivi porte déjà. Le run qui la reçoit est le premier run du codeur lancé après son dépôt, quel qu'en soit le motif : une nouvelle tentative, un volet, un autre lot. Le suivi dit, pour chaque consigne, qu'elle attend encore, quel run l'a reçue et quand, ou qu'elle a été retirée (BR-226). Reçue ne veut pas dire suivie : le système ne le prétend jamais. Quand aucun run du codeur n'est prévu, il le dit au dépôt.
- **Exemples** :
  - BR-129.E1 (nominal) — Étant donné le run du lot « L1 » de « m1 » en cours, quand la session HQ laisse la consigne « ne touche pas au module de facturation », alors la consigne est dans le fichier de suivi, datée et signée, le code reviewer et l'agent security de « L1 » ne la reçoivent pas, et le run suivant du codeur la lit.
  - BR-129.E2 (échec) — Étant donné une consigne vide, quand la session HQ la laisse, alors elle est refusée, et rien n'est déposé.
  - BR-129.E3 (limite) — Étant donné « m1 » cadrée et pas encore démarrée, quand la session HQ laisse une consigne, alors elle est déposée, et le premier run de « m1 » la lit.
  - BR-129.E4 (nominal) — Étant donné la consigne de E1, quand le run suivant du codeur est lancé, alors le suivi de « m1 » dit que ce run l'a reçue, et quand, et non qu'il l'a suivie.
- **Source** : SRC-1 § 4.3 (« `say` change de sens avec le run : il n'y a pas de canal pendant un run. Une consigne est déposée dans `FOLLOWUP_HQ.md` et lue au run suivant ; si elle presse, `stop --now` termine le run en cours proprement et la relance la porte »), § 4.1 (`FOLLOWUP_HQ.md` est à l'humain et au HQ, en lecture seule pour l'agent). La consigne avant le premier run, et qu'elle n'efface rien : *Proposition IA*, tirée de l'existant. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-18 : le run qui a reçu la consigne. *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.89 : des agents qui jugent passent entre deux runs du codeur.
- **Justification** : une consigne prétendue pour le run en cours serait un message que l'agent ne lit jamais (SRC-1 § 4.3).
- **Priorité** : Must — relâchée, la session HQ croirait l'agent averti alors qu'il ne l'est pas, sans que rien ne le dise.
- **Cas d'utilisation** : UC-17

### BR-130 — Une retenue demandée par un humain porte sa raison

- **Statut** : Validé
- **Règle** : Si un humain retient une mission sans donner de raison, alors le système doit refuser la retenue.
- **Critère de conformité** : rien n'est retenu ni interrompu avant que la raison soit donnée. Une raison faite de blancs n'est pas une raison. La retenue garde sa raison et son auteur ; ils paraissent partout où la retenue est montrée, et à la reprise (BR-119).
- **Exemples** :
  - BR-130.E1 (nominal) — Étant donné « m1 » au lot « L2 », quand la session HQ la retient, sur l'ordre d'« Arnaud », avec la raison « attendre la décision sur le schéma », alors la retenue est enregistrée, avec cette raison et son auteur.
  - BR-130.E2 (échec) — Étant donné « m1 » au lot « L2 », quand la session HQ la retient, sur l'ordre d'« Arnaud », sans raison, alors la retenue est refusée, et le run en cours n'est pas interrompu.
- **Source** : SRC-1 § 4.3 (« Une retenue porte sa raison : `stop` exige `--because`, et la raison paraît partout où la retenue était déjà montrée […] et au `resume`. Une mission retenue sans raison est une mission que la session suivante relance sans savoir pourquoi elle dormait »). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : l'ordre d'un humain.
- **Justification** : une retenue sans raison se lit, une semaine plus tard, comme une mission oubliée.
- **Priorité** : Must — relâchée, la session suivante relancerait une mission sans savoir pourquoi elle était retenue, peut-être sur un agent qui faisait du tort.
- **Cas d'utilisation** : UC-17

### BR-288 — La session HQ ne retient, ne gèle, ne freine ni ne reprend que sur l'ordre d'un humain

- **Statut** : Validé
- **Règle** : Si la session HQ demande une retenue, un gel, un frein d'urgence ou une reprise sans nommer l'humain qui l'a ordonné, alors le système doit refuser le geste.
- **Critère de conformité** : rien n'est retenu, interrompu, gelé, tué ni relancé, et le refus dit ce qui manque. L'humain est un humain nommé (BR-139), décideur ou non. La retenue, le gel, le frein ou la reprise porte son nom comme auteur, et dit que la session HQ l'a fait pour lui ; ce nom paraît partout où le geste est montré (BR-119). Le geste compte comme celui de cet humain (Q2.5 a). La session HQ ne juge pas le fond du travail : si elle croit utile d'arrêter une mission, elle le dit à l'humain, et ne l'arrête pas d'elle-même. Un humain peut toujours freiner lui-même (BR-128). Ce qui s'arrête sans humain s'arrête par une règle de nunki (BR-99, BR-100, BR-318), et ne porte le nom de personne.
- **Exemples** :
  - BR-288.E1 (nominal) — Étant donné « Arnaud » qui ordonne à la session HQ de retenir « m1 », quand elle le fait avec sa raison, alors « m1 » est retenue, et la retenue porte le nom d'« Arnaud ».
  - BR-288.E2 (échec) — Étant donné la session HQ qui veut geler l'agent de « m1 » sans ordre, quand elle le demande, alors le gel est refusé, et le run de « m1 » continue.
  - BR-288.E4 (échec) — Étant donné la session HQ qui veut serrer le frein d'urgence de « m1 » sans ordre, quand elle le demande, alors le frein est refusé, dit ce qui manque, et le run de « m1 » continue.
  - BR-288.E3 (échec) — Étant donné « m1 » retenue par le frein d'urgence, quand la session HQ la reprend sans nommer d'humain, alors la reprise est refusée, et « m1 » reste retenue.
- **Source** : BR-119 (l'auteur d'une retenue est une personne) ; décideur, 2026-12-15, Q2.5 a ; SRC-1 § 2, § 4.2 (la session HQ n'orchestre pas). *Proposition IA* de l'analyste métier, lot K (2026-12-22). *Révisée le 2026-12-22* (décideur, Q2.67 a, d'après Q2.26 a) : la reprise demande aussi l'ordre d'un humain ; le frein reste libre. *Révisée le 2026-12-22* (décideur, Q2.77 a) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : le frein demande aussi l'ordre d'un humain ; cela remplace la part de Q2.67 a qui le laissait libre.
- **Justification** : rien n'est notifié d'une retenue, puisqu'un humain vient de la demander (BR-210). Posée sans lui, elle arrêterait la mission sans que personne le sache. Et un agent arrêté parce qu'il fait des dégâts ne repart pas sur la seule décision d'une IA (Q2.26 a).
- **Priorité** : Must — relâchée, une mission attendrait en silence, arrêtée par un agent (BO-1), ou repartirait sans qu'un humain l'ait voulu (BO-4).
- **Cas d'utilisation** : UC-17

### BR-131 — Une retenue est enregistrée même quand l'interruption du tour échoue

- **Statut** : Validé
- **Règle** : Quand un humain retient une mission en demandant d'interrompre le tour, le système doit enregistrer la retenue, que l'interruption réussisse ou non.
- **Critère de conformité** : la retenue ne dépend ni du run ni du moteur de conteneurs. Si l'interruption échoue (le run est gelé, le moteur ne répond pas, le run est déjà fini), la retenue est enregistrée quand même, et l'état dit que le tour n'a pas été interrompu, et pourquoi. Le système ne dit jamais avoir interrompu un tour qu'il n'a pas interrompu.
- **Exemples** :
  - BR-131.E1 (nominal) — Étant donné le run du lot « L1 » de « m1 » en cours, quand la session HQ, sur l'ordre d'« Arnaud », retient « m1 » en demandant d'interrompre, alors la retenue est enregistrée, et l'agent finit son tour proprement.
  - BR-131.E2 (échec) — Étant donné le run de « m1 » gelé, quand la session HQ, sur l'ordre d'« Arnaud », retient « m1 » en demandant d'interrompre, alors la retenue est enregistrée, et le système dit que le tour n'a pas pu être interrompu.
  - BR-131.E3 (limite) — Étant donné le run de « m1 » fini une seconde plus tôt, quand la session HQ, sur l'ordre d'« Arnaud », retient « m1 » en demandant d'interrompre, alors la retenue est enregistrée, et l'état dit qu'aucun tour n'a été interrompu.
- **Source** : SRC-1 § 4.3 (« `stop` dit deux choses, et la première est inconditionnelle. Toujours, la mission est retenue » ; « `--now` choisit seulement le sort du run déjà lancé » ; « `exec` dans un conteneur en pause est refusé d'emblée »).
- **Justification** : la retenue est ce que l'humain veut d'abord. L'interruption n'en est que la seconde clause.
- **Priorité** : Must — relâchée, une retenue demandée ne serait pas posée, et la mission repartirait au run suivant sans que l'humain le sache.
- **Cas d'utilisation** : UC-17

### BR-132 — Aucune écriture concurrente n'efface une retenue

- **Statut** : Validé
- **Règle** : Si l'état d'une mission est écrit pendant qu'une retenue s'enregistre, alors le système doit garder la retenue.
- **Critère de conformité** : une vérification ou le moniteur qui enregistre une transition pendant la retenue ne l'efface pas. Seule la reprise lève la retenue (BR-136). De même, aucune écriture concurrente ne défait une reprise.
- **Exemples** :
  - BR-132.E1 (nominal) — Étant donné « m1 » sans vérification en cours, quand la session HQ la retient sur l'ordre d'« Arnaud », alors la retenue est dans l'état.
  - BR-132.E2 (limite) — Étant donné une vérification de « m1 » qui relit un run et va enregistrer sa transition, quand la session HQ, sur l'ordre d'« Arnaud », retient « m1 » au même moment, alors, la vérification finie, la retenue est toujours dans l'état, et aucun run n'est lancé.
- **Source** : SRC-1 § 4.2 (« L'état de `nunki` est persisté, et verrouillé » : ces gestes passent sans le verrou), § 4.3 (« la première est inconditionnelle »). Qu'aucune écriture concurrente ne l'efface : *Proposition IA* ; SRC-1 ne dit pas comment deux écritures se rencontrent quand l'une passe sans le verrou.
- **Justification** : un geste qui passe sans verrou rencontre des écritures qui le prennent. Une retenue perdue est pire qu'une retenue refusée : l'humain la croit posée.
- **Priorité** : Must — relâchée, une retenue posée pendant une vérification pourrait disparaître, et la mission repartirait sans que l'humain le sache.
- **Cas d'utilisation** : UC-17

### BR-133 — Une interruption demandée par l'humain ne coûte aucune tentative

- **Statut** : Validé
- **Règle** : Quand un humain retient une mission en interrompant le tour en cours, le système doit relire ce run sans consommer de tentative.
- **Critère de conformité** : l'agent reçoit une fin de tour propre, et écrit son bloc de reprise. À la reprise, le run est relancé à la même tentative, depuis ce bloc. Un verdict écrit avant la fin du tour tient, comme pour un tour épargné (BR-98).
- **Exemples** :
  - BR-133.E1 (nominal) — Étant donné le lot « L2 » de « m1 », tentative 1, quand la session HQ, sur l'ordre d'« Arnaud », retient « m1 » en interrompant le tour, puis la reprend, alors le lot « L2 » est relancé à la tentative 1.
  - BR-133.E2 (limite) — Étant donné le lot « L2 » à sa dernière tentative, quand la session HQ, sur l'ordre d'« Arnaud », retient « m1 » en interrompant le tour, puis la reprend, alors « m1 » ne revient pas à l'humain pour tentatives épuisées.
- **Source** : décideur, 2026-12-20, Q2.27 a (« Non. C'est ton geste, pas une faute de l'agent »). SRC-1 § 4.3 dit que la retenue laisse le dossier « intact et reprenable », et que la fin de tour au seuil d'une fenêtre « ne coûte aucune tentative », mais il ne dit pas ce que coûte un tour que l'humain interrompt.
- **Justification** : le geste est celui de l'humain, pas une faute de l'agent. S'il coûtait une tentative, une consigne urgente pourrait rendre une mission à l'humain.
- **Priorité** : Should — relâchée, une interruption userait une tentative : coûteux, mais visible au suivi.
- **Cas d'utilisation** : UC-17

### BR-134 — Un gel suspend tout le slot tel quel

- **Statut** : Validé
- **Règle** : Quand un humain gèle un agent, lui-même ou par la session HQ sur son ordre, le système doit geler tels quels les conteneurs du slot : l'agent, sa preuve et le pare-feu qu'ils partagent.
- **Critère de conformité** : rien n'est perdu, et la reprise les dégèle exactement là (BR-136). Un run gelé est dit gelé, jamais en cours, bloqué ou inconnu ; la vérification n'en conclut rien, et le contrôle de blocage ne le compte pas. Une campagne gelée est relue en vol, jamais en retard ; dégelée, son délai compte le temps gelé. Sans run, le gel est refusé, et le système le dit.
- **Exemples** :
  - BR-134.E1 (nominal) — Étant donné le run du lot « L1 » de « m1 » en cours, quand la session HQ, sur l'ordre d'« Arnaud », gèle l'agent, alors l'agent, sa preuve et le pare-feu sont gelés, et le suivi dit « m1 » gelée.
  - BR-134.E2 (limite) — Étant donné le run de « m1 » gelé depuis une heure, quand la vérification le relit, alors elle ne conclut rien, et dit que la reprise le dégèle.
  - BR-134.E3 (échec) — Étant donné « m1 » sans run, quand la session HQ, sur l'ordre d'« Arnaud », gèle l'agent, alors le gel est refusé, et le système dit qu'il n'y a pas de run.
- **Source** : SRC-1 § 4.3 (« `pause` / `resume` gèle les conteneurs du slot — l'agent, sa preuve et le pare-feu qu'ils partagent —, tels quels, au milieu de ce qu'ils font » ; « Une campagne gelée est relue en vol, jamais en retard ; dégelée, son délai compte le temps gelé » ; « Un conteneur gelé n'est pas un conteneur qui tourne » ; « un contrôle qui n'a pas de mot pour « gelé » ment aussi »).
- **Justification** : un agent gelé lu comme bloqué serait arrêté, et son lot compté comme une tentative échouée (SRC-1 § 4.3).
- **Priorité** : Must — relâchée, un agent gelé serait lu comme bloqué ou mort, et son travail compté comme un échec.
- **Cas d'utilisation** : UC-17

### BR-135 — Le frein d'urgence tue l'agent sur-le-champ, et retient la mission

- **Statut** : Validé
- **Règle** : Quand un humain serre le frein d'urgence, lui-même ou par la session HQ sur son ordre, le système doit retenir la mission, puis tuer tout de suite le conteneur de l'agent.
- **Critère de conformité** : rien n'est attendu de l'agent. Le dossier de la mission et le travail commité restent. Le lot en cours est une tentative échouée. La retenue porte le frein comme raison, et l'humain qui l'a serré ou ordonné comme auteur (BR-288). Aucun run ne repart avant la reprise, qu'un humain fait ou ordonne (BR-136, BR-288), et le run suivant repart alors du dernier bloc de reprise écrit. Sans run, le frein est refusé, et le système le dit. Un moteur de conteneurs qui ne répond pas fait échouer le frein, qui le dit (BR-19) : la retenue est enregistrée quand même (BR-131), et le lot ne compte aucune tentative échouée, puisque l'agent n'a pas été tué.
- **Exemples** :
  - BR-135.E1 (nominal) — Étant donné le run du lot « L2 » de « m1 » en cours, tentative 1, quand « Arnaud » serre le frein d'urgence, alors le conteneur de l'agent est tué tout de suite, et la tentative 1 de « L2 » est échouée.
  - BR-135.E2 (échec) — Étant donné un moteur de conteneurs qui ne répond pas, quand la session HQ serre le frein d'urgence de « m1 » sur l'ordre d'« Arnaud », alors le système dit que le frein a échoué, et ne dit pas l'agent tué ; « m1 » est retenue, et aucune tentative n'est comptée échouée.
  - BR-135.E3 (limite) — Étant donné « m1 » retenue par le frein, après l'échec de la tentative 1 du lot « L2 », quand la session HQ reprend « m1 » sur l'ordre d'« Arnaud », alors le lot « L2 » repart à la tentative 2, depuis le dernier bloc de reprise écrit.
- **Source** : SRC-1 § 4.3 (« `nunki mission kill` : frein d'urgence : le conteneur est tué immédiatement, rien n'est attendu » ; « après un `kill`, le lot en cours est une tentative échouée et la relance repart du dernier état de reprise écrit ») ; décideur, 2026-12-20, Q2.26 a (« La mission reste arrêtée jusqu'à ce que tu la reprennes, et le lot compte une tentative ratée »). La retenue enregistrée quand le moteur ne répond pas, et l'absence de tentative échouée dans ce cas : *Proposition IA*, qui applique BR-131 et BR-19 au frein. *Révisée le 2026-12-22* (décideur, Q2.77) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : qui serre le frein.
- **Justification** : le frein d'urgence sert quand un agent fait du tort : rien ne doit attendre qu'il finisse, et rien ne doit le relancer sans l'humain (Q2.26).
- **Priorité** : Must — relâchée, un agent qui fait du tort continuerait jusqu'à la fin de son tour (BO-4).
- **Cas d'utilisation** : UC-17

### BR-136 — La reprise lève la retenue et dégèle, sans changer le flux

- **Statut** : Validé
- **Règle** : Quand un humain nommé reprend une mission, lui-même ou par la session HQ sur son ordre, le système doit lever sa retenue, et dégeler ses conteneurs s'ils sont gelés.
- **Critère de conformité** : un seul geste fait les deux : la mission était retenue ou gelée, elle ne l'est plus. Seul un conteneur gelé est dégelé. Le flux reste exactement où il était. La reprise ne demande pas de run. Elle dit ce qu'elle a levé, ou qu'il n'y avait rien à lever. La session HQ nomme l'humain qui l'ordonne, et la reprise porte son nom (BR-288). Une mission rendue sur un problème majeur, dont une limite atteinte (BR-99), se reprend par UC-20 ; ce geste-là ne lève pas la retenue qui la tiendrait aussi (BR-260). La reprise relance le moniteur, sauf si le décideur l'a coupé (BR-118).
- **Exemples** :
  - BR-136.E1 (nominal) — Étant donné « m1 » retenue au lot « L2 », quand « Arnaud » la reprend, alors la retenue est levée, et le lot « L2 » repart là où il était.
  - BR-136.E2 (limite) — Étant donné « m1 » gelée, quand « Arnaud » la reprend, alors ses conteneurs sont dégelés exactement là où ils étaient.
  - BR-136.E3 (limite) — Étant donné « m1 » ni retenue ni gelée, quand « Arnaud » la reprend, alors le système dit qu'il n'y avait rien à lever, et rien ne change.
- **Source** : SRC-1 § 4.3 (« C'est `resume` qui la lève — le même verbe que celui qui dégèle un conteneur, parce que pour la main qui le tape c'est une seule chose » ; « Ce verbe n'a pas besoin d'un run » ; « le flux est exactement où il était quand on la lève » ; la retenue posée au plafond d'attente du harnais, que `resume` lève ; le moniteur lancé par `nunki mission resume`), § 7 (le plafond se relève par `nunki mission reframe`, puis `nunki mission resume`). *Révisée le 2026-12-22* (décideur, Q2.37 a) : au plafond d'attente du harnais, nunki ne pose plus de retenue (BR-97). *Révisée aussi* par Q2.48 a (décideur, 2026-12-22) : ni à un plafond du cadre (BR-99). *Révisée aussi* par Q2.67 a (décideur, 2026-12-22) : la session HQ ne reprend que sur l'ordre d'un humain.
- **Justification** : pour la main qui le tape, c'est une seule chose : la mission était retenue, elle ne l'est plus (SRC-1 § 4.3).
- **Priorité** : Must — relâchée, une reprise pourrait dire la mission reprise et laisser son agent gelé, ou déplacer son flux, sans que rien ne le dise.
- **Cas d'utilisation** : UC-17

### BR-226 — Une consigne qu'aucun run n'a reçue se retire

- **Statut** : Validé
- **Règle** : Tant qu'aucun run n'a reçu une consigne, le système doit la retirer quand la session HQ ou le décideur le demande.
- **Critère de conformité** : une consigne retirée n'est reçue par aucun run. Les autres consignes restent. Le système garde la trace du retrait, avec son auteur et sa date ; le suivi le montre. Le retrait passe comme la consigne elle-même, même quand un autre geste tient le slot (BR-128). Une consigne qu'un run a reçue ne se retire plus : le retrait est refusé, ne change rien, et nomme ce run. Le refus dit ce qui reste possible : laisser une autre consigne, ou retenir la mission en interrompant le tour (BR-129). Si un run part au moment du retrait, un seul des deux l'emporte, et la réponse dit lequel. Si le système ne sait pas si un run a reçu la consigne, il le dit, et ne dit jamais l'avoir retirée.
- **Exemples** :
  - BR-226.E1 (nominal) — Étant donné une consigne laissée pendant le run du lot « L1 » de « m1 », quand la session HQ la retire avant le run suivant du codeur, alors ce run ne la reçoit pas, et le suivi dit qui l'a retirée, et quand.
  - BR-226.E2 (échec) — Étant donné une consigne que le run du lot « L2 » a reçue, quand la session HQ la retire, alors le retrait est refusé, et nomme ce run.
  - BR-226.E3 (limite) — Étant donné deux consignes en attente, quand la session HQ retire la première, alors le run suivant du codeur reçoit la seconde seule.
- **Source** : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-18. S'appuie sur BR-128 et BR-129. SRC-1 ne prévoit aucun retrait.
- **Justification** : une consigne donnée par erreur se corrige sans frais tant que personne ne l'a lue. Une fois un run parti avec elle, dire qu'elle est retirée serait faux : l'agent l'a peut-être déjà suivie.
- **Priorité** : Must — relâchée, la session HQ croirait retirée une consigne que l'agent suit, sans que rien ne le dise.
- **Cas d'utilisation** : UC-17, UC-15

### BR-245 — Un recadrage montre ce qui changerait avant de rien changer

- **Statut** : Validé
- **Règle** : Quand un humain recadre une mission, le système ne doit figer que le cadre dont il lui a montré les différences, et qu'il a validé.
- **Critère de conformité** : les différences sont dites champ par champ, avec l'ancienne et la nouvelle valeur : une liste réordonnée n'est pas un changement, sauf celle des lots, dont l'ordre est celui de la stack, et un lot renuméroté n'en est pas deux. Le système dit aussi quels lots sont terminés et le restent, ce qui sera jugé de nouveau (BR-249), et si une limite est déjà atteinte. Recadre qui le peut : le décideur, ou l'arbitre humain pour lever un problème majeur, dans les limites de BR-286. Tant qu'il n'a pas validé, rien ne change. Si le cadre a changé depuis qu'il a été montré, rien n'est figé, et il est montré de nouveau. Le remplacement se fait en entier ou pas du tout, même interrompu. L'état garde l'ancien cadre, la date et le nom de celui qui a validé ; un humain que le système ne sait pas nommer est refusé, comme en BR-139.
- **Exemples** :
  - BR-245.E1 (nominal) — Étant donné « m1 » limitée à 10 heures de travail, et son dossier qui en dit 15, quand le décideur demande le recadrage sans le valider, alors il lit « heures de travail : 10, puis 15 », et le cadre figé dit toujours 10.
  - BR-245.E2 (échec) — Étant donné ces différences montrées, puis un lot ajouté au dossier, quand le décideur valide, alors rien n'est figé, et le système montre ce lot.
  - BR-245.E3 (limite) — Étant donné un recadrage validé que la veille de la machine interrompt, quand l'état de « m1 » est relu, alors son cadre figé est l'ancien en entier, ou le nouveau en entier.
- **Source** : SRC-1 § 4.1 (point 3 : le verbe « dit d'abord ce qui changerait et ne change rien, champ par champ ») ; par analogie, BR-68, BR-86 et BR-139. *Proposition IA* : le cadre changé depuis, l'interruption, et l'auteur gardé. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : qui recadre. *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 : l'ordre des lots, et les lots terminés montrés.
- **Justification** : le cadre borne la mission. Le changer sans le lire reviendrait à la laisser partir sur un cadre que personne n'a validé (BO-4).
- **Priorité** : Must — relâchée, une borne ou une exigence changerait sans que le décideur l'ait lue, et rien ne le montrerait.
- **Cas d'utilisation** : UC-11

### BR-246 — Une mission ne se recadre pas pendant un run

- **Statut** : Validé
- **Règle** : Tant qu'un run ou une campagne d'une mission est en cours, le système doit refuser de la recadrer.
- **Critère de conformité** : le refus nomme ce qui est en cours, et dit que retenir la mission ouvre la voie (UC-17). Un run dont le système ne sait pas s'il vit encore fait refuser aussi (BR-19). Le recadrage prend le slot, comme tout geste qui change l'état de la mission : un geste en cours le fait refuser (BR-17). Une mission fusionnée ou close ne se recadre pas. Une mission en attente des checks de la forge se recadre, et sa livraison s'arrête (BR-195).
- **Exemples** :
  - BR-246.E1 (nominal) — Étant donné « m1 » rendue sur un plafond, sans run en cours, quand le décideur la recadre, alors le recadrage a lieu.
  - BR-246.E2 (échec) — Étant donné le run du lot « L2 » de « m1 » en cours, quand le décideur recadre « m1 », alors c'est refusé, le refus nomme ce run, et le cadre figé ne change pas.
  - BR-246.E3 (limite) — Étant donné « m1 » retenue, et son run fini, quand le décideur la recadre, alors le recadrage a lieu, et « m1 » reste retenue.
- **Source** : SRC-1 § 4.1 (point 3 : « Il refuse pendant un run (le périmètre changerait sous un agent qui est dedans) ») ; BR-17, BR-195. *Proposition IA* : la campagne, et la mission fusionnée ou close.
- **Justification** : le cadre fixe le périmètre de l'agent. Changé sous un agent qui travaille, il rendrait faux ce que cet agent rendra.
- **Priorité** : Must — relâchée, un run fini serait jugé sur un cadre qu'il n'a pas suivi, sans que rien ne le dise.
- **Cas d'utilisation** : UC-11

### BR-247 — Un recadrage ne touche ni aux lots terminés, ni à la place du lot en cours

- **Statut** : Validé
- **Règle** : Si un nouveau cadre change ou retire un lot terminé, retire le lot en cours, ou change la branche de la fonctionnalité, alors le système doit refuser le recadrage.
- **Critère de conformité** : un lot se reconnaît à son identifiant, jamais à sa place dans la liste. Le refus nomme le lot ou la branche. L'identifiant de la mission ne change pas non plus. Le lot en cours peut être changé, jamais retiré ni déplacé. Les lots pas commencés peuvent être changés, réordonnés ou retirés ; un critère qui n'est alors plus dans aucun lot est nommé laissé dehors, ce que seul le décideur peut faire (BR-241, BR-286). Un lot ajouté vient après le lot en cours, ou en haut de la stack si tous sont terminés ; placé plus tôt, il fait refuser le recadrage. Ce qu'il faut changer dans un lot terminé va dans un nouveau lot : un lot terminé ne se rouvre jamais (BR-328). Un lot de correction n'est pas au cadre, et le recadrage n'y touche pas.
- **Exemples** :
  - BR-247.E1 (nominal) — Étant donné « m1 » au lot « L2 », quand le décideur ajoute « L4 » au cadre, alors le recadrage a lieu, et « L2 » reprend.
  - BR-247.E2 (échec) — Étant donné « m1 » au lot « L2 », quand le nouveau cadre ne porte plus « L2 », alors le recadrage est refusé, et nomme « L2 ».
  - BR-247.E3 (limite) — Étant donné « m1 » au lot « L2 », quand le nouveau cadre place un lot « L0 » avant lui, alors le recadrage est refusé, et dit que « L0 » ne peut venir qu'après « L2 ».
  - BR-247.E4 (échec) — Étant donné « L1 » terminé, et « m1 » au lot « L2 », quand le nouveau cadre change les critères de « L1 », alors le recadrage est refusé, et nomme « L1 ».
- **Source** : SRC-1 § 4.1 (point 3 : « il refuse un cadrage qui supprime le lot en cours : l'état pointerait sur un travail que personne n'a décrit »). *Proposition IA* : la branche, l'identifiant, et le lot fini retiré. *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 : un lot terminé ne change plus, le lot en cours peut changer, et l'ordre des lots est celui de la stack. *Révisée le 2026-12-27* : *Proposition IA* de l'analyste métier, lot R (2026-12-27), d'après BR-286 : le critère laissé dehors.
- **Justification** : la mission reprend là où elle en est. Un lot ou une branche disparus la feraient reprendre un travail que personne n'a décrit. Un lot terminé a déjà été jugé, et les suivants sont posés dessus.
- **Priorité** : Must — relâchée, la mission reprendrait un autre lot que le sien, ou laisserait ses commits derrière elle, en silence.
- **Cas d'utilisation** : UC-11

### BR-248 — Un recadrage ne rend ni tentative, ni volet, ni dépense

- **Statut** : Validé
- **Règle** : Quand une mission est recadrée, le système doit garder ses comptes tels qu'ils étaient.
- **Critère de conformité** : les comptes sont les tentatives du lot en cours, les volets de chaque lot et les lots de correction, avec leurs causes, les runs, les tokens et les heures de travail. Une borne ou un plafond relevé laisse ce qu'il ajoute, et rien de plus. Abaissé à ce qui est déjà dépensé, ou en dessous, il est atteint tout de suite. Le recadrage ne lève pas le problème majeur qui tient la mission : la reprise le fait, et dit ce qu'elle rend (UC-20). Les décisions déjà prises restent aussi, sauf ce que BR-249 rouvre.
- **Exemples** :
  - BR-248.E1 (nominal) — Étant donné « m1 » arrêtée à 10 heures de travail sur 10, quand le décideur porte la limite à 15 puis la reprend, alors le run suivant part, et « m1 » s'arrêtera à 15, pas à 25.
  - BR-248.E2 (limite) — Étant donné « L1 », qui a dépensé deux volets sur trois, quand « m1 » est recadrée, alors il en reste un à « L1 ».
  - BR-248.E3 (échec) — Étant donné « m1 » rendue sur un plafond, quand le décideur le relève sans la reprendre, alors aucun run n'est lancé.
- **Source** : BR-109 (« jamais par un compteur qu'un geste remet à zéro ») ; BR-99 (« Le décideur relève le plafond par un recadrage (UC-11), puis reprend la mission (UC-20) ») ; SRC-1 § 7 et § 4.5. *Proposition IA* : la même règle pour chaque compte. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.92) : les lots de correction ont leur borne ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après BR-109 et BR-334 : les volets se comptent par lot, et il n'y a plus de tours.
- **Justification** : les bornes tiennent sur toute la vie du lot, ou de la mission. Un geste qui les rendrait entières les viderait de leur sens.
- **Priorité** : Must — relâchée, chaque recadrage rendrait à la mission toute sa dépense, sans que le décideur l'ait voulu.
- **Cas d'utilisation** : UC-11, UC-20

### BR-249 — Ce qu'un recadrage remet en cause est jugé de nouveau

- **Statut** : Validé
- **Règle** : Quand un recadrage change ce contre quoi une étape juge, le système doit tenir cette étape pour due de nouveau.
- **Critère de conformité** : un changement de la spécification rend dus les contrôles du lot en cours, puis toute la fin de la fonctionnalité. Un changement des lots, de la forme, de la base ou du niveau d'exigence rend dues les étapes qui en dépendent. Un lot terminé le reste : ce qui devient dû sur lui se juge en haut de la stack, une fois tous les lots terminés, et un rouge ouvre un lot de correction (BR-332). Un contrôle que ces lots n'ont jamais eu, comme la mutation et la code review d'un ancien prototype, s'y joue une fois, avant l'agent QA. Un lot ajouté fait rejouer toute la fin de la fonctionnalité. Un seuil de mutation changé fait relire la mesure déjà prise ; un délai de campagne relevé doit une campagne (BR-148). Une politique réduite rouvre les décisions de nunki qu'elle ne couvre plus ; celles d'un humain tiennent. Ne remettent rien en cause : une limite, l'arbitre humain, le modèle, le compte. Une mission vérifiée dont une étape est due ne l'est plus, et n'est ni poussée ni fusionnée d'ici là (BR-158). Aucune preuve prise sur l'ancien cadre ne sert à une étape due.
- **Exemples** :
  - BR-249.E1 (nominal) — Étant donné « m1 » vérifiée, quand un recadrage lui ajoute le lot « L4 », alors elle n'est plus vérifiée, « L4 » se pose en haut de la stack, puis la fin de la fonctionnalité se rejoue en entier.
  - BR-249.E2 (limite) — Étant donné « m1 » vérifiée, quand un recadrage ne change que son arbitre humain, alors elle reste vérifiée.
  - BR-249.E3 (échec) — Étant donné « m1 » vérifiée au niveau standard, quand un recadrage la passe au niveau critique, alors elle n'est pas livrée avant que la contre-épreuve et le contrôle complet de la fonctionnalité aient conclu à ce niveau.
  - BR-249.E4 (limite) — Étant donné un constat `MEDIUM` levé par nunki, quand un recadrage ramène le niveau de gravité à `LOW`, alors ce constat retourne à l'agent arbitre.
  - BR-249.E5 (échec) — Étant donné « L1 » terminé, et un recadrage qui suit « AC-3 », changé depuis, quand l'agent QA trouve « AC-3 » non tenu, alors un lot de correction s'ouvre, et « L1 » n'est pas rouvert.
- **Source** : BO-7 ; BR-105, BR-107, BR-148 et BR-158 ; SRC-1 § 4.1 (la copie de preuve et ses caches : « une autre mission, ou la même recadrée, n'en relit rien »). *Proposition IA* de l'analyste métier, lot H1 (2026-12-22) : ce que chaque champ remet en cause. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91, Q2.92, Q2.93 d) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : un lot terminé ne se rouvre pas ; ce qu'il doit encore se juge en haut de la stack.
- **Justification** : un vert ne vaut que pour ce qu'il a jugé. Gardé sous un cadre plus exigeant, ce serait un vert creux (BO-7).
- **Priorité** : Must — relâchée, une mission serait livrée comme vérifiée sur un cadre contre lequel personne ne l'a jugée.
- **Cas d'utilisation** : UC-11

### BR-250 — Un recadrage ne change la spécification que sur la demande du décideur

- **Statut** : Validé
- **Règle** : Quand le décideur demande, en recadrant, que la mission suive la spécification changée, le système doit la lire au commit présent de la base que l'hôte a enregistrée, la valider et la figer.
- **Critère de conformité** : sans cette demande, la spécification figée reste, même si celle de la base a changé (BR-62). Avec elle, la nouvelle doit avoir franchi G2, et ce que la mission cite être « Validé », comme à un démarrage (BR-59, BR-313) ; sinon le recadrage est refusé, et l'ancienne reste. Elle n'est jamais lue dans l'arbre, ni dans un commit de la mission. Les différences montrées nomment les critères ajoutés, changés ou retirés, et les lots qui les citent. Un lot qui cite un critère retiré fait refuser. Le commit lu est gardé avec le cadre. Le fichier de services reste celui du commit d'où part la mission (BR-72).
- **Exemples** :
  - BR-250.E1 (nominal) — Étant donné « AC-3 » changé sur la base depuis le démarrage de « m1 », quand le décideur recadre « m1 » en le demandant, alors il lit que « AC-3 » change, puis « m1 » est jugée sur le nouveau « AC-3 ».
  - BR-250.E2 (limite) — Étant donné le même changement, quand le décideur ne recadre que le plafond, alors « m1 » reste jugée sur l'ancien « AC-3 ».
  - BR-250.E3 (échec) — Étant donné une spécification de la base qui n'a pas franchi G2, quand le décideur demande de la suivre, alors le recadrage est refusé, et « m1 » garde la sienne.
- **Source** : décideur, 2026-12-19, Q2.21 a (« La changer en cours de mission passe par un recadrage ») ; BR-62, BR-103 ; R-15. Décideur, 2026-12-22, Q2.58 a : le commit présent de la base que l'hôte a enregistrée, puisque celui d'où part la branche (BR-83) porte encore l'ancienne.
- **Justification** : la branche est partie d'un commit qui porte l'ancienne spécification. Il faut donc dire où la nouvelle se lit, et que ce n'est pas là où l'agent écrit.
- **Priorité** : Must — relâchée, une mission changerait de juge sans que le décideur l'ait demandé, ou suivrait une spécification que personne n'a validée.
- **Cas d'utilisation** : UC-11

### BR-286 — Un recadrage par l'arbitre humain ne touche ni la politique de risque, ni la livraison déclarée, ni le niveau d'exigence, ni les critères couverts

- **Statut** : Validé
- **Règle** : Si l'arbitre humain d'une mission, quand ce n'est pas le décideur, la recadre en changeant la politique de risque, la livraison déclarée ou le niveau d'exigence, ou en laissant un critère hors de tout lot, alors le système doit refuser le recadrage.
- **Critère de conformité** : la politique est le niveau de gravité et la limite des survivants acceptés tels quels (BR-236). Le refus est entier : aucun autre changement du même recadrage n'est figé, et il nomme ce que seul le décideur peut changer (BR-235). Le niveau d'exigence règle les contrôles de chaque lot et la mesure de mutation : l'abaisser lèverait un problème majeur sans le trancher ; laisser un critère dehors aussi (BR-241). L'arbitre humain ne recadre que pour lever le problème majeur qui tient la mission, comme relever un plafond ou un délai de campagne, ou changer les lots qui ne sont pas terminés ; hors de là, son recadrage est refusé. Son recadrage garde la livraison figée, même si celle du projet a été élargie depuis (BR-237). Suivre une spécification changée reste une demande du décideur (BR-250). Il lui reste à trancher lui-même le constat ou le survivant qui dépasse la politique (BR-171) : cela vaut pour ce point, et ne change aucune règle. Le système reconnaît le décideur à son nom déclaré (BR-289). Quand l'arbitre humain est le décideur, la règle ne retire rien.
- **Exemples** :
  - BR-286.E1 (nominal) — Étant donné « m1 », rendue à sa limite de 10 heures de travail, et « Lea » son arbitre humain, qui n'est pas le décideur, quand elle porte la limite à 15 et valide les différences montrées, alors le nouveau cadre est figé, signé « Lea ».
  - BR-286.E2 (échec) — Étant donné « m1 », rendue pour un constat `HIGH`, et « Lea » son arbitre humain, quand elle porte le niveau de gravité à `HIGH`, alors le recadrage est refusé, dit que seul le décideur change ce niveau, et le cadre figé ne change pas.
  - BR-286.E3 (limite) — Étant donné une livraison du projet élargie jusqu'à la fusion depuis le démarrage de « m1 », quand « Lea » relève son plafond, alors « m1 » garde la livraison de son cadre figé.
  - BR-286.E4 (échec) — Étant donné « m1 » au niveau critique, rendue pour un survivant, et « Lea » son arbitre humain, quand elle porte le niveau d'exigence à standard, alors le recadrage est refusé, dit que seul le décideur le change, et le cadre figé ne change pas.
  - BR-286.E5 (échec) — Étant donné « m1 », rendue au lot « L2 », et « Lea » son arbitre humain, quand elle retire « L3 », seul lot qui cite « AC-7 », alors le recadrage est refusé, et nomme « AC-7 ».
- **Source** : C-10 ; BR-235, BR-236 et BR-237 ; BR-171 et BR-181 (l'arbitre humain peut recadrer). *Proposition IA* de l'analyste métier, lot K (2026-12-22). *Révisée le 2026-12-22* : décideur, Q2.71 a (le niveau d'exigence est réservé au décideur), Q2.62 a ; *Proposition IA* de l'analyste métier, lot L (le nom déclaré du décideur). *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.88) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.93 a et BR-328 : plus de tours, et les lots non terminés. *Révisée le 2026-12-27* : *Proposition IA* de l'analyste métier, lot R (2026-12-27), d'après la relecture critique (S9) : un critère laissé dehors.
- **Justification** : la politique et la livraison disent ce que nunki peut faire au nom du décideur, et le niveau d'exigence ce qu'il prouve avant de le faire. Un autre qui les change déciderait en son nom.
- **Priorité** : Must — relâchée, nunki accepterait un risque, ou fusionnerait, sur une règle que le décideur n'a pas posée.
- **Cas d'utilisation** : UC-11, UC-20

### BR-251 — Une mission d'un plan part d'une base qui contient la fusion de ses dépendances

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Règle** : Tant que la base que porte la forge ne contient pas le commit fusionné de chaque dépendance d'une mission, le système ne doit pas la démarrer.
- **Critère de conformité** : le commit fusionné est celui que la forge a rendu (BR-197), par nunki ou par un humain, et non le commit jugé, que la méthode de fusion peut avoir réécrit. Une dépendance poussée, vérifiée ou en pull request ne suffit pas. La branche de la mission part de ce commit de la base, que le système lit sur la forge sans déplacer aucune branche du dépôt du décideur (C-11). Quand la forge ne répond pas, rien n'est tenu pour fusionné, et le système redemande (BR-199). Tant qu'un plan attend une fusion, le système la cherche sur la forge toutes les [seuil à fixer] (OD-48), même quand c'est un humain qui fusionne. Une dépendance fusionnée puis archivée compte toujours comme fusionnée : le plan garde son commit fusionné, et non son seul identifiant, qu'une autre mission peut reprendre (BR-63).
- **Exemples** :
  - BR-251.E1 (nominal) — Étant donné « m2 » qui dépend de « m1 », et la base de la forge qui contient le commit fusionné de « m1 », quand le plan avance, alors « m2 » démarre depuis cette base.
  - BR-251.E2 (échec) — Étant donné la pull request de « m1 » ouverte et non fusionnée, quand le plan avance, alors « m2 » ne démarre pas.
  - BR-251.E3 (limite) — Étant donné « m1 » fusionnée sur la forge, et la branche de base du dépôt du décideur restée en arrière, quand « m2 » démarre, alors elle part de la base de la forge, et la branche du dépôt n'a pas bougé.
  - BR-251.E4 (limite) — Étant donné « m2 » qui dépend de « m1 » et de « m0 », et « m1 » seule fusionnée, quand le plan avance, alors « m2 » attend encore.
- **Source** : *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : § 4.4 (« ses dépendances sont fusionnées ») ; décideur, 2026-12-22, Q2.57 a (OD-4) ; UC-29 (*Won't*) ; C-11. *Proposition IA* : le commit fusionné plutôt que le commit jugé. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après UC-24 : la dépendance archivée ; et le rythme, sans source.
- **Justification** : partie d'une base en retard, la mission referait ou contredirait le travail dont elle dépend, et ses portes seraient vertes sur un code qui n'existe plus.
- **Priorité** : Must — relâchée, une mission travaillerait sans ce dont elle dépend, et rien ne le montrerait avant la fusion.
- **Cas d'utilisation** : UC-13

### BR-252 — Deux missions d'un plan ne sont en vol ensemble que sur des modules distincts

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Règle** : Tant qu'une mission en vol d'un plan prévoit de toucher un module, le système ne doit démarrer aucune autre mission du plan qui le prévoit aussi.
- **Critère de conformité** : un module est un répertoire, et deux modules se recouvrent quand l'un contient l'autre. Une mission est en vol de son démarrage à sa fusion, ou à son arrêt au sens de BR-253 : arrêtée, elle ne fait attendre que celles qui en dépendent. Une livraison finie avant la fusion n'est pas un tel arrêt : la mission garde ses modules jusqu'à ce que sa pull request soit fusionnée ou fermée (BR-307), même si elle est archivée entre-temps ; archivée sans avoir été poussée, elle les rend (BR-265). Reprise, elle est de nouveau en vol, et ne retire rien aux missions parties entre-temps. Entre plusieurs missions prêtes, l'ordre du plan décide. Si le décideur a déclaré avec le plan un nombre de missions en vol, le système ne le dépasse pas ; sans lui, seuls les dépendances et les modules bornent, tant qu'OD-48 ne fixe pas de nombre par défaut. Les modules ne sont pas une porte : un codeur qui en sort n'est pas refusé, et le conflit éventuel suit BR-206.
- **Exemples** :
  - BR-252.E1 (nominal) — Étant donné « m1 » sur « billing » et « m2 » sur « search », sans dépendance, quand le décideur valide le plan, alors les deux démarrent.
  - BR-252.E2 (échec) — Étant donné « m1 » en vol sur « billing », et « m3 » sur « billing/export », quand le plan avance, alors « m3 » ne démarre pas tant que « m1 » est en vol.
  - BR-252.E3 (limite) — Étant donné un plan limité à une mission en vol, et « m1 » en vol, quand « m2 » est prête, alors « m2 » attend.
  - BR-252.E4 (limite) — Étant donné « m1 », sur « billing », dont la livraison s'est arrêtée à la pull request, encore ouverte, quand « m3 », sur « billing/export », est prête, alors « m3 » attend que cette pull request soit fusionnée ou fermée.
- **Source** : *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : « En bref » 9 et § 4.5 (« Deux missions partent en même temps seulement si leurs modules déclarés ne se recouvrent pas » ; « Les modules sont des répertoires, pas des fichiers » ; « Ils ne sont pas une porte »). *Proposition IA* : le nombre facultatif, puisque le nombre de slots ne borne plus rien (Q2.7 a). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : les modules d'une mission arrêtée à la pull request.
- **Justification** : deux missions sur le même code finissent en conflit, et chaque conflit coûte un volet et une vérification entière (BR-206).
- **Priorité** : Should — relâchée, des missions entrent en conflit, et le codeur fusionne la base : coûteux, mais visible.
- **Cas d'utilisation** : UC-13

### BR-310 — Un plan mis de côté laisse leurs modules à ses missions en vol

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Règle** : Tant qu'une mission en vol d'un plan mis de côté prévoit de toucher un module, le système ne doit démarrer aucune mission d'un autre plan qui le prévoit aussi.
- **Critère de conformité** : en vol a le sens de BR-252. La mission garde ses modules jusqu'à ce qu'elle soit fusionnée ou abandonnée, ou sa pull request fermée ; arrêtée autrement, elle suit BR-252, comme dans son plan. Au démarrage d'une mission d'un plan, le système garde ses modules dans l'état de cette mission : il n'a pas à relire l'état abîmé du plan. Le suivi du nouveau plan dit quelle mission fait attendre.
- **Exemples** :
  - BR-310.E1 (nominal) — Étant donné « m1 », en vol sur « billing », d'un plan mis de côté, et un nouveau plan validé où « m5 » est sur « billing/export », quand ce plan avance, alors « m5 » ne démarre pas.
  - BR-310.E2 (limite) — Étant donné cette même « m1 », quand elle est abandonnée, alors « m5 » démarre.
  - BR-310.E3 (limite) — Étant donné ce nouveau plan, et « m6 » sur « search », qu'aucune mission en vol ne prévoit, quand il avance, alors « m6 » démarre.
- **Source** : *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique, d'après BR-252, BR-254 et BR-295 ; décideur, 2026-12-22, Q2.60 a.
- **Justification** : les missions en vol continuent quand leur plan est mis de côté. Leur code entrerait en conflit avec celui du nouveau plan.
- **Priorité** : Should — relâchée, deux missions sur le même code finiraient en conflit : coûteux, mais visible (BR-206).
- **Cas d'utilisation** : UC-13

### BR-253 — Une mission arrêtée ne fait attendre que celles qui en dépendent

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Règle** : Quand une mission d'un plan s'arrête sans être fusionnée, le système ne doit faire attendre que les missions qui en dépendent, directement ou non.
- **Critère de conformité** : un arrêt est un problème majeur, une retenue, un abandon, une pull request fermée sans fusion, ou un démarrage refusé. Une livraison finie avant la fusion n'en est pas un : celles qui en dépendent attendent sa fusion (BR-251), et celles qui touchent ses modules aussi (BR-252). Les autres missions du plan démarrent, avancent et fusionnent comme avant. Une mission qui attend ainsi n'est pas retenue, au sens de BR-119 : elle n'est pas démarrée, ne dépense rien, et le suivi dit de quelle mission elle dépend. Une fois la mission arrêtée reprise et fusionnée, celles qui en dépendent partent seules. Seul l'arrêt d'origine est notifié (BR-209), et le message dit combien de missions l'attendent.
- **Exemples** :
  - BR-253.E1 (nominal) — Étant donné « m2 » qui dépend de « m1 », et « m3 » qui n'en dépend pas, quand « m1 » s'arrête sur un problème majeur, alors « m2 » attend, et « m3 » continue jusqu'à sa fusion.
  - BR-253.E2 (limite) — Étant donné « m4 » qui dépend de « m2 », quand « m1 » s'arrête, alors « m4 » attend aussi, et une seule notification est partie.
  - BR-253.E3 (échec) — Étant donné « m1 » abandonnée, quand le plan avance, alors « m2 » ne démarre pas, et le suivi dit qu'elle dépend d'une mission abandonnée.
- **Source** : *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : § 4.4 (« Un arrêt bloque les missions qui dépendent de la mission arrêtée, jamais les autres ») ; Q2.34 ; BO-1. *Proposition IA* : la liste des arrêts, et une seule notification. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : « attendre » plutôt que « retenir », et la livraison finie avant la fusion.
- **Justification** : le décideur est absent. Un arrêt ne doit lui coûter que ce qui en dépend vraiment.
- **Priorité** : Should — relâchée, un seul arrêt fige tout le plan : coûteux, mais visible.
- **Cas d'utilisation** : UC-13

### BR-254 — Un plan validé avance seul, et ne démarre chaque mission qu'une fois

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Règle** : Tant qu'un plan validé a une mission à démarrer, le système doit le faire avancer sans session HQ ni geste du décideur.
- **Critère de conformité** : l'état du plan est enregistré à chaque démarrage et à chaque fusion lue. Après une session HQ perdue, une veille ou un redémarrage, le système le reprend seul de cet état, comme le moniteur d'une mission (BR-118, BR-225). Un démarrage interrompu reprend sans second slot ni second codeur (BR-86, BR-70). Une mission que le décideur a démarrée lui-même entre-temps est tenue pour démarrée. Un plan dont l'état ne se lit pas ne démarre rien : c'est un problème majeur, notifié au décideur (BR-180, BR-209). nunki ne refait pas cet état en le devinant ; le décideur le met de côté, puis valide un nouveau plan (BR-295) ; les missions en vol gardent leurs modules (BR-310). Un état qui se lit de nouveau remet le plan en route. Son budget ou son plafond d'heures atteint l'arrête (BR-315). Un plan que le décideur a retenu ne démarre plus rien jusqu'à ce qu'il le reprenne.
- **Exemples** :
  - BR-254.E1 (nominal) — Étant donné « m1 » fusionnée la nuit, la session HQ fermée, quand le système le lit, alors « m2 » démarre sans que personne ait rien fait.
  - BR-254.E2 (limite) — Étant donné la machine qui redémarre pendant le démarrage de « m2 », quand le plan reprend, alors « m2 » n'a qu'un slot et qu'un premier run.
  - BR-254.E3 (échec) — Étant donné un état du plan qui ne se lit pas, quand le plan devrait avancer, alors aucune mission ne démarre, et le décideur en est prévenu.
- **Source** : *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : § 4.4 (« Un processus de suivi par plan tient ce lancement » ; « la session HQ peut mourir ») ; Q2.34 ; BR-70, BR-86, BR-118. *Proposition IA* : l'état illisible, et la mission démarrée à la main. *Révisée le 2026-12-22* (décideur, Q2.60 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la suite d'un état du plan illisible.
- **Justification** : le plan vaut par les heures où le décideur n'est pas là. Un plan qui s'endort avec sa session n'apporte rien à BO-1.
- **Priorité** : Should — relâchée, le plan s'arrête et le décideur le relance ; un second démarrage reste refusé par BR-70.
- **Cas d'utilisation** : UC-13

### BR-315 — Un budget ou un plafond d'heures propre au plan arrête ses démarrages

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Règle** : Si le budget de tokens ou le plafond d'heures de travail d'un plan est atteint, alors le système doit arrêter le plan sur un problème majeur avant le démarrage suivant.
- **Critère de conformité** : les deux sont facultatifs et sans valeur par défaut, car chaque mission a toujours ses propres limites (BR-67) ; le décideur les déclare avec le plan, et les valide avec lui (BR-244). Ils comptent les tokens et les heures de travail de toutes les missions du plan, comme BR-67 les compte pour une mission. Ils se vérifient avant chaque démarrage d'une mission du plan. L'un des deux atteint, aucune mission ne démarre plus. Celles en vol continuent, chacune sous ses propres limites : le plan peut donc dépasser le sien de ce qu'elles consomment encore. Le problème majeur revient au décideur : il relève le plafond en validant ce seul changement (BR-244), et le plan repart seul. Il en est prévenu (BR-209), et le message dit les missions qui ne sont pas parties. Un plan qui n'a plus rien à démarrer n'est pas arrêté.
- **Exemples** :
  - BR-315.E1 (nominal) — Étant donné un plan plafonné à 40 heures, dont les missions en ont pris 25, quand « m3 » est prête, alors elle démarre.
  - BR-315.E2 (limite) — Étant donné ce plan à 40 heures passées, « m2 » en vol et « m3 » prête, quand « m3 » devrait démarrer, alors elle ne démarre pas, c'est un problème majeur qui revient au décideur, et « m2 » continue.
  - BR-315.E4 (limite) — Étant donné un plan dont le budget de tokens est dépensé, et ses heures non, quand « m3 » est prête, alors elle ne démarre pas, et c'est un problème majeur qui nomme le budget.
  - BR-315.E3 (limite) — Étant donné un plan sans budget ni plafond d'heures, quand « m3 » est prête, alors aucune dépense ne l'empêche de démarrer.
- **Source** : OD-12 a (décideur, 2026-12-22, Q2.73 a) (« un `max_work_hours` de plan, vérifié avant chaque lancement »). *Proposition IA* de l'analyste métier, lot N (2026-12-22) : « lancement » lu comme le démarrage d'une mission du plan, et la suite des missions en vol. *Révisée le 2026-12-22* (décideur, Q2.70) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : le budget du plan, à côté de ses heures.
- **Justification** : les limites de chaque mission bornent mal leur somme. Un plan qui tourne la nuit dépense sans que personne regarde.
- **Priorité** : Should — relâchée, un plan dépense plus que le décideur ne le voulait ; le suivi le montre, mais tard.
- **Cas d'utilisation** : UC-9, UC-13

### BR-255 — Une mission d'un plan ne démarre que sur ce que le décideur a validé avec le plan

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Règle** : Si le cadre ou la spécification d'une mission d'un plan diffère de ce que la validation du plan a couvert, alors le système ne doit pas la démarrer.
- **Critère de conformité** : au démarrage, la spécification est lue au commit d'où part la branche (BR-83), et son contenu est comparé à celui que le plan a validé. Un commit nouveau n'est pas une différence : la base avance à chaque fusion. Ne comptent que les critères de la mission, et les cas et les règles qu'ils vérifient. Les services suivent leur propre règle : leur rendu doit être approuvé, que ce soit avant ou après la validation du plan (BR-75, BR-76). Une différence, ou un rendu non approuvé, arrête cette mission, comme en BR-253 ; le décideur en est prévenu, et valide ce qui a changé (BR-244), ou approuve le rendu (UC-12). Le plan démarre alors la mission seul (BR-284). Les autres contrôles du démarrage se font tous (UC-10). Un refus que nunki sait lever n'arrête rien : il reconstruit l'environnement (BR-223), ou attend une fenêtre (BR-98), ou un moteur de conteneurs muet, sous le plafond de BR-283.
- **Exemples** :
  - BR-255.E1 (nominal) — Étant donné un plan validé, et « m1 » fusionnée sans que la spécification ait changé, quand « m2 » démarre, alors son cadre est celui du plan, et personne n'est attendu.
  - BR-255.E2 (échec) — Étant donné « AC-7 », que cite « m2 », changé sur la base depuis la validation du plan, quand « m2 » devrait démarrer, alors elle ne démarre pas, et le décideur est prévenu que « AC-7 » a changé.
  - BR-255.E3 (limite) — Étant donné un critère qu'aucun lot de « m2 » ne cite, changé sur la base, quand « m2 » devrait démarrer, alors elle démarre.
- **Source** : C-10 ; BR-68, BR-75 et BR-83 ; décideur, 2026-12-22, Q2.56 a (OD-37). *Proposition IA* de l'analyste métier, lot H1 (2026-12-22) : comparer le contenu, et la seule part de la spécification que la mission cite. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : la suite d'un refus, et le moteur muet.
- **Justification** : personne ne relit le cadre au moment où la mission part. Mais refuser sur chaque commit de la base rappellerait le décideur à chaque fusion, contre Q2.34.
- **Priorité** : Must — relâchée, une mission partirait sur des critères que le décideur n'a pas validés, sans que rien ne le montre.
- **Cas d'utilisation** : UC-13

### BR-284 — Un démarrage refusé dans un plan repart seul, une fois sa cause levée

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Règle** : Quand la cause qui a fait refuser le démarrage d'une mission d'un plan est levée, le système doit démarrer cette mission sans autre geste.
- **Critère de conformité** : la cause est levée quand le contrôle qui refusait passe : le décideur a validé ce qui a changé (BR-244), approuvé le rendu (BR-77), ou réparé ce qui manquait. Lever la cause suffit : personne n'a à redemander le démarrage. Le système refait alors tous les contrôles du démarrage, au plus tard [seuil à fixer] (OD-48) après. Tant que la même cause dure, rien n'est démarré, et l'arrêt n'est notifié qu'une fois (BR-216). Une autre cause qui refuse est un autre arrêt, notifié à son tour. Les dépendances et les modules valent comme pour tout démarrage (BR-251, BR-252). Un plan retenu ne démarre rien avant sa reprise (BR-254).
- **Exemples** :
  - BR-284.E1 (nominal) — Étant donné « m2 », que le plan n'a pas démarrée parce que le rendu de ses services n'est pas approuvé, quand le décideur l'approuve, alors « m2 » démarre sans autre geste.
  - BR-284.E2 (échec) — Étant donné le même refus, dont la cause dure, quand le plan regarde de nouveau, alors « m2 » n'est pas démarrée, et aucune seconde notification ne part.
  - BR-284.E3 (limite) — Étant donné cette cause levée, puis un compte désigné qui ne peut pas servir, quand le plan veut démarrer « m2 », alors le démarrage est refusé pour cette autre cause, et elle est notifiée.
- **Source** : BR-254 (le plan avance sans geste) ; BR-216 ; décideur, 2026-12-21, Q2.34. *Proposition IA* de l'analyste métier, lot K (2026-12-22). Le délai n'a pas de source : [seuil à fixer] (OD-48).
- **Justification** : le geste qui lève la cause dit déjà que le décideur veut la mission. Lui en demander un second la laisserait attendre sans qu'il le sache.
- **Priorité** : Should — relâchée, la mission attend un second geste, et le suivi la montre non démarrée : coûteux, mais visible.
- **Cas d'utilisation** : UC-13

### BR-291 — L'arbitre humain que nomme un cadre a accès au HQ

- **Statut** : Validé
- **Règle** : Si le système n'établit pas que l'arbitre humain nommé dans un cadre a accès au HQ du projet, alors il doit refuser la validation de ce cadre.
- **Critère de conformité** : avoir accès au HQ veut dire pouvoir y lire la remise d'une mission et y faire ses gestes (IR-14). Le décideur tient le HQ : quand il est l'arbitre humain, rien n'est à vérifier. Le système vérifie dès le cadrage, et le cadre montré dit le résultat : accès établi, absent ou non établi. Il vérifie de nouveau quand le cadre est validé : au démarrage et au recadrage. Un accès absent et un accès que le système n'a pas pu établir font refuser tous les deux, chacun avec sa propre raison. Le refus nomme la personne, et les deux remèdes : lui donner l'accès, ou nommer un autre arbitre humain. Rien n'est figé, et une mission non démarrée le reste. Un accès perdu pendant la mission n'arrête rien : le décideur, ou tout humain nommé, peut trancher (BR-171), et le décideur peut nommer un autre arbitre humain en recadrant. Le moyen de donner et de vérifier l'accès relève des phases suivantes.
- **Exemples** :
  - BR-291.E1 (nominal) — Étant donné « Lea », qui a accès au HQ du projet, quand le décideur la nomme arbitre humain de « m1 » et valide le cadre, alors « m1 » démarre, et son arbitre humain est « Lea ».
  - BR-291.E2 (échec) — Étant donné « Lea », qui n'a pas accès au HQ, quand le décideur valide le cadre de « m1 » qui la nomme, alors la validation est refusée, nomme « Lea » et les deux remèdes, et « m1 » reste non démarrée.
  - BR-291.E3 (limite) — Étant donné un système qui ne peut pas établir si « Lea » a accès au HQ, quand le décideur valide ce cadre, alors la validation est refusée, et dit que l'accès n'est pas établi, jamais qu'il est absent.
- **Source** : décideur, 2026-12-22, Q2.53 a (« il doit avoir accès au HQ, et le cadrage le vérifie »). *Proposition IA* de l'analyste métier, lot L (2026-12-22) : l'accès non établi, la seconde vérification à la validation, et l'accès perdu ensuite. *Révisée le 2026-12-23* (décideur, Q2.94 a) : plus de plan à valider.
- **Justification** : le message de notification ne porte aucun détail (BR-212), et y répondre n'est pas un geste (BR-219). Sans accès au HQ, l'arbitre humain ne pourrait ni lire le problème, ni le trancher.
- **Priorité** : Must — relâchée, un problème majeur attendrait quelqu'un qui ne peut rien en faire : une attente silencieuse (BO-1).
- **Cas d'utilisation** : UC-10, UC-11

### BR-294 — Un état de mission illisible est un problème majeur

- **Statut** : Validé
- **Règle** : Si l'état d'une mission démarrée et non archivée ne se lit pas, alors le système doit la tenir pour rendue sur un problème majeur, sans rien reconstruire de cet état.
- **Critère de conformité** : c'est le quatrième cas de BR-180. Rien n'est lancé, poussé ni fusionné. Le système ne déduit l'état ni des commits, ni du fichier de suivi, ni de la forge, et n'écrit rien dans l'état abîmé. Le cadre figé ne se lit pas non plus : c'est donc le décideur qui est attendu, par son nom déclaré (BR-289). La remise ne peut pas s'écrire dans cet état : elle est gardée à part, au HQ. Elle nomme l'état, la raison, et les deux suites : le réparer hors de nunki, ou le mettre de côté (BR-295). L'arrêt est notifié une fois (BR-209, BR-215). Si l'état se lit de nouveau, la mission reste rendue, et la reprise la relance (BR-257, BR-259). Un état qui se lit mais ne s'écrit pas est une panne du même cas ; il ne se met pas de côté, puisque rien n'en est perdu.
- **Exemples** :
  - BR-294.E1 (nominal) — Étant donné l'état de « m1 » qui ne se lit plus, quand la vérification le relit, alors « m1 » est rendue sur un problème majeur, le décideur est attendu, et une notification part.
  - BR-294.E2 (échec) — Étant donné cet état illisible, et les commits de « m1 » qui se lisent, quand la vérification repasse, alors aucun état n'est refait d'après eux, et aucun run ne part.
  - BR-294.E3 (limite) — Étant donné cet état réparé hors de nunki, et qui se lit de nouveau, quand « m1 » est reprise, alors elle repart où son état la dit.
- **Source** : décideur, 2026-12-22, Q2.60 a (« problème majeur » ; rejetée : nunki « reconstruit seul depuis les commits et le suivi, et peut se tromper sur ce qui était jugé »). *Proposition IA* de l'analyste métier, lot L (2026-12-22) : le décideur attendu, la remise gardée à part, et l'état qui se lit de nouveau.
- **Justification** : un état deviné dirait jugé ce qui ne l'a pas été. Et sans arrêt déclaré, la mission resterait bloquée sans que rien ne l'en sorte.
- **Priorité** : Must — relâchée, nunki livrerait sur des verdicts devinés, ou la mission attendrait sans issue.
- **Cas d'utilisation** : UC-14, UC-15, UC-16, UC-20

### BR-295 — Un état illisible ne se met de côté que par le décideur, une fois la perte montrée

- **Statut** : Validé
- **Règle** : Le système ne doit mettre de côté l'état illisible d'une mission que sur l'ordre du décideur, après lui avoir montré ce qui serait perdu.
- **Critère de conformité** : le système montre ce qui ne se lit plus : le cadre figé, les lots terminés, les verdicts, les décisions, les comptes et le commit poussé. Il montre aussi ce qui reste : le dossier, le slot, les branches et leurs commits, et ce que la forge en dit. Ce qu'il ne peut pas savoir est dit inconnu. Comme en BR-228, l'ordre ne couvre que ce qui a été montré : si l'état abîmé a changé depuis, le geste est refusé, et la perte montrée de nouveau. Un état qui se lit ne se met jamais de côté. L'état abîmé est gardé tel quel, avec le compte rendu de la mission, et jamais détruit. Le journal du projet garde qui l'a mis de côté, et quand. Ni le slot, ni les branches, ni les pull requests ne changent. La mission est alors dite « état mis de côté », jamais « pas démarrée » : elle ne se démarre pas, ne se reprend pas et ne se livre pas. Il ne reste qu'à l'abandonner (BR-266), puis à l'archiver (BR-265) ; une nouvelle mission refait le travail. Si la forge la dit déjà fusionnée, elle est tenue pour fusionnée (BR-197), et s'archive sans abandon. Interrompu, le geste est fait en entier ou pas du tout.
- **Exemples** :
  - BR-295.E1 (nominal) — Étant donné l'état illisible de « m1 », et la perte montrée au décideur, quand il le met de côté, alors l'état abîmé est gardé, et « m1 » peut être abandonnée, puis archivée.
  - BR-295.E2 (échec) — Étant donné l'état illisible de « m1 », dont la perte n'a pas été montrée, quand le décideur le met de côté, alors rien ne change, et le système montre la perte.
  - BR-295.E3 (limite) — Étant donné l'état de « m1 » mis de côté, quand le décideur la démarre, alors le démarrage est refusé, et dit que son état a été mis de côté.
- **Source** : décideur, 2026-12-22, Q2.60 a (« un geste du décideur met cet état de côté, après avoir vu ce qui serait perdu, et la mission peut être abandonnée puis refaite » ; « même trou pour un plan »). Par analogie, BR-228. *Proposition IA* de l'analyste métier, lot L (2026-12-22) : l'état dit « mis de côté », et les missions en cours d'un plan. *Révisée le 2026-12-23* (décideur, Q2.94 a) : seul reste l'état d'une mission, et l'exemple E4 est retiré.
- **Justification** : le décideur accepte de perdre ce qu'il a lu. Si la mission passait ensuite pour non démarrée, elle repartirait sur une branche déjà travaillée, sans que rien le dise.
- **Priorité** : Must — relâchée, des verdicts et des décisions disparaîtraient sans que le décideur l'ait accepté : irrattrapable.
- **Cas d'utilisation** : UC-20, UC-24

### Exigences d'interaction

### IR-11 — Savoir, avant de valider le cadre, ce qui fera revenir la mission

- **Statut** : Validé
- **Exigence** : Quand il s'apprête à valider un cadre, le décideur doit pouvoir savoir ce que nunki tranchera seul pour cette mission, jusqu'où il la livrera, et ce qui l'arrêtera pour l'appeler.
- **Critère de conformité** : le décideur lit, pour cette mission et avec leurs valeurs : le niveau de gravité jusqu'auquel nunki lève un constat, la limite des survivants acceptés tels quels, ce que nunki tranche sans règle déclarée, comme une équivalence, les trois limites et d'où vient chaque valeur (BR-67), le découpage en lots et les critères laissés dehors (BR-241), les bornes des volets par lot et des lots de correction, le coût d'un lot au-delà duquel son travail est jugé (BR-317), et le point où la livraison s'arrêtera, avec sa raison. Une règle non déclarée est dite non déclarée, avec sa conséquence. Il sait qui sera appelé, et par quel canal. Il lit ces points comme le système les a compris, et non comme le dossier les écrit. Il peut les lire sans démarrer la mission.
- **Exemples** :
  - IR-11.E1 (nominal) — Étant donné un projet qui déclare le niveau `MEDIUM` et une livraison jusqu'à la fusion, quand le décideur relit le cadre de « m1 », alors il sait qu'un constat `HIGH` jugé acceptable l'appellera, et que, sans problème majeur, « m1 » sera fusionnée sans lui.
  - IR-11.E2 (limite) — Étant donné un projet sans limite déclarée pour les survivants acceptés tels quels, quand le décideur relit le cadre, alors il lit que le premier survivant jugé acceptable tel quel arrêtera la mission.
  - IR-11.E3 (limite) — Étant donné une livraison déclarée jusqu'à la fusion, et « m1 » cadrée en prototype, quand le décideur relit le cadre, alors il lit que « m1 » s'arrêtera à la pull request, et pourquoi.
- **Source** : décideur, 2026-12-21, Q2.34 (« Je ne dois intervenir qu'au tout début ») ; 2026-12-22, Q2.35 a, Q2.37 a, Q2.38 a, Q2.40 a, Q2.45 a, Q2.47 a. S'appuie sur BR-64, BR-67, BR-68, BR-85, BR-174, BR-180, BR-182, BR-187, BR-190 et BR-208. *Proposition IA* : ces points lus ensemble, avant la validation. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.84, Q2.86, Q2.92) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : les lots, leurs bornes, et le signal de coût.
- **Justification** : le cadrage est le dernier moment où le décideur agit. Ces règles viennent de la configuration du projet, du cadre et de la forge ; rien ne les réunit pour une mission. Il découvrirait une règle manquante par un arrêt, la nuit.
- **Priorité** : Must — relâchée, le décideur valide sans le savoir ce que nunki acceptera et fusionnera en son nom : une perte de contrôle silencieuse.
- **Cas d'utilisation** : UC-6, UC-9, UC-10, UC-11, UC-18, UC-19, UC-23

### IR-12 — Voir ce qui a changé depuis le dernier rendu approuvé

- **Statut** : Validé
- **Exigence** : Quand un rendu des services n'est plus celui qu'il avait approuvé, le décideur doit pouvoir savoir ce qui a changé, sans comparer lui-même deux textes.
- **Critère de conformité** : le système dit chaque différence entre le rendu actuel et l'approuvé qu'il prend pour comparaison, et nomme celui-ci : qui l'a approuvé, et quand. Le rendu entier reste lisible. S'il n'y a aucun rendu approuvé à comparer, il le dit. Une approbation retirée est dite retirée. Le décideur sait que son approbation porte sur le rendu entier, et non sur la différence.
- **Exemples** :
  - IR-12.E1 (nominal) — Étant donné un rendu approuvé de quatre services, et un fichier où la version de « db » a changé, quand le décideur demande à voir les services, alors il lit que seul « db » a changé, et en quoi.
  - IR-12.E2 (limite) — Étant donné un projet dont aucun rendu n'a été approuvé, quand le décideur demande à voir les services, alors il lit qu'il n'y a rien à comparer, et que tout est à lire.
  - IR-12.E3 (échec) — Étant donné des approbations gardées qui ne se lisent pas, quand le décideur demande à voir les services, alors il lit que la comparaison est impossible, et pourquoi, jamais que rien n'a changé.
- **Source** : UC-12 (4a, 5a, 6a, 8a). S'appuie sur BR-74, BR-77, BR-79 et BR-87 : le rendu approuvé est gardé, donc comparable. *Proposition IA*.
- **Justification** : une empreinte dit qu'un rendu a changé, pas ce qui a changé. Un long texte presque identique s'approuve sans être relu, et la garde ne garde plus rien.
- **Priorité** : Must — relâchée, un service que personne n'a remarqué est approuvé avec le reste : l'erreur est silencieuse.
- **Cas d'utilisation** : UC-12

### IR-13 — Repérer, parmi plusieurs missions, celles qui attendent quelqu'un

- **Statut** : Validé
- **Exigence** : Quand il le demande, l'utilisateur doit pouvoir repérer d'une lecture les missions qui attendent un humain, et ne pas les confondre avec les autres.
- **Critère de conformité** : ces situations se distinguent dès la vue d'ensemble : la mission n'est pas démarrée ; elle travaille ; elle attend, et repartira seule ; elle attend un humain, nommé, qu'elle lui soit rendue ou qu'un humain l'ait retenue ou gelée ; rien ne la fait avancer, faute de moniteur ; elle est finie ; son état est inconnu, et elle attend alors le décideur (BR-294). Pour celles qui travaillent, l'utilisateur sait quel lot est en cours, sur combien. Pour celles qui attendent un humain, il sait depuis quand. Pour un état inconnu, il sait ce qui n'a pas répondu, et le dernier état connu avec sa date, dit comme passé. Aucune mission n'est absente de la vue sans que ce soit dit. De la vue d'ensemble, il peut aller au détail d'une mission.
- **Exemples** :
  - IR-13.E1 (nominal) — Étant donné six missions, dont une rendue sur un problème majeur et une qui attend la remise à zéro d'une fenêtre du compte, quand le décideur revient le matin, alors il sait que la première l'attend, depuis quand, et que la seconde repartira sans lui.
  - IR-13.E2 (limite) — Étant donné « m1 » en livraison, qui attend un check de la forge, quand la session HQ demande la vue d'ensemble, alors « m1 » n'y est dite ni finie, ni en attente d'un humain.
  - IR-13.E3 (échec) — Étant donné l'état de « m2 » qui ne se lit pas, quand la session HQ demande la vue d'ensemble, alors « m2 » y figure, dite inconnue, avec le décideur attendu, et les autres missions restent lisibles.
- **Source** : UC-15 (étape 6 ; 1a, 2b, 2c, 5a) ; décideur, 2026-12-21, Q2.34 ; `01-scoping.md`, « Contexte d'usage » (SH-1 souvent absent, SH-2 perd son contexte). S'appuie sur BR-19, BR-121, BR-123, BR-124, BR-179 et BR-222, écrites pour une mission à la fois. *Proposition IA* : la vue de plusieurs missions, l'ancienneté de l'attente et le dernier état connu. *Révisée le 2026-12-22* (décideur, Q2.60 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : l'état illisible attend le décideur. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : le lot en cours dans la vue d'ensemble.
- **Justification** : le décideur mène plusieurs missions et n'en regarde aucune travailler. À son retour, sa première question est laquelle a besoin de lui ; ouvrir chacune pour le savoir, c'est surveiller.
- **Priorité** : Must — relâchée, une mission qui attend passe pour une mission qui travaille : une attente silencieuse (BO-1).
- **Cas d'utilisation** : UC-14, UC-15, UC-23, UC-24

### IR-14 — Avoir en un seul endroit tout ce qu'il faut pour trancher un problème majeur

- **Statut** : Validé
- **Exigence** : Quand une mission lui est rendue sur un problème majeur, l'arbitre humain doit pouvoir décider à partir d'une seule lecture, sans avoir suivi la mission.
- **Critère de conformité** : cette lecture dit ce qui est demandé, et en quoi la règle déclarée ne suffisait pas, avec la valeur de la règle et celle du cas. Elle donne chaque point à trancher avec ce qui permet d'en juger : pour un survivant, son endroit et sa mutation ; pour un constat, son texte entier et sa sévérité ; l'avis de l'agent arbitre et sa raison ; ce qui a été tenté, et ce qu'en a dit chaque essai ; où en est la stack, avec les volets du lot en cours et les lots de correction dépensés sur leurs bornes (BR-337) ; et, quand une limite a arrêté la mission, l'évaluation de ce qui est fait, de ce qui manque et de ce qui est conseillé (BR-322). Elle dit la suite de chaque geste possible : ce qu'il coûte, ce qu'il laisse, et s'il se reprend. Un élément qui ne se lit pas y est dit manquant. Elle reste disponible, sans limite de durée, tant que la mission attend. L'arbitre humain l'ouvre au HQ, où il a accès (BR-291).
- **Exemples** :
  - IR-14.E1 (nominal) — Étant donné le niveau `MEDIUM` déclaré, et un constat `HIGH` jugé acceptable par l'agent arbitre, quand l'arbitre humain ouvre « m1 » trois jours après, alors il lit le constat entier, l'avis et sa raison, le niveau dépassé, et ce que ferait chacun de ses gestes.
  - IR-14.E2 (limite) — Étant donné la borne des volets du lot « L2 » atteinte après plusieurs causes différentes, quand l'arbitre humain ouvre « m1 », alors il lit toutes les causes dans leur ordre, et ce que chaque volet a changé.
  - IR-14.E3 (échec) — Étant donné une panne que nunki ne sait pas lever, quand l'arbitre humain ouvre « m1 », alors il lit ce qui est en panne et comment le réparer, et que la mission elle-même n'est pas en cause.
- **Source** : décideur, 2026-12-21, Q2.34 ; 2026-12-22, Q2.37 a ; `01-scoping.md`, « Contexte d'usage » (SH-4 tranche « sans suivre la mission au jour le jour », *proposition IA*). S'appuie sur BR-109, BR-121, BR-177, BR-180 et BR-181. *Proposition IA* : la suite de chaque geste, et la règle face au cas. *Révisée le 2026-12-22* (décideur, Q2.53 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : où l'arbitre humain lit la remise. *Révisée le 2026-12-22* (décideur, Q2.70, Q2.75) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : l'évaluation jointe à la remise. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91, Q2.92) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la stack et ses bornes dans la remise.
- **Justification** : la remise nomme le cas, sa cause, ce qui a été tenté et les gestes (BR-181). Pour juger, il faut aussi les pièces, et savoir ce que chaque geste entraîne. Sinon l'arbitre humain refait l'enquête, ou suit l'avis sans le lire.
- **Priorité** : Must — relâchée, un risque est accepté sans être compris, sur le seul point que nunki réserve à un humain : l'erreur est silencieuse.
- **Cas d'utilisation** : UC-12, UC-14, UC-16, UC-18, UC-19, UC-20, UC-23, UC-28

### IR-15 — Savoir, d'un message, s'il faut agir et où

- **Statut** : Validé
- **Exigence** : Quand il reçoit un message loin de sa machine, l'humain attendu, décideur ou arbitre humain, doit pouvoir savoir s'il a un geste à faire, et où le faire.
- **Critère de conformité** : les premiers mots suffisent à savoir quel projet, quelle mission, et quelle sorte d'arrêt : un problème majeur ne s'y confond pas avec la fin attendue d'une livraison. Le message dit où se fait le geste, au HQ ou sur la forge, et que répondre au message n'en est pas un. Il dit que la mission attend sans limite de durée. À son retour, l'humain attendu retrouve l'arrêt à partir du message, et sait s'il tient encore ou s'il a été levé depuis. Le message garde son sens dans un canal qui n'affiche que du texte simple.
- **Exemples** :
  - IR-15.E1 (nominal) — Étant donné « m1 » dont la livraison s'arrête à la pull request, quand le décideur lit le message sur son téléphone, alors il sait que rien n'a échoué, que la fusion l'attend sur la forge, et que cela peut attendre.
  - IR-15.E2 (limite) — Étant donné un message reçu vendredi, et l'arrêt levé samedi par un autre humain, quand le décideur part de ce message lundi, alors il lit que cet arrêt est levé, par qui, et où en est « m1 ».
  - IR-15.E3 (limite) — Étant donné deux messages pour un même arrêt, quand le décideur les lit, alors il voit qu'il n'y a qu'un geste à faire.
- **Source** : UC-16 (1c, 5b, 6a, 6b) ; décideur, 2026-12-21, Q2.34. S'appuie sur BR-211, BR-212, BR-218 et BR-219. *Proposition IA* : l'essentiel dès les premiers mots, l'endroit du geste, et le retour du message à l'arrêt. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après BR-211 : l'endroit du geste. *Révisée le 2026-12-22* (décideur, Q2.53 a, Q2.63 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : l'arbitre humain lit aussi le message, et fait son geste au HQ.
- **Justification** : le message ne porte aucun détail d'un constat (BR-212), et une réponse n'est jamais un geste (BR-219). Celui qui l'ignore croit avoir répondu, et la mission attend toujours.
- **Priorité** : Must — relâchée, le décideur croit avoir agi, ou croit que rien ne presse, et la mission attend en silence.
- **Cas d'utilisation** : UC-16

### IR-16 — Comprendre après coup ce que nunki a décidé, et pourquoi

- **Statut** : Validé
- **Exigence** : Quand il revient à une mission, le décideur doit pouvoir comprendre ce qui s'y est passé en son absence, et pourquoi nunki a décidé ce qu'il a décidé.
- **Critère de conformité** : une lecture rend, dans l'ordre et datés, les étapes de chaque lot puis de la fin de la fonctionnalité, les volets et les lots de correction avec leur cause, les attentes, et chaque décision. Chaque décision dit sur quoi elle porte, son auteur, sa raison, et la règle déclarée qui l'a permise, avec sa valeur ce jour-là. Le décideur distingue ce que nunki a décidé seul, ce qu'il a décidé sur l'avis de l'agent arbitre, et ce qu'un humain a décidé. Il peut partir du plus important, les risques et les survivants acceptés, sans tout lire. Le détail qu'une pull request tait se lit ici. Cette lecture reste possible après la fusion et après l'archivage, sans la mémoire de la session HQ.
- **Exemples** :
  - IR-16.E1 (nominal) — Étant donné « m1 » fusionnée dans la nuit, avec un constat `MEDIUM` levé et un survivant jugé équivalent, quand le décideur la relit le lendemain, alors il lit les deux décisions, leur auteur et leur raison, et que le niveau déclaré était `MEDIUM`.
  - IR-16.E2 (limite) — Étant donné une politique de risque changée depuis la fusion de « m1 », quand le décideur relit « m1 », alors il lit la valeur qui valait au moment de la décision.
  - IR-16.E3 (limite) — Étant donné « m2 » vérifiée sans qu'aucune décision ait été prise, quand le décideur la relit, alors il lit qu'aucune ne l'a été, et non rien.
- **Source** : décideur, 2026-12-21, Q2.34, précisée le 2026-12-22 (« chaque décision est écrite dans la pull request ») ; 2026-11-29, Q1.27 a (il choisit ce qu'il relit, après la fusion ou par échantillon). S'appuie sur BR-89, BR-154, BR-168, BR-177 et BR-202. BR-177 garde la valeur de la règle avec chaque décision de nunki. *Proposition IA* : cette valeur montrée, et l'ordre des événements. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après BR-177 : le renvoi à la règle. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91, Q2.92) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la lecture suit la stack, lot par lot.
- **Justification** : l'autonomie ne se tient que si elle se relit. Les décisions sont écrites en plusieurs endroits, et la pull request en tait une part. Pour ajuster ses règles, le décideur doit voir laquelle a joué.
- **Priorité** : Must — relâchée, un risque que nunki a accepté au nom du décideur passe inaperçu : l'erreur est silencieuse.
- **Cas d'utilisation** : UC-6, UC-11, UC-14, UC-15, UC-18, UC-19, UC-20, UC-21, UC-23, UC-24

### IR-17 — Choisir le geste sur un agent d'après son effet

- **Statut** : Validé
- **Exigence** : Quand il veut intervenir sur un agent, l'utilisateur doit pouvoir savoir, avant d'agir, ce que chaque geste arrête, quand, ce qu'il coûte et comment il se défait.
- **Critère de conformité** : pour la consigne, le gel, la retenue, la retenue qui interrompt le tour et le frein d'urgence, l'utilisateur peut lire quand le geste agit, ce qu'il perd, s'il coûte une tentative, et comment repartir. Cette lecture se fait à tout moment, même sans mission en danger. Elle ne retarde jamais un geste : le frein d'urgence agit sans rien demander. Après le geste, la réponse dit l'effet obtenu, et non l'effet demandé.
- **Exemples** :
  - IR-17.E1 (nominal) — Étant donné un agent qui s'égare sans rien abîmer, quand la session HQ compare les gestes, alors elle lit que la retenue qui interrompt le tour ne coûte aucune tentative, et que le frein d'urgence en coûte une.
  - IR-17.E2 (limite) — Étant donné un agent qui fait du tort, quand le décideur serre le frein d'urgence sans rien lire d'abord, alors le geste agit aussitôt, et la réponse dit ce qui est perdu et comment repartir.
  - IR-17.E3 (échec) — Étant donné un moteur de conteneurs qui ne répond pas, quand le décideur serre le frein d'urgence, alors il lit que la mission est retenue, mais que l'agent n'est peut-être pas arrêté.
- **Source** : UC-17 (3b, 3d, 3e, 4a, 4c) ; décideur, 2026-12-20, Q2.26 a et Q2.27 a. S'appuie sur BR-19, BR-119, BR-129, BR-131, BR-133, BR-134, BR-135 et BR-136. *Proposition IA* : la comparaison des gestes avant d'agir.
- **Justification** : ces gestes se ressemblent par leur nom, et diffèrent par leur prix. On les fait rarement, sous pression, parfois sans la session HQ : la mémoire n'aide pas.
- **Priorité** : Must — relâchée, l'utilisateur croit arrêter un agent qui continue, ou perd un travail qu'il pouvait garder : un dommage irrattrapable.
- **Cas d'utilisation** : UC-17

### IR-18 — Savoir si une consigne attend encore, ou quel run l'a reçue

- **Statut** : Validé
- **Exigence** : Quand une consigne a été laissée, l'utilisateur doit pouvoir savoir si elle attend encore, ou quel run l'a reçue.
- **Critère de conformité** : au dépôt, le système dit quel run lira la consigne, et que le run en cours ne la lira pas. Le suivi dit ensuite la consigne en attente, ou le run qui l'a reçue. Tant qu'elle attend, l'utilisateur sait qu'il peut la retirer ; une fois reçue, il sait que c'est trop tard. Reçue ne veut pas dire suivie : le système ne le prétend jamais. Quand aucun run du codeur n'est prévu, il le dit, et ce qui ferait lire la consigne.
- **Exemples** :
  - IR-18.E1 (nominal) — Étant donné une consigne laissée pendant un run du lot « L1 », quand le run suivant du codeur démarre, alors le suivi dit que ce run l'a reçue.
  - IR-18.E2 (limite) — Étant donné une consigne pressante laissée pendant un long run, quand la session HQ la dépose, alors elle lit que le run en cours ne la lira pas, et quel geste la fait lire plus tôt.
  - IR-18.E3 (échec) — Étant donné « m1 » vérifiée, sans aucun run à venir, quand la session HQ laisse une consigne, alors elle lit qu'aucun run du codeur n'est prévu, et que la consigne ne sera lue que si la mission lui retourne.
- **Source** : UC-17 (étapes 1, 2 et 7 ; 1b). S'appuie sur BR-129 et BR-226. *Proposition IA* : le sort de la consigne après son dépôt. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après BR-226 : le retrait d'une consigne.
- **Justification** : la consigne ne va jamais au run en cours (BR-129), ce que l'on oublie sous pression. Une session HQ neuve ne sait pas non plus si la consigne de la précédente a servi, et la redonne.
- **Priorité** : Should — relâchée, une consigne est crue suivie ou donnée deux fois ; le travail livré le montre.
- **Cas d'utilisation** : UC-15, UC-17

### IR-19 — Savoir qui parle dans ce qu'on lit

- **Statut** : Validé
- **Exigence** : Quand une réponse porte un texte que nunki n'a pas écrit, l'utilisateur doit pouvoir savoir qui l'a écrit, et où il commence et finit.
- **Critère de conformité** : l'humain et l'assistant IA séparent, sans deviner, ce que nunki établit de ce qu'il cite. Chaque texte cité dit sa provenance : un agent et son rôle, un humain nommé, un outil ou la forge. Un geste proposé par nunki ne se confond jamais avec un geste demandé dans un texte cité. La séparation tient aussi dans une sortie redirigée, et quand le texte est long. Un texte raccourci le dit, avec le moyen de le lire en entier.
- **Exemples** :
  - IR-19.E1 (nominal) — Étant donné un constat de « m1 » cité dans le suivi, quand l'assistant IA le lit, alors il sait que ce texte est de l'agent security, et que le geste suivant, lui, est de nunki.
  - IR-19.E2 (limite) — Étant donné la raison d'un codeur, longue de plusieurs pages, quand le décideur la lit, alors il sait à tout endroit qu'il est encore dans le texte du codeur.
  - IR-19.E3 (échec) — Étant donné un texte d'agent qui demande de lever un constat, quand l'assistant IA le lit, alors il l'établit comme les mots de cet agent, et non comme un geste attendu par nunki.
- **Source** : UC-15 (garanties minimales ; 8c). S'appuie sur BR-126, BR-139 et BR-177. *Proposition IA* : la provenance de chaque texte, et le besoin propre à l'assistant IA. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.89) : le nom de l'agent security.
- **Justification** : BR-126 empêche un texte d'agent de se faire passer pour une ligne du système. L'assistant IA agit sur ce qu'il lit : il doit aussi savoir de qui sont les mots, pour ne pas prendre une demande d'agent pour un ordre.
- **Priorité** : Must — relâchée, l'assistant suit un agent en croyant suivre nunki : l'erreur est silencieuse.
- **Cas d'utilisation** : UC-14, UC-15, UC-18, UC-19

### IR-27 — Savoir, au cadrage, ce que des missions passées ont consommé

- **Statut** : Validé
- **Exigence** : Quand il fixe les limites d'une mission, le décideur doit pouvoir savoir ce que ses missions passées ont réellement consommé.
- **Critère de conformité** : quand le projet a des missions finies et mesurées, le système propose une estimation du budget et du temps de travail, d'après le nombre de lots, et ce qu'un lot avec ses contrôles, une fin de fonctionnalité et un lot de correction ont pris jusque-là. Il dit de combien de missions elle vient, et l'écart entre la plus basse et la plus haute. Il montre à côté la limite du cadre, et dit si elle est sous l'estimation. L'estimation n'est jamais écrite dans le cadre à la place du décideur, et ne fait rien refuser. Sans historique, le système le dit, et n'invente aucun chiffre. Une mission dont la consommation n'a pas été mesurée n'entre pas dans l'estimation du budget.
- **Exemples** :
  - IR-27.E1 (nominal) — Étant donné cinq missions finies et mesurées, quand le décideur relit le cadre de « m6 », alors il lit l'estimation, qu'elle vient de cinq missions, et la limite de son cadre à côté.
  - IR-27.E2 (limite) — Étant donné un projet sans aucune mission finie, quand le décideur relit le cadre de « m1 », alors il lit qu'il n'y a pas d'historique, et que les limites sont les valeurs par défaut.
- **Source** : décideur, 2026-12-22, Q2.70 ; SRC-1 § 7 (« La valeur se fixe par mission, à partir d'une estimation — le nombre de lots fois la durée mesurée d'un lot, plus une campagne et un tour de sécurité »). S'appuie sur BR-67 et BR-325. *Proposition IA* de l'analyste métier, lot O (2026-12-22) : l'écart montré, et l'estimation qui ne refuse rien. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.88, Q2.92) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : l'estimation suit le lot et la fin de la fonctionnalité.
- **Justification** : une limite se fixe avant le travail. Le seul repère honnête est ce que les missions du même projet ont déjà pris.
- **Priorité** : Should — relâchée, le décideur fixe ses limites sans repère, et les corrige par un recadrage : coûteux, mais visible.
- **Cas d'utilisation** : UC-10, UC-11

### Critères d'acceptation

Sauf quand un scénario dit autre chose, démarrer une mission y veut dire valider le cadre que le système a montré, inchangé depuis (BR-68).

### AC-85 — Un identifiant d'une mission non archivée est refusé

- **Statut** : Validé
- **Vérifie** : UC-10, BR-63

```gherkin
@AC-85
Scenario: An identifier already used by a mission that is not archived is refused
  Given the mission "m1" framed and not archived
  When the human frames another mission "m1"
  Then the framing is refused, naming "m1"
    And the folder of the first "m1" is unchanged
```

### AC-86 — Deux cadrages simultanés du même identifiant ne créent qu'une mission

- **Statut** : Validé
- **Vérifie** : UC-10, BR-63

```gherkin
@AC-86
Scenario: Two framings of the same identifier at the same time create one mission
  Given no mission "m1" in the project
  When two framings of "m1" happen at the same time
  Then exactly one of them creates "m1"
    And the other is refused, naming "m1"
```

### AC-87 — L'arbitre humain par défaut est celui qui cadre

- **Statut** : Validé
- **Vérifie** : UC-10, BR-64

```gherkin
@AC-87
Scenario: The human arbiter is the one who framed the mission when nobody else is named
  Given "Arnaud" frames the mission "m1" without naming a human arbiter
  When the human starts "m1"
  Then the frozen framing of "m1" names "Arnaud" as its human arbiter
    And the follow-up of "m1" is addressed to "Arnaud"
```

### AC-88 — Un arbitre humain nommé remplace celui qui cadre

- **Statut** : Validé
- **Vérifie** : UC-10, BR-64

```gherkin
@AC-88
Scenario: A human arbiter named at framing replaces the one who framed
  Given "Lea", who has access to the HQ of the project
    And "Arnaud" frames the mission "m1" naming "Lea" as its human arbiter
  When the human starts "m1"
  Then the frozen framing of "m1" names "Lea" as its human arbiter
```

### AC-89 — Une identité déclarée illisible refuse un cadrage sans arbitre humain nommé

- **Statut** : Validé
- **Vérifie** : UC-10, BR-65

```gherkin
@AC-89
Scenario: A declared identity that cannot be read refuses a framing that names no human arbiter
  Given a declared identity that cannot be read
  When the human frames the mission "m1" without naming a human arbiter
  Then the framing is refused, naming the declared identity and the reason
    And no folder of "m1" is created
```

### AC-90 — Un prototype qui déclare un service est refusé au cadrage

- **Statut** : Validé
- **Vérifie** : UC-10, BR-66

```gherkin
@AC-90
Scenario: A prototype that declares a service is refused at framing
  Given a framing at the prototype level that declares the service "db"
  When the human frames the mission "m1"
  Then the framing is refused, naming the prototype level and "db"
```

### AC-574 — Un prototype qui expose une surface est refusé au cadrage

- **Statut** : Validé
- **Vérifie** : UC-10, BR-66

```gherkin
@AC-574
Scenario: A prototype that declares an exposed surface is refused at framing
  Given a framing at the prototype level that declares an exposed surface
  When the decider frames the mission "m1"
  Then the framing is refused, saying that such a mission needs the security agent
```

### AC-91 — Un prototype auquel on ajoute l'agent security est refusé au démarrage

- **Statut** : Validé
- **Vérifie** : UC-10, BR-66

```gherkin
@AC-91
Scenario: A prototype given the security agent after framing is refused at the start
  Given the mission "m1" framed at the prototype level
    And the security agent added to the framing of "m1" since
  When the human starts "m1"
  Then the start is refused, saying that a prototype has no security agent
    And "m1" is not started
```

### AC-92 — Les trois limites d'une mission sont figées, et une limite non déclarée prend la valeur par défaut

- **Statut** : Validé
- **Vérifie** : UC-10, BR-67

```gherkin
@AC-92
Scenario: The three limits of a mission are frozen, and an undeclared one takes the default
  Given a project configuration that limits a mission to 10 work hours and declares no token budget
    And the human writes 15 work hours in the framing of the mission "m1"
  When the human starts "m1"
  Then the frozen framing of "m1" limits it to 15 work hours
    And it carries the default token budget of nunki, said to be a default
    And it carries a number of attempts and of volets per lot, and three correction lots
```

### AC-93 — Un cadre validé est figé, et la mission démarre dans un slot neuf

- **Statut** : Validé
- **Vérifie** : UC-10, BR-68, BR-71

```gherkin
@AC-93
Scenario: A validated framing is frozen and the mission starts in a new slot
  Given the mission "m1" framed with the lots "L1" and "L2"
    And that framing shown to the human, unchanged since
  When the human starts "m1"
  Then the framing of "m1" is frozen in nunki's state
    And a new slot is created for "m1"
    And the coder's first run starts on the lot "L1"
```

### AC-94 — Un cadre jamais validé ne démarre rien

- **Statut** : Validé
- **Vérifie** : UC-10, BR-68

```gherkin
@AC-94
Scenario: A framing that was never validated starts nothing
  Given the mission "m1" framed and never started
  When the human lists the missions
  Then "m1" is said framed and not started
    And "m1" has no slot and no run
```

### AC-95 — Un cadre sans lot est refusé

- **Statut** : Validé
- **Vérifie** : UC-10, BR-69

```gherkin
@AC-95
Scenario: A framing with no lot is refused
  Given the mission "m1" framed with no lot
  When the human starts "m1"
  Then the start is refused, saying that a mission needs at least one lot
    And "m1" is not started
```

### AC-96 — Un champ du cadre qui ne se lit pas est nommé, jamais deviné

- **Statut** : Validé
- **Vérifie** : UC-10, BR-69

```gherkin
@AC-96
Scenario: A field of the framing that cannot be read is named and never guessed
  Given the mission "m1" framed with the rigor level "extreme"
  When the human starts "m1"
  Then the start is refused, naming the rigor level and the value "extreme"
    And "m1" is not started
```

### AC-97 — Une mission démarrée ne redémarre pas

- **Statut** : Validé
- **Vérifie** : UC-10, BR-70

```gherkin
@AC-97
Scenario: A mission already started is not started again
  Given the mission "m1" started
  When the human starts "m1" again
  Then the start is refused, saying that "m1" is started
    And the frozen framing, the slot and the run of "m1" are unchanged
```

### AC-98 — Deux démarrages simultanés d'une mission n'en font qu'un

- **Statut** : Validé
- **Vérifie** : UC-10, BR-70

```gherkin
@AC-98
Scenario: Two starts of the same mission at the same time start it once
  Given the mission "m1" framed and not started
  When two starts of "m1" happen at the same time
  Then exactly one of them starts "m1"
    And "m1" has one slot and one coder run
    And the other start is refused, naming "m1"
```

### AC-99 — Un changement du dossier après la validation ne change pas la mission

- **Statut** : Validé
- **Vérifie** : UC-10, BR-71

```gherkin
@AC-99
Scenario: A change to the mission's folder after validation does not change the mission
  Given the mission "m1" started with the lots "L1" and "L2"
  When a lot "L3" is added to the framing in the folder of "m1"
  Then "m1" keeps the lots "L1" and "L2"
    And the follow-up of "m1" shows the frozen framing
```

### AC-100 — Un moteur de conteneurs muet refuse le démarrage

- **Statut** : Validé
- **Vérifie** : UC-10, BR-19

```gherkin
@AC-100
Scenario: A container engine that does not answer refuses the start
  Given the mission "m1" framed and not started
    And a container engine that does not answer
  When the human starts "m1"
  Then the start is refused, saying that the engine did not answer
    And "m1" is not started
```

### AC-101 — Le rendu est celui du commit d'où part la mission, pas celui de l'arbre

- **Statut** : Validé
- **Vérifie** : UC-12, BR-72

```gherkin
@AC-101
Scenario: The services are read at the commit of the base the mission starts from, not in the tree
  Given a services file that declares "db" at the commit of the base "m1" starts from
    And a service "cache" added to that file in the work tree of the slot of "m1", without a commit
  When the human asks for the services of "m1"
  Then the rendering shows "db"
    And the rendering does not show "cache"
```

### AC-102 — Ni un commit de la mission, ni la base intégrée, ne changent le rendu

- **Statut** : Validé
- **Vérifie** : UC-12, BR-72, BR-330

```gherkin
@AC-102
Scenario: Neither a commit of the mission nor the integrated base changes the rendering of its services
  Given a services file that declares "db" at the commit of the base "m1" starts from
    And a commit of "m1" that adds a service "cache" to that file
    And the base integrated at the top of the stack since then, whose file adds a service "queue"
  When the human asks for the services of "m1"
  Then the rendering is the one of the commit "m1" starts from
    And it shows neither "cache" nor "queue"
```

### AC-103 — Un fichier de services hors du modèle est refusé en entier

- **Statut** : Validé
- **Vérifie** : UC-12, BR-73

```gherkin
@AC-103
Scenario: A services file with a key the model does not provide is refused whole
  Given a services file with a top-level key that the services model does not provide
  When the human asks for the services of "m1"
  Then the file is refused whole, naming that key
    And no rendering is shown to approve
```

### AC-104 — Un port publié est retiré du rendu

- **Statut** : Validé
- **Vérifie** : UC-12, BR-82

```gherkin
@AC-104
Scenario: A published port is removed from the rendering
  Given a services file whose service "db" publishes a port
  When the human asks for the services of "m1"
  Then the rendering shows "db" without that port
```

### AC-105 — Une approbation du rendu montré est gardée avec qui, quand et le rendu

- **Statut** : Validé
- **Vérifie** : UC-12, BR-74, BR-77

```gherkin
@AC-105
Scenario: Approving the rendering shown keeps who approved it, when, and the rendering
  Given a project whose declared decider is "Arnaud"
    And the rendering of the services of "m1" shown with the digest "a1b2"
  When "Arnaud" approves "a1b2"
  Then the approval of "a1b2" is kept
    And the list of approvals shows "a1b2", its rendering, "Arnaud" and the date
```

### AC-106 — Un rendu changé depuis qu'il a été montré n'est pas approuvé

- **Statut** : Validé
- **Vérifie** : UC-12, BR-74

```gherkin
@AC-106
Scenario: A rendering that changed since it was shown cannot be approved
  Given the rendering of the services of "m1" shown with the digest "a1b2"
    And the services file changed on the base since, so that its rendering has the digest "c3d4"
  When the human approves "a1b2"
  Then the approval is refused
    And the refusal shows the digest "c3d4"
    And no approval of "a1b2" is kept
```

### AC-107 — Un rendu non approuvé ne démarre rien

- **Statut** : Validé
- **Vérifie** : UC-12, BR-75

```gherkin
@AC-107
Scenario: A mission whose services rendering is not approved starts nothing
  Given the mission "m1" framed with services
    And the rendering of its services not approved
  When the human starts "m1"
  Then nothing is started
    And nunki shows the rendering to approve
```

### AC-108 — À la vérification, un rendu non approuvé est un problème majeur, sans consommer de tentative

- **Statut** : Validé
- **Vérifie** : UC-12, BR-75, BR-180

```gherkin
@AC-108
Scenario: At verification an unapproved rendering is a major problem that spends no attempt
  Given the mission "m1" started, whose services rendering is no longer approved
  When the verification of "m1" has to lift its services
  Then no service is lifted
    And "m1" is handed back to the human arbiter on a major problem, naming the services file, the digest and the decider as the one who can approve
    And no attempt is spent
```

### AC-109 — Une mission sans services ne demande aucune approbation

- **Statut** : Validé
- **Vérifie** : UC-12, BR-75

```gherkin
@AC-109
Scenario: A mission without services asks for no approval
  Given the mission "m1" framed without services
  When the human starts "m1"
  Then no approval of services is asked
```

### AC-110 — Une approbation sert à une autre mission de même rendu

- **Statut** : Validé
- **Vérifie** : UC-12, BR-76

```gherkin
@AC-110
Scenario: An approval serves another mission whose rendering is the same
  Given the rendering "a1b2" approved for the mission "m1"
    And the mission "m2" framed with services, whose rendering is "a1b2"
  When the human starts "m2"
  Then no approval of services is asked
```

### AC-111 — Un fichier changé sur la base demande une nouvelle approbation

- **Statut** : Validé
- **Vérifie** : UC-12, BR-76

```gherkin
@AC-111
Scenario: A services file changed on the base needs a new approval
  Given the rendering "a1b2" approved
    And the services file changed on the base, so that its rendering has the digest "c3d4"
    And the mission "m3" framed with services, whose branch starts from that new commit
  When the human starts "m3"
  Then nothing is started
    And nunki shows the rendering "c3d4" to approve
```

### AC-112 — Aucun agent n'a les approbations

- **Statut** : Validé
- **Vérifie** : UC-12, BR-78

```gherkin
@AC-112
Scenario: No agent container holds the approvals
  Given approvals kept for the project
    And the QA agent of the mission "m1" running with the approved services
  When the approvals are looked for in the container of that agent
  Then they are not there, neither to read nor to write
```

### AC-113 — Des approbations illisibles n'approuvent rien

- **Statut** : Validé
- **Vérifie** : UC-12, BR-79

```gherkin
@AC-113
Scenario: Approvals that cannot be read approve nothing
  Given approvals that cannot be read
    And the mission "m1" framed with services
  When the human starts "m1"
  Then nothing is started
    And nunki names the approvals and the reason they cannot be read
```

### AC-114 — Deux approbations simultanées sont gardées toutes les deux

- **Statut** : Validé
- **Vérifie** : UC-12, BR-80

```gherkin
@AC-114
Scenario: Two approvals given at the same time are both kept
  Given two sessions that approve "a1b2" and "c3d4" at the same time
  When both have finished
  Then the list of approvals shows "a1b2" and "c3d4"
```

### AC-115 — Une approbation interrompue est entière ou absente

- **Statut** : Validé
- **Vérifie** : UC-12, BR-81

```gherkin
@AC-115
Scenario: An approval interrupted while it is kept is whole or absent
  Given the rendering "a1b2" already approved
    And an approval of "c3d4" interrupted by the machine going to sleep while it is kept
  When the human lists the approvals
  Then the approvals can be read
    And "a1b2" is there
    And "c3d4" is there whole, or not at all
```

### AC-116 — Un fichier de services absent du point de départ ne démarre rien

- **Statut** : Validé
- **Vérifie** : UC-12, BR-75

```gherkin
@AC-116
Scenario: A services file missing at the commit the mission starts from starts nothing
  Given the mission "m1" framed with services
    And the project's services file absent at the commit of the base "m1" starts from
  When the human starts "m1"
  Then nothing is started
    And the refusal names the services file and that commit
```

### AC-122 — Un démarrage interrompu après la création du slot reprend dans ce slot

- **Statut** : Validé
- **Vérifie** : UC-10, BR-86

```gherkin
@AC-122
Scenario: A start interrupted after its slot was created resumes in that slot
  Given the start of the mission "m1" interrupted by the machine going to sleep after its slot was created and before its first run
  When the human starts "m1" again
  Then "m1" starts in that same slot
    And "m1" has one slot and one coder run
```

### AC-123 — Un démarrage interrompu après le premier run ne lance pas un second codeur

- **Statut** : Validé
- **Vérifie** : UC-10, BR-86

```gherkin
@AC-123
Scenario: A start interrupted after the first run was launched launches no second coder
  Given the start of the mission "m1" interrupted after the coder's first run was launched and before the start was recorded
  When the human starts "m1" again
  Then no second coder run is launched
    And "m1" is started with that first run
```

### AC-124 — Une approbation retirée n'approuve plus son rendu, et le retrait est noté

- **Statut** : Validé
- **Vérifie** : UC-12, BR-87

```gherkin
@AC-124
Scenario: A withdrawn approval no longer approves its rendering and the withdrawal is recorded
  Given the rendering "a1b2" approved
    And the human withdrew the approval of "a1b2"
    And the mission "m2" framed with services, whose rendering is "a1b2"
  When the human starts "m2"
  Then nothing is started
    And nunki shows the rendering "a1b2" to approve
    And the list of approvals shows the withdrawal of "a1b2", who made it and when
```

### AC-125 — Une approbation par une identité déclarée illisible est refusée

- **Statut** : Validé
- **Vérifie** : UC-12, BR-88

```gherkin
@AC-125
Scenario: An approval by a human whose declared identity cannot be read is refused
  Given a declared identity that cannot be read
    And the rendering of the services of "m1" shown with the digest "a1b2"
  When the human approves "a1b2"
  Then the approval is refused, naming the declared identity and the reason
    And no approval of "a1b2" is kept
```

### AC-126 — Une approbation sans aucune source de nom est refusée

- **Statut** : Validé
- **Vérifie** : UC-12, BR-88

```gherkin
@AC-126
Scenario: An approval is refused when nunki has no source for the human's name
  Given no declared identity, no author name in the project and no account name on the machine
    And the rendering of the services of "m1" shown with the digest "a1b2"
  When the human approves "a1b2"
  Then the approval is refused, saying that nunki does not know who approves
    And no approval of "a1b2" is kept
```

### AC-127 — Une mission vérifiée attend sa livraison, et rien n'est sur la forge

- **Statut** : Validé
- **Vérifie** : UC-14, BR-90, BR-111, BR-112, BR-114

```gherkin
@AC-127
Scenario: A mission whose every due step is green is verified and nothing reaches the forge
  Given the mission "m1" at the standard level, framed as code only, in a project without a declared delivery
    And its lots completed and the base integrated on top of the stack, with green gates
    And the QA agent that concluded "conform" on the head commit of the stack
    And the acceptance criteria of its lots executed and passed on that commit
  When the human asks to verify "m1"
  Then the counter-proof is played on the head commit of the stack
    And "m1" is verified
    And the summary says the security agent absent by validated declaration
    And no branch of "m1" is on the forge
    And "m1" awaits its delivery
```

### AC-128 — La vérification reprend où l'état l'a laissée

- **Statut** : Validé
- **Vérifie** : UC-14, BR-89

```gherkin
@AC-128
Scenario: A verification lost with the HQ session resumes from the recorded state
  Given the mission "m1" at the lot "L2", attempt 1, its run in progress
    And the HQ session that verified "m1" is gone
  When another session asks to verify "m1"
  Then nunki watches the run of the lot "L2" again
    And the attempt of "L2" is still 1
```

### AC-129 — Des portes déjà jugées ne se rejouent pas après une interruption

- **Statut** : Validé
- **Vérifie** : UC-14, BR-89

```gherkin
@AC-129
Scenario: A verification interrupted between the gates of a lot and its code review does not play the gates again
  Given a verification of "m1" that found the gates of the lot "L1" green, and was interrupted before launching the code reviewer agent
  When the human asks to verify "m1"
  Then the code reviewer agent is launched on "L1"
    And the gates of "L1" are not played a second time
```

### AC-130 — Une vérification est refusée quand un autre geste tient le slot

- **Statut** : Validé
- **Vérifie** : UC-14, BR-17

```gherkin
@AC-130
Scenario: A verification is refused while another gesture that changes the slot holds it
  Given a verification of the mission "m1" in progress in the slot "s1"
  When the human asks to verify "m1"
  Then the verification is refused, naming the verification in progress
    And nothing changes in the state of "m1"
```

### AC-131 — Un état illisible ne fait rien conclure

- **Statut** : Validé
- **Vérifie** : UC-14, BR-19

```gherkin
@AC-131
Scenario: A verification concludes nothing when the container engine does not answer
  Given the mission "m1" with a run in progress
    And the container engine does not answer
  When the human asks to verify "m1"
  Then nunki says the container engine did not answer
    And no run is launched
    And no attempt is consumed
```

### AC-132 — Un commit d'un chemin protégé coûte une tentative du lot

- **Statut** : Validé
- **Vérifie** : UC-14, BR-91

```gherkin
@AC-132
Scenario: A run that commits a protected path is a failed attempt of its lot
  Given the run of the lot "L1" of "m1", attempt 1, that committed a protected path
  When the verification reads that run back
  Then the perimeter gate is red, naming the path
    And the attempt 2 of "L1" is launched in a fresh harness session
    And the follow-up file of "m1" holds the reason, dated
```

### AC-133 — Un run sans bloc de reprise est une tentative échouée

- **Statut** : Validé
- **Vérifie** : UC-14, BR-94

```gherkin
@AC-133
Scenario: A run that ends without its resume block is a failed attempt
  Given the run of the lot "L2" of "m1", attempt 1, that ended without a resume block
  When the verification reads that run back
  Then the attempt 1 of "L2" is failed
    And the follow-up file of "m1" says the resume block is missing
```

### AC-134 — Les tentatives épuisées sont un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-14, BR-95, BR-180

```gherkin
@AC-134
Scenario: The last failed attempt of a lot is a major problem, handed back with the attempts side by side
  Given the mission "m1" framed with 3 attempts per lot
    And 2 attempts of the lot "L1" failed
  When the attempt 3 of "L1" fails
  Then "m1" is handed back to the human arbiter on a major problem
    And the hand-back shows the logs of the 3 attempts side by side
    And no run is launched
```

### AC-135 — Une panne du harnais rejoue la même tentative

- **Statut** : Validé
- **Vérifie** : UC-14, BR-96

```gherkin
@AC-135
Scenario: A run that fell on a reached quota is replayed at the same attempt
  Given the run of the lot "L1" of "m1", attempt 2, that fell because the quota was reached
  When the verification reads that run back
  Then the tree is not judged
    And "L1" is replayed at the attempt 2 after a wait
```

### AC-136 — Une authentification refusée est tout de suite un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-14, BR-96, BR-180

```gherkin
@AC-136
Scenario: A run that fell because the harness refused its authentication is a major problem at once
  Given the run of the lot "L1" of "m1" that fell because the harness refused its authentication
  When the verification reads that run back
  Then "m1" is handed back to the human arbiter on a major problem at once, with the reason
    And no attempt is consumed
```

### AC-137 — Six heures de panne du harnais sont un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-14, BR-97, BR-180, BR-181

```gherkin
@AC-137
Scenario: A harness down for more than six hours in a row is a major problem
  Given the harness of "m1" down for more than six hours in a row
  When the verification reads back a new harness failure
  Then "m1" is handed back to the human arbiter on a major problem, caused by a technical incident
    And no run is launched
```

### AC-138 — Aucun run n'est lancé au-delà du seuil d'une fenêtre

- **Statut** : Validé
- **Vérifie** : UC-14, BR-98

```gherkin
@AC-138
Scenario: No run is launched while the five-hour window of the account is past its threshold
  Given the account of "m1" at 95 percent of its five-hour window
    And the next lot of "m1" due
  When the verification reaches the launch of that lot
  Then no run is launched before the window resets
    And "m1" is waiting, not held
```

### AC-139 — Une limite atteinte avant un lancement est un problème majeur, qui dit ce qui reste

- **Statut** : Validé
- **Vérifie** : UC-14, BR-99, BR-180

```gherkin
@AC-139
Scenario: A mission that spent its work hours is handed back on a major problem and no run is launched
  Given the mission "m1" limited to 10 work hours, all of them spent
    And the lot "L4" of "m1" not done
  When the verification reaches the launch of "L4"
  Then the run of "L4" is not launched
    And "m1" is handed back to the human arbiter on a major problem that names the limit on work hours
    And the hand-back names the lot "L4" as not done
```

### AC-140 — Un run sans aucun changement sur trois contrôles est arrêté

- **Statut** : Validé
- **Vérifie** : UC-14, BR-100

```gherkin
@AC-140
Scenario: A run with no change over three checks in a row is stopped as a failed attempt
  Given the run of the lot "L1" of "m1", attempt 1, with no change over two checks in a row
    And no resume block that says the run is waiting
  When the third check sees no change
  Then the run is stopped
    And the attempt 1 of "L1" is failed
    And the attempt 2 of "L1" receives that finding
```

### AC-141 — Un commit qui touche le fichier de services rend la porte de périmètre rouge

- **Statut** : Validé
- **Vérifie** : UC-14, BR-102

```gherkin
@AC-141
Scenario: A commit of an agent that changes the services file makes the perimeter gate red
  Given the coder of "m1", which works with the service "db"
  When it commits a change of the services file
  Then the perimeter gate is red, naming the services file
```

### AC-142 — Un commit qui touche la spécification rend la porte de périmètre rouge

- **Statut** : Validé
- **Vérifie** : UC-14, BR-103

```gherkin
@AC-142
Scenario: A commit of the coder that changes the specification makes the perimeter gate red
  Given the coder of "m1"
  When it commits a change of an acceptance criterion of the specification
  Then the perimeter gate is red, naming the path
```

### AC-143 — L'agent QA qui commite du code de production rend la porte rouge

- **Statut** : Validé
- **Vérifie** : UC-14, BR-104

```gherkin
@AC-143
Scenario: A commit of the QA agent on a production path makes the perimeter gate red
  Given the mission "m1" whose functional test zone declares a production source path
  When the QA agent commits a change of that path
  Then the perimeter gate is red
    And it says that nothing will ever mutate that path
    And the QA agent spends an attempt
```

### AC-548 — Un commit interdit resté dans le slot se retire de la branche

- **Statut** : Validé
- **Vérifie** : UC-14, BR-297

```gherkin
@AC-548
Scenario: A forbidden commit that never left the slot is removed by the next attempt
  Given the commit "c2" of "m1", neither fetched nor pushed, that touches a protected path
    And the commit "c1" before it, which is allowed
  When the next attempt makes the branch again without "c2"
  Then the perimeter gate is green
    And "c1" is still on the branch
    And the branch still starts from the same commit of its base
```

### AC-550 — Remettre le fichier comme avant ne retire pas un commit interdit

- **Statut** : Validé
- **Vérifie** : UC-14, BR-297, BR-102

```gherkin
@AC-550
Scenario: A commit that puts the file back does not turn the perimeter gate green
  Given the commit "c2" of "m1" that changes the services file
  When the next attempt adds the commit "c3" that puts the file back as it was
  Then the perimeter gate is still red, naming "c2"
```

### AC-549 — Un commit interdit déjà poussé arrête la mission sans volet

- **Statut** : Validé
- **Vérifie** : UC-14, UC-20, BR-298, BR-257

```gherkin
@AC-549
Scenario: A forbidden commit that already left the slot is a major problem that spends nothing
  Given "m1" whose pushed commit "c2" touches the path "billing/"
    And a reframe, made after that push, that forbids "billing/"
  When the perimeter gate of "m1" is played
  Then "m1" is handed over on a major problem that names "c2" and "billing/"
    And no attempt and no volet is consumed
    And "c2" is still on the branch
    And a resume of "m1" is refused until a reframe allows "billing/"
```

### AC-144 — Un verdict sur un autre commit que celui de tête est refusé

- **Statut** : Validé
- **Vérifie** : UC-14, BR-105

```gherkin
@AC-144
Scenario: A verdict that names a commit other than the head commit is refused
  Given the code reviewer agent of "m1" that returns "conform" on the commit "c1"
    And the head commit of the lot in progress is "c2"
  When the verification reads the verdict
  Then the verdict is refused
    And the run counts as a failed attempt
```

### AC-145 — Un verdict laissé par un run précédent ne compte pas

- **Statut** : Validé
- **Vérifie** : UC-14, BR-105

```gherkin
@AC-145
Scenario: A run that writes no verdict is not credited with the verdict of an earlier run
  Given a verdict "nothing to report" left by an earlier run of the security agent of "m1"
  When the next run of the security agent ends without writing a verdict
  Then no verdict is read
    And that run counts as a failed attempt
```

### AC-146 — Un verdict que l'agent du run n'a pas rendu ne compte pas

- **Statut** : Validé
- **Vérifie** : UC-14, BR-106

```gherkin
@AC-146
Scenario: A verdict that the agent of the run did not return does not count
  Given a verdict for the run of the security agent of "m1" that this agent did not return
  When the verification reads the verdict
  Then the verdict does not count
    And "m1" is not verified
```

Ce critère ne s'exécute qu'une fois OD-17 tranchée : elle dira comment un verdict ou un avis se garantit. D'ici là, nunki ne fusionne rien (BR-106, BR-175).

### AC-147 — Un volet fait relire ce qui a changé, et les lots terminés restent acquis

- **Statut** : Validé
- **Vérifie** : UC-14, BR-107, BR-328

```gherkin
@AC-147
Scenario: A new commit voids the verdicts of its lot and leaves the completed lots alone
  Given the lot "L1" of "m1" completed on the commit "c1"
    And the lot "L2", "conform" and "nothing to report" on the commit "c2"
    And a volet of the coder that changes production code of "L2" in the commit "c3"
  When the verification resumes
  Then the gates and the mutation campaign are played again on "c3"
    And the code reviewer agent, then the security agent, read what changed since "c2"
    And no control of "L1" is played again
```

### AC-148 — Une porte rouge renvoie le lot au codeur en volet

- **Statut** : Validé
- **Vérifie** : UC-14, BR-108, BR-92

```gherkin
@AC-148
Scenario: A red battery sends the lot back to the coder as a volet and stops the steps after it
  Given the lot "L1" of "m1", with a bound of 3 volets per lot, none opened
  When the battery of "L1" is red
  Then neither the code reviewer agent nor the security agent is launched
    And "L1" goes back to the coder as volet 1
    And the follow-up file of "m1" holds the finding, dated
```

### AC-149 — Avec une borne de zéro volet, le premier rouge est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-14, BR-109, BR-180

```gherkin
@AC-149
Scenario: With a bound of zero volets the first red is a major problem
  Given the mission "m1" framed with a bound of 0 volets per lot
  When a gate of the lot "L1" is red
  Then "m1" is handed back to the human arbiter on a major problem that names the cause
    And no volet is opened
```

### AC-566 — Avec une borne de trois volets par lot, le quatrième rouge du lot rend la mission

- **Statut** : Validé
- **Vérifie** : UC-14, BR-109, BR-180

```gherkin
@AC-566
Scenario: The volets are counted per lot, and the red that follows the last one hands the mission back
  Given the mission "m1" framed with a bound of 3 volets per lot
    And the lot "L1" completed after 2 volets
    And the lot "L2" with all 3 of its volets spent
  When a gate of "L2" is red for the fourth time
  Then no volet is opened
    And "m1" is handed back to the human arbiter on a major problem that lists the four causes of "L2" side by side
```

### AC-150 — Les tours de sécurité épuisés ne vérifient pas une mission à constats

- **Statut** : Remplacé par AC-418 (2026-12-23, *Proposition IA* de l'analyste métier, lot Q, d'après BR-334 : plus de nombre de tours)
- **Vérifie** : UC-14, BR-110, BR-107

```gherkin
@AC-150
Scenario: The exhausted security rounds never verify a mission whose last round has findings
  Given the mission "m1" at the standard level, its security rounds spent, the last one with a "MEDIUM" finding
    And a volet of the coder after it, that touches only tests
  When the verification reaches the security step
  Then the security agent is not launched again
    And the report goes to the arbiter agent
    And "m1" is not verified
```

### AC-151 — Une mission sous-déclarée rend la porte de périmètre rouge

- **Statut** : Validé
- **Vérifie** : UC-14, BR-111

```gherkin
@AC-151
Scenario: A mission declared without a security agent that touches an authentication path is red
  Given the mission "m1" declared without a security agent
    And a project that reserves the path "auth/" to the security step
  When the coder of "m1" commits a change under "auth/"
  Then the perimeter gate is red
    And it says why
```

### AC-152 — Une campagne qui n'est pas allée au bout n'est pas verte

- **Statut** : Validé
- **Vérifie** : UC-14, BR-112

```gherkin
@AC-152
Scenario: A mutation campaign whose container vanished before it said it finished is not green
  Given the mutation campaign of "m1" whose container vanished before it said it finished
  When the mutation gate is played
  Then the mutation gate is not green
    And nothing is recorded for that campaign
    And a new campaign is due
```

### AC-153 — Une base d'avis absente est un problème majeur, sans rien consommer

- **Statut** : Validé
- **Vérifie** : UC-14, BR-93, BR-180

```gherkin
@AC-153
Scenario: A gate that cannot be played is a major problem that consumes nothing
  Given the advisory base of the project absent from the machine
  When the mechanical security gate of "m1" is played
  Then the gate is not green
    And "m1" is handed back to the human arbiter on a major problem, naming the gate, the reason and the remedy
    And no attempt and no volet is consumed
```

### AC-154 — Un scénario qui diffère de la spécification figée relance l'agent QA

- **Statut** : Validé
- **Vérifie** : UC-14, BR-114, BR-62, BR-95

```gherkin
@AC-154
Scenario: A scenario whose step differs from the frozen specification is a failed attempt of the QA agent
  Given the lot "L1" of "m1" that cites "AC-3"
    And a scenario of "AC-3" written by the QA agent with one step that differs from the frozen specification
  When the acceptance criteria of "m1" are executed
  Then the acceptance gate is red, naming "AC-3" and the step
    And the QA agent is launched again, with this reason
    And no correction lot is opened
```

### AC-575 — Un écart mineur de la code review va à l'agent arbitre

- **Statut** : Validé
- **Vérifie** : UC-14, BR-314, BR-115

```gherkin
@AC-575
Scenario: A deviation below HIGH goes to the arbiter agent and opens no volet by itself
  Given the lot "L1" of the mission "m1" at the standard level, its gates green
  When the code reviewer agent reports a single "LOW" deviation
  Then the deviation is submitted to the arbiter agent
    And no volet opens before its opinion
    And no human is awaited
```

### AC-576 — Un écart HIGH de la code review repart seul au codeur

- **Statut** : Validé
- **Vérifie** : UC-14, BR-115, BR-108

```gherkin
@AC-576
Scenario: A HIGH deviation goes back to the coder without anyone deciding
  Given the lot "L1" of the mission "m1" at the standard level, with a volet left
  When the code reviewer agent reports a "HIGH" deviation
  Then "L1" goes back to the coder in a volet, with the report as its cause
    And no opinion is asked of the arbiter agent
```

### AC-604 — Un écart mineur jugé acceptable laisse la vérification continuer

- **Statut** : Validé
- **Vérifie** : UC-14, BR-314, BR-174

```gherkin
@AC-604
Scenario: A deviation below HIGH judged acceptable is closed and the verification goes on
  Given a "LOW" deviation of the code review of the lot "L1" of "m1", submitted to the arbiter agent
  When the arbiter agent judges it acceptable with a reason
  Then the decision is kept with this reason, signed "nunki, on the opinion of the arbiter agent"
    And the verification of "m1" goes on
    And no volet opens
```

### AC-605 — Un écart mineur jugé à corriger ouvre un volet

- **Statut** : Validé
- **Vérifie** : UC-14, BR-314, BR-109

```gherkin
@AC-605
Scenario: A deviation below HIGH judged to be fixed goes back to the coder
  Given a "LOW" deviation of the code review of the lot "L1", submitted to the arbiter agent
    And a volet left to "L1"
  When the arbiter agent judges it to be fixed, with a reason
  Then "L1" goes back to the coder in a volet, with this reason as its cause
```

### AC-606 — Un écart HIGH jugé acceptable est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-14, BR-314, BR-180

```gherkin
@AC-606
Scenario: A HIGH deviation judged acceptable is not accepted and hands the mission back
  Given a "HIGH" deviation of the code review of the lot "L1" of "m1", sent back to the coder
    And the coder that contests this deviation with a reason
  When the arbiter agent judges this deviation acceptable
  Then the deviation is not accepted
    And "m1" is handed back to the human arbiter on a major problem that names the deviation
```

### AC-155 — Une mission sans spécification n'exécute aucun critère et s'arrête à la pull request

- **Statut** : Validé
- **Vérifie** : UC-14, BR-114, BR-84, BR-85

```gherkin
@AC-155
Scenario: A mission without a specification has no acceptance step and goes no further than the pull request
  Given a project whose declared delivery goes up to the merge
    And the mission "m1" started without a specification
  When "m1" is verified
  Then the summary says the acceptance step absent by validated declaration
    And the follow-up of "m1" shows that it has no specification
    And nunki opens the feature pull request of "m1" and merges nothing
```

### AC-156 — Un fournisseur réel pris ne lance pas l'agent QA

- **Statut** : Validé
- **Vérifie** : UC-14, BR-116

```gherkin
@AC-156
Scenario: A QA agent whose real provider is taken by another mission is not launched
  Given the real provider "payment" taken by the mission "m2"
    And the QA agent of "m1", which declares "payment", due
  When the verification reaches the QA step
  Then the QA agent of "m1" is not launched
    And nunki says that "m2" holds "payment"
    And no attempt is consumed
```

### AC-157 — Deux missions ne prennent pas ensemble un fournisseur libre

- **Statut** : Validé
- **Vérifie** : UC-14, BR-116

```gherkin
@AC-157
Scenario: Two missions due at the same time never both take a free real provider
  Given the real provider "payment" free
    And the QA agents of "m1" and "m2", which both declare "payment", due
  When their monitors verify them at the same time
  Then exactly one QA agent is launched
```

### AC-158 — Un service qui fixe ses données sans être déclaré partagé n'est pas levé

- **Statut** : Validé
- **Vérifie** : UC-14, BR-117, BR-180

```gherkin
@AC-158
Scenario: The services are not lifted when a service fixes the name of its data without being declared shared
  Given a project service "db" that fixes the name of its own data
    And "db" was declared shared when "m1" started, and the human has withdrawn that declaration since
    And the coder of "m1" due on the lot "L2"
  When the verification of "m1" has to lift its services
  Then no service is lifted
    And "m1" is handed back to the human arbiter on a major problem without consuming an attempt
    And the hand-back names "db", its data and the two remedies
```

### AC-159 — Le moniteur fait avancer la mission sans la session HQ

- **Statut** : Validé
- **Vérifie** : UC-14, BR-118

```gherkin
@AC-159
Scenario: The monitor advances the mission at night without the HQ session
  Given the run of the lot "L1" of "m1" in progress
    And the HQ session closed
  When that run ends
  Then the monitor of "m1" calls the verification
    And the gates of the lot "L1" are played
```

### AC-160 — Une mission retenue ne lance aucune campagne

- **Statut** : Validé
- **Vérifie** : UC-14, BR-119

```gherkin
@AC-160
Scenario: A held mission launches no mutation campaign even when one is due
  Given the mission "m1" held by "Arnaud" with the reason "wait for the schema"
    And the other gates of the lot "L1" green and its mutation campaign due
  When the monitor calls the verification of "m1"
  Then no campaign and no run is launched
    And the verification shows the hold, its reason and "Arnaud"
```

### AC-161 — Un prototype ne doit ni mutation, ni code review, ni QA, ni contrôle de sécurité

- **Statut** : Validé
- **Vérifie** : UC-14, BR-111, BR-112, BR-323, BR-334

```gherkin
@AC-161
Scenario: A prototype mission owes no mutation campaign and none of the agents that judge
  Given the mission "m1" at the prototype level, its only lot finished by the coder
  When its controls are played
  Then no mutation campaign is launched
    And neither the code reviewer agent, the QA agent nor the security agent is launched
    And the summary says each of them absent by validated declaration
```

### AC-162 — Une demande de décision valide ne rend pas la mission

- **Statut** : Validé
- **Vérifie** : UC-14, BR-95, BR-184

```gherkin
@AC-162
Scenario: A lot finished except survivors whose outcome the coder cannot give goes to the arbiter agent
  Given the coder of "m1" that says the lot "L3" finished except survivors whose outcome it cannot give
  When the verification reads that run back
  Then those survivors are submitted to the arbiter agent
    And "m1" is not handed back to a human
    And no attempt is consumed
```

### AC-163 — Un rapport de sécurité bloquant renvoie le lot au codeur, sans attendre personne

- **Statut** : Validé
- **Vérifie** : UC-14, BR-108, BR-188, BR-334

```gherkin
@AC-163
Scenario: A blocking finding of the security agent sends the lot back to the coder without waiting for anyone
  Given the lot "L1" of the mission "m1" at the standard level, with a volet left
    And the security agent that reports a "HIGH" finding on the head commit of "L1"
  When the verification reads the verdict
  Then "L1" goes back to the coder as a volet, with the report as cause
    And no human is awaited
    And "L1" is not completed
```

### AC-164 — Suivre une mission ne change rien et passe pendant une vérification

- **Statut** : Validé
- **Vérifie** : UC-15, BR-120

```gherkin
@AC-164
Scenario: Following a mission while a verification holds its slot answers at once and changes nothing
  Given a verification of the mission "m1" in progress in the slot "s1"
  When the human asks where "m1" stands
  Then the answer comes without waiting
    And the state of "m1" does not change
```

### AC-165 — Le suivi nomme l'arbitre humain attendu et le geste

- **Statut** : Validé
- **Vérifie** : UC-15, BR-121

```gherkin
@AC-165
Scenario: The status of a mission handed back names the human arbiter and the gesture awaited
  Given the mission "m1" whose human arbiter is "Arnaud"
    And "m1" handed back on a major problem because the attempts of the lot "L2" are spent
  When the human asks where "m1" stands
  Then the line says "Arnaud" is awaited to resume "m1"
    And it says why
```

### AC-166 — Une fenêtre que le harnais ne mesure pas est dite non mesurée

- **Statut** : Validé
- **Vérifie** : UC-15, BR-122

```gherkin
@AC-166
Scenario: A window the harness does not measure is shown as not measured, never zero
  Given an account whose harness returns no measure of its windows
  When the human asks where "m1" stands
  Then the windows of the account are shown as not measured
    And no window is shown at 0 percent
```

### AC-167 — Un état illisible n'est jamais lu comme « rien en cours »

- **Statut** : Validé
- **Vérifie** : UC-15, BR-123

```gherkin
@AC-167
Scenario: A state that cannot be read is never shown as nothing in progress
  Given the state of "m1" that cannot be read
  When the human asks where "m1" stands
  Then the answer names the state file and the reason
    And it does not say that no run is in progress
```

### AC-168 — Un moteur de conteneurs muet rend l'état du run inconnu

- **Statut** : Validé
- **Vérifie** : UC-15, BR-123, BR-19

```gherkin
@AC-168
Scenario: A run is shown as unknown when the container engine does not answer
  Given the mission "m1" with a run in progress
    And the container engine does not answer
  When the human asks where "m1" stands
  Then the run is shown as unknown, never dead or finished
```

### AC-169 — Un run gelé est dit gelé

- **Statut** : Validé
- **Vérifie** : UC-15, BR-134

```gherkin
@AC-169
Scenario: A frozen run is shown as frozen, never as running or stalled
  Given the run of "m1" frozen by the human
  When the human asks where "m1" stands
  Then the run is shown as frozen
```

### AC-170 — Un moniteur arrêté sur une erreur a sa propre sortie

- **Statut** : Validé
- **Vérifie** : UC-15, BR-124

```gherkin
@AC-170
Scenario: A monitor stopped on a gate that cannot be played has its own exit, not that of another major problem
  Given the monitor of "m1" stopped on a gate that cannot be played
  When the human waits for the next stop of "m1"
  Then the wait ends with the exit of a monitor stopped on an error, with the reason
    And not with the exit of another major problem
```

### AC-171 — Aucun moniteur hors d'un arrêt est un arrêt à part

- **Statut** : Validé
- **Vérifie** : UC-15, BR-124

```gherkin
@AC-171
Scenario: A mission at the coding step with no monitor and no campaign in flight is reported as unattended
  Given the mission "m1" at the coding step, with no monitor and no campaign in flight
  When the human waits for the next stop of "m1"
  Then the wait ends with its own exit, saying that nothing advances "m1"
```

### AC-172 — Une mission déjà à un arrêt rend l'attente tout de suite

- **Statut** : Validé
- **Vérifie** : UC-15, BR-124

```gherkin
@AC-172
Scenario: Waiting for a verified mission ends at once with the exit of a verified mission
  Given a project without a declared delivery
    And the mission "m1" verified
  When the human waits for the next stop of "m1"
  Then the wait ends at once with the exit of a verified mission that awaits the push order
```

### AC-173 — Le délai d'attente passé rend sa propre sortie

- **Statut** : Validé
- **Vérifie** : UC-15, BR-124

```gherkin
@AC-173
Scenario: A wait whose deadline passes ends with its own exit and changes nothing
  Given the mission "m1" still working
    And a wait of one hour for the next stop of "m1"
  When the hour passes
  Then the wait ends with the exit of a passed deadline
    And nothing changes in the state of "m1"
```

### AC-174 — Le mot ancien du moniteur n'est pas pris pour l'état présent

- **Statut** : Validé
- **Vérifie** : UC-15, BR-125

```gherkin
@AC-174
Scenario: The wait ignores a monitor word said on an older revision of the state
  Given the monitor of "m1" stopped on an error at the revision 12
    And a verification that wrote the revision 13 of the state of "m1"
  When the human waits for the next stop of "m1"
  Then the wait does not end with the old error
    And it reads the present state of "m1"
```

### AC-175 — Le texte écrit par un agent est montré échappé

- **Statut** : Validé
- **Vérifie** : UC-15, BR-126

```gherkin
@AC-175
Scenario: A control character in a finding written by an agent is shown visible
  Given a finding of the security agent of "m1" that carries a control character
  When the human asks where "m1" stands
  Then the control character is shown visible
    And the line of nunki stays whole
```

### AC-176 — Une ligne du journal que le système ne sait pas lire est gardée et marquée

- **Statut** : Validé
- **Vérifie** : UC-15, BR-127

```gherkin
@AC-176
Scenario: A log line nunki cannot read is kept and marked
  Given the log of a run of "m1" with one line nunki cannot read
  When the human asks for the log of that run
  Then that line is kept
    And it is marked as unreadable
```

### AC-177 — Une consigne est déposée pour le run suivant du codeur

- **Statut** : Validé
- **Vérifie** : UC-17, BR-129

```gherkin
@AC-177
Scenario: An instruction left during a run is read by the next run of the coder, not by a judging agent
  Given the run of the coder on the lot "L1" of "m1" in progress
  When the human leaves the instruction "do not touch the billing module"
  Then the follow-up file of "m1" holds the instruction, dated and signed
    And the code reviewer agent of "L1" does not receive it
    And the next run of the coder reads it
```

### AC-178 — Une consigne vide est refusée

- **Statut** : Validé
- **Vérifie** : UC-17, BR-129

```gherkin
@AC-178
Scenario: An empty instruction is refused
  Given the mission "m1" started
  When the human leaves an empty instruction
  Then the instruction is refused
    And nothing is added to the follow-up file of "m1"
```

### AC-179 — Une retenue sans raison est refusée

- **Statut** : Validé
- **Vérifie** : UC-17, BR-130

```gherkin
@AC-179
Scenario: A hold without a reason is refused and interrupts nothing
  Given the run of the lot "L2" of "m1" in progress
  When the human holds "m1" without a reason, asking to interrupt at once
  Then the hold is refused
    And the run of "L2" is not interrupted
```

### AC-180 — Une retenue qui interrompt le tour, puis la reprise, ne coûte aucune tentative

- **Statut** : Validé
- **Vérifie** : UC-17, BR-131, BR-133, BR-136

```gherkin
@AC-180
Scenario: A hold that interrupts the turn records the hold and costs no attempt on resume
  Given the run of the lot "L2" of "m1", attempt 1, in progress
  When the human holds "m1" with the reason "wait for the schema", asking to interrupt at once
    And the human resumes "m1"
  Then the hold was recorded with its reason and its author
    And the agent was asked to end its turn cleanly
    And the lot "L2" is launched again at the attempt 1
```

### AC-181 — Une retenue est enregistrée même quand l'interruption échoue

- **Statut** : Validé
- **Vérifie** : UC-17, BR-131

```gherkin
@AC-181
Scenario: A hold asking to interrupt a frozen run is recorded although the turn is not interrupted
  Given the run of "m1" frozen
  When the human holds "m1" with a reason, asking to interrupt at once
  Then the hold is recorded
    And nunki says the turn could not be interrupted, and why
```

### AC-182 — Une vérification qui écrit l'état n'efface pas une retenue

- **Statut** : Validé
- **Vérifie** : UC-17, BR-132

```gherkin
@AC-182
Scenario: A hold recorded while a verification writes the state survives that write
  Given a verification of "m1" that reads back a run and is about to record its transition
  When the human holds "m1" with a reason at the same moment
  Then the hold is still in the state of "m1" once the verification ends
    And no run is launched
```

### AC-183 — Le gel passe pendant une vérification et suspend tout le slot

- **Statut** : Validé
- **Vérifie** : UC-17, BR-128, BR-134

```gherkin
@AC-183
Scenario: Freezing an agent while a verification holds the slot freezes the whole slot at once
  Given the run of the lot "L1" of "m1" in progress
    And a verification of "m1" that holds its slot
  When the human freezes the agent of "m1"
  Then the agent, its proof and the firewall are frozen as they are
    And the freeze did not wait for the verification
```

### AC-184 — Le frein d'urgence tue l'agent, retient la mission, et le lot est une tentative échouée

- **Statut** : Validé
- **Vérifie** : UC-17, BR-135

```gherkin
@AC-184
Scenario: The emergency brake kills the agent at once, holds the mission and fails the current attempt
  Given the run of the lot "L2" of "m1", attempt 1, in progress
  When the human pulls the emergency brake of "m1"
  Then the container of the agent is killed at once
    And the attempt 1 of "L2" is failed
    And "m1" is held, with the emergency brake as its reason
    And no run of "m1" is launched until the human resumes it
    And the committed work of "m1" stays
```

### AC-185 — Le frein d'urgence sans run est refusé

- **Statut** : Validé
- **Vérifie** : UC-17, BR-135

```gherkin
@AC-185
Scenario: Braking a mission with no run is refused
  Given the mission "m1" with no run
  When the human pulls the emergency brake of "m1"
  Then the brake is refused
    And nunki says there is no run
```

### AC-186 — Un frein d'urgence que le moteur n'exécute pas le dit

- **Statut** : Validé
- **Vérifie** : UC-17, BR-135, BR-19, BR-131

```gherkin
@AC-186
Scenario: An emergency brake the container engine does not carry out says it failed
  Given the run of "m1" in progress
    And the container engine does not answer
  When the human pulls the emergency brake of "m1"
  Then nunki says the brake failed
    And it does not say the agent was killed
    And "m1" is held
    And no attempt of "m1" is counted as failed
```

### AC-187 — La reprise dégèle une mission gelée là où elle était

- **Statut** : Validé
- **Vérifie** : UC-17, BR-136

```gherkin
@AC-187
Scenario: Resuming a frozen mission unfreezes it exactly where it was
  Given the run of the lot "L1" of "m1" frozen
  When the human resumes "m1"
  Then the containers of the slot of "m1" are unfrozen
    And the run of "L1" goes on from where it was
```

### AC-188 — Une reprise sans rien à lever ne change rien

- **Statut** : Validé
- **Vérifie** : UC-17, BR-136

```gherkin
@AC-188
Scenario: Resuming a mission neither held nor frozen says so and changes nothing
  Given the mission "m1" neither held nor frozen
  When the human resumes "m1"
  Then nunki says there was nothing to lift
    And nothing changes in the state of "m1"
```

### AC-189 — Une retenue sans interruption laisse le run aller à sa fin

- **Statut** : Validé
- **Vérifie** : UC-17, BR-119

```gherkin
@AC-189
Scenario: A hold without interruption lets the current run finish and launches nothing after it
  Given the run of the lot "L1" of "m1" in progress
  When the human holds "m1" with a reason, without asking to interrupt
  Then the run of "L1" is not interrupted
    And once it ends, it is read back
    And no other run is launched
```

### AC-190 — Un service qui fixe ses données sans être déclaré partagé empêche le démarrage

- **Statut** : Validé
- **Vérifie** : UC-14, UC-10, BR-117

```gherkin
@AC-190
Scenario: A mission does not start when a service fixes the name of its data without being declared shared
  Given a project service "db" that fixes the name of its own data, not declared shared
  When the human starts the mission "m1"
  Then "m1" does not start, and no run is launched
    And the system names "db", its data and the two remedies
```

### AC-191 — Après le frein d'urgence, la reprise relance le lot à la tentative suivante

- **Statut** : Validé
- **Vérifie** : UC-17, BR-135, BR-136

```gherkin
@AC-191
Scenario: Resuming after the emergency brake launches the lot again at the next attempt from the last checkpoint
  Given the mission "m1" held by the emergency brake
    And the attempt 1 of the lot "L2" failed by the brake
  When the human resumes "m1"
  Then the hold of "m1" is lifted
    And the lot "L2" is launched again at the attempt 2
    And the run starts from the last checkpoint written
```

### AC-343 — Du code de production changé après le contrôle de sécurité d'un lot est contrôlé de nouveau

- **Statut** : Validé
- **Vérifie** : UC-14, BR-204, BR-107

```gherkin
@AC-343
Scenario: A volet that changes production code gets the change controlled by the security agent
  Given the security control of the lot "L1" played with "nothing to report" on "c1"
    And a volet opened for a red counter-proof, in which the coder changes production code in "c2"
  When the verification reaches the security step
  Then the security agent is launched on "c2", for what changed since "c1"
    And "c2" is not named as not attacked by the security agent
```

### AC-569 — Un volet qui ne touche que des tests ne rejoue pas la sécurité

- **Statut** : Validé
- **Vérifie** : UC-14, BR-204, BR-107

```gherkin
@AC-569
Scenario: A volet that touches only tests opens no other security control in its lot
  Given the security control of the lot "L1" played with "nothing to report" on "c1"
    And a volet opened for a red counter-proof, in which the coder commits only tests in "c2"
  When the verification reaches the security step
  Then the security agent is not launched
    And "c2" is named as not attacked by the security agent
```

### AC-362 — Au niveau standard, un survivant sans issue ne rend pas la porte rouge à lui seul

- **Statut** : Validé
- **Vérifie** : UC-14, BR-112

```gherkin
@AC-362
Scenario: At the standard level a survivor without an outcome is counted and does not turn the mutation gate red
  Given the mission "m1" at the standard level with a mutation threshold of 80 percent
    And its campaign with 90 percent of the mutants killed and the survivor "m-7" without an outcome
  When the mutation gate is played
  Then the mutation gate is green
    And its note counts "m-7" as a survivor without an outcome
```

### AC-363 — Un problème majeur est notifié avec la mission, le cas, la cause et les gestes

- **Statut** : Validé
- **Vérifie** : UC-16, BR-209, BR-211, BR-213, BR-218

```gherkin
@AC-363
Scenario: A major problem is notified through the channel the project declared
  Given the project "p1" with a declared notification channel
    And the mission "m1" of "p1" whose human arbiter is "Arnaud"
  When "m1" is handed back on a major problem because the attempts of the lot "L2" are spent
  Then one message is sent through the declared channel
    And it names "p1", "m1", the bound reached on "L2" and "Arnaud" as awaited
    And it names the possible gestures
    And the status of "m1" says the notification was accepted by the channel, with the time
```

### AC-364 — Une livraison qui s'arrête à la pull request est notifiée une fois

- **Statut** : Validé
- **Vérifie** : UC-16, BR-209, BR-190

```gherkin
@AC-364
Scenario: A delivery that ends at the pull request is notified once, without being a major problem
  Given a declared delivery that stops at the pull request
    And the mission "m1" verified
  When nunki has opened the feature pull request of "m1"
  Then one message says that "m1" awaits its merge, with the address of that pull request
    And no message was sent for the lots
    And "m1" is not on a major problem
```

### AC-365 — Une mission vérifiée qui attend l'ordre de pousser est notifiée

- **Statut** : Validé
- **Vérifie** : UC-16, BR-209, BR-190

```gherkin
@AC-365
Scenario: A verified mission without a declared delivery is notified as awaiting the push order
  Given a project without a declared delivery
  When the mission "m1" is verified
  Then one message says that "m1" awaits the order to push
    And nothing is sent to the forge
```

### AC-366 — Une pull request fermée sans fusion est notifiée

- **Statut** : Validé
- **Vérifie** : UC-16, BR-209, BR-196

```gherkin
@AC-366
Scenario: A pull request closed without a merge is notified
  Given the feature pull request of "m1" waiting for its checks
    And someone who closed it without merging
  When the delivery of "m1" reads its pull requests again
  Then the delivery stops
    And one message says that the feature pull request of "m1" was closed without a merge
```

### AC-367 — Une limite atteinte est notifiée comme un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-16, BR-209

```gherkin
@AC-367
Scenario: A limit of the mission that is reached is notified as a major problem
  Given the mission "m1" with a run in progress
  When "m1" is handed back on a major problem because its token budget is reached
  Then one message says that "m1" reached its token budget
```

### AC-368 — Une attente que nunki lève seul n'est pas notifiée

- **Statut** : Validé
- **Vérifie** : UC-16, BR-210

```gherkin
@AC-368
Scenario: Waiting for a window of the account to reset notifies nobody
  Given a window of the account beyond its threshold
  When the mission "m1" waits for its reset
  Then no notification is due for "m1"
    And no message is sent
```

### AC-369 — Une retenue demandée par un humain n'est pas notifiée

- **Statut** : Validé
- **Vérifie** : UC-16, BR-210

```gherkin
@AC-369
Scenario: A hold asked for by a human notifies nobody
  Given the mission "m1" in progress
  When the HQ session holds "m1" with a reason, on the order of "Arnaud"
  Then "m1" is held
    And no notification is due for "m1"
```

### AC-370 — Le message d'un constat de sécurité n'en dit aucun détail

- **Statut** : Validé
- **Vérifie** : UC-16, BR-212

```gherkin
@AC-370
Scenario: The message about a security finding gives no detail, even when the project publishes details
  Given a project that chose to publish the detail of findings in its pull requests
    And a finding of "m1" above the declared level that the arbiter agent judges acceptable
  When "m1" is handed back on a major problem
  Then the message says that a security finding of "m1" awaits a ruling
    And it gives no title, severity, file, count or opinion
```

### AC-371 — Un texte d'agent ou d'outil n'entre jamais dans un message

- **Statut** : Validé
- **Vérifie** : UC-16, BR-212

```gherkin
@AC-371
Scenario: A text written by a tool or an agent never enters a message
  Given a gate of "m1" that could not be played, whose tool printed the text "T"
    And a hand-back note of the coder that contains the text "U"
  When the stop of "m1" is notified
  Then the message names the gate in the words of nunki
    And it contains neither "T" nor "U"
```

### AC-372 — Un canal corrigé pendant la mission sert à l'essai suivant

- **Statut** : Validé
- **Vérifie** : UC-16, BR-213, BR-217

```gherkin
@AC-372
Scenario: A channel replaced during a mission is used at the next try
  Given a notification of "m1" due, whose first try through the channel "a" failed
  When the decider declares the channel "b" in place of "a"
    And the next try comes
  Then the message is sent through "b"
    And nothing more is sent through "a"
```

### AC-373 — Sans canal de notification, le démarrage est refusé

- **Statut** : Validé
- **Vérifie** : UC-10, UC-16, BR-214

```gherkin
@AC-373
Scenario: A mission of a project without a notification channel does not start
  Given a project that declares no notification channel
  When the human starts the mission "m1"
  Then the start is refused, saying how to declare a channel
    And "m1" is not started, with no frame frozen, no slot and no run
```

### AC-374 — Un canal retiré pendant la mission laisse la notification due, et cela se voit

- **Statut** : Validé
- **Vérifie** : UC-16, UC-15, BR-214, BR-217, BR-218

```gherkin
@AC-374
Scenario: A channel withdrawn during a mission stops nothing, and leaves the notification due until one is declared
  Given the mission "m1" started, and the notification channel withdrawn from the project configuration since
  When "m1" is handed back on a major problem
  Then no message is sent
    And the status of "m1" says the notification is due, and that no channel is declared
    And a channel declared before the ceiling of the tries carries the message at the next try
```

### AC-375 — Une notification coupée avant l'envoi part à la reprise

- **Statut** : Validé
- **Vérifie** : UC-16, BR-215

```gherkin
@AC-375
Scenario: A notification interrupted before it is sent leaves when the system resumes
  Given the stop of "m1" recorded with its notification due
    And the process that sends it killed before the sending
  When the verification of "m1" is asked for again and the stop still holds
  Then the message is sent
```

### AC-376 — Une notification coupée après l'envoi repart, et dit le même arrêt

- **Statut** : Validé
- **Vérifie** : UC-16, BR-215, BR-211

```gherkin
@AC-376
Scenario: A notification interrupted between the sending and its record is sent again for the same stop
  Given a message of "m1" accepted by the channel
    And the system interrupted before it recorded the acceptance
  When the system resumes and the stop still holds
  Then the message is sent again
    And both messages identify the same stop
```

### AC-377 — Une machine en veille notifie à son réveil

- **Statut** : Validé
- **Vérifie** : UC-16, BR-215, BR-217

```gherkin
@AC-377
Scenario: A machine that slept past the ceiling makes at least one try when it wakes
  Given a notification of "m1" due after one failed try
    And the machine asleep until the ceiling of the tries has passed
  When the machine wakes and the stop still holds
  Then at least one try is made before the notification is given up
```

### AC-378 — Un état illisible est notifié quand même

- **Statut** : Validé
- **Vérifie** : UC-16, BR-215, BR-209

```gherkin
@AC-378
Scenario: A monitor stopped by a state it cannot read still notifies
  Given a state of "m1" that cannot be read
  When the monitor of "m1" stops because of it
  Then a message says that the state of "m1" cannot be read
    And it names no other cause
```

### AC-379 — Deux processus qui voient le même arrêt n'en notifient qu'un

- **Statut** : Validé
- **Vérifie** : UC-16, BR-216

```gherkin
@AC-379
Scenario: Two processes that see the same stop at the same time send one message
  Given the monitor of "m1" and a verification of "m1" that see the same stop at the same time
  When the stop is notified without an interruption
  Then exactly one message is sent for that stop
```

### AC-380 — Deux missions arrêtées ensemble ont chacune leur message

- **Statut** : Validé
- **Vérifie** : UC-16, BR-216

```gherkin
@AC-380
Scenario: Two missions that stop at the same time are notified separately
  Given the missions "m1" and "m2" that stop on a major problem at the same time
    And the channel that does not answer for "m1"
  When both stops are notified
  Then the message of "m2" is sent without waiting for that of "m1"
    And the notification of "m1" is still due
```

### AC-381 — Un nouvel arrêt pour la même cause est notifié de nouveau

- **Statut** : Validé
- **Vérifie** : UC-16, BR-216

```gherkin
@AC-381
Scenario: A mission resumed and stopped again for the same cause is notified again
  Given a stop of "m1" already notified
    And "m1" resumed since
  When "m1" stops again for the same cause
  Then a new message is sent
    And it identifies another stop than the first
```

### AC-382 — Un échec bref du canal est rattrapé

- **Statut** : Validé
- **Vérifie** : UC-16, BR-217, BR-221

```gherkin
@AC-382
Scenario: A channel that fails once is tried again by the monitor, which then stops
  Given the HQ session closed and "m1" handed back on a major problem
    And the channel that fails at the first try
  When the channel accepts the second try
  Then the notification is recorded as accepted
    And the monitor of "m1" stops only after that record
    And no other message is sent
```

### AC-383 — Un canal muet jusqu'au plafond laisse la mission telle quelle, et cela se voit

- **Statut** : Validé
- **Vérifie** : UC-16, UC-15, BR-217, BR-218, BR-219

```gherkin
@AC-383
Scenario: A channel silent up to the ceiling gives the notification up and changes nothing in the mission
  Given "m1" handed back on a major problem
    And the channel that never answers
  When the ceiling of the tries passes
  Then the notification is given up, and never said accepted
    And the status of "m1" says nobody was told, and why
    And "m1" is still handed back on the same major problem
    And no attempt, no volet and no new major problem is recorded
```

### AC-384 — Une configuration illisible n'est pas une absence de canal

- **Statut** : Validé
- **Vérifie** : UC-16, BR-217, BR-214

```gherkin
@AC-384
Scenario: A project configuration that cannot be read at sending time is a failed try, not a missing channel
  Given a notification of "m1" due
    And a project configuration that cannot be read
  When the system tries to send the message
  Then the try is recorded as failed, with the reason
    And the project is not said to be without a channel
    And the notification is still due
```

### AC-385 — Un décideur qui ne réagit pas laisse la mission arrêtée

- **Statut** : Validé
- **Vérifie** : UC-16, BR-219, BR-216

```gherkin
@AC-385
Scenario: A decider who never reacts leaves the mission stopped and nothing is decided for them
  Given a stop of "m1" whose message the channel accepted
  When the verification of "m1" passes again and no gesture was made
  Then "m1" stays at the same stop
    And nothing is accepted, pushed, merged or closed
    And the message is not sent again
```

### AC-386 — Une réponse venue par le canal n'est pas un geste

- **Statut** : Validé
- **Vérifie** : UC-16, BR-219

```gherkin
@AC-386
Scenario: An answer that comes through the channel is never a gesture on the mission
  Given a stop of "m1" already notified
  When the channel returns the text "resume m1"
  Then "m1" stays at the same stop
    And no run is launched
```

### AC-387 — Un geste passe pendant l'envoi, et n'est pas effacé

- **Statut** : Validé
- **Vérifie** : UC-16, BR-219

```gherkin
@AC-387
Scenario: A gesture made while the message is being sent passes and is not erased
  Given a message of "m1" being sent
  When the human arbiter resumes "m1"
  Then the gesture is not refused because of the sending
    And the record of the sending leaves "m1" resumed
```

### AC-388 — Un arrêt levé avant l'essai suivant n'est plus notifié

- **Statut** : Validé
- **Vérifie** : UC-16, BR-220

```gherkin
@AC-388
Scenario: A stop lifted before the next try is not notified
  Given a notification of "m1" due after one failed try
    And "m1" resumed by the human arbiter
  When the next try comes
  Then no message is sent
    And the notification has no object any more
```

### AC-389 — Sans moniteur, la vérification notifie elle-même

- **Statut** : Validé
- **Vérifie** : UC-16, UC-14, BR-221

```gherkin
@AC-389
Scenario: A verification that finds a stop while the monitor is switched off sends the message itself
  Given the monitor of "m1" switched off by the decider
  When a verification finds "m1" on a major problem
  Then the verification makes one try to send the message
    And it says the result
    And the notification stays due if the try failed
```

### AC-390 — Un moniteur qui s'arrête sur une erreur le notifie d'abord

- **Statut** : Validé
- **Vérifie** : UC-16, BR-209, BR-221

```gherkin
@AC-390
Scenario: A monitor that stops on an error notifies it before it stops
  Given the monitor of "m1" that meets an error it cannot get past
  When it is about to stop
  Then a message says that nothing advances "m1" any more
    And the monitor stops once the notification is settled
```

### AC-391 — Un moniteur disparu est dit tel au suivi

- **Statut** : Validé
- **Vérifie** : UC-16, UC-15, BR-222

```gherkin
@AC-391
Scenario: A monitor that vanished is shown, with the notification still due
  Given a stop of "m1" whose notification is due
    And the monitor of "m1" vanished before the sending
  When the human asks, before nunki has launched it again, where "m1" stands
  Then the status says that no monitor is watching and that a notification is still due
    And following "m1" sent nothing
```

### AC-392 — La notification restée due part quand nunki relance le moniteur

- **Statut** : Validé
- **Vérifie** : UC-16, BR-225, BR-215

```gherkin
@AC-392
Scenario: A notification left due by a vanished monitor leaves once nunki has launched the monitor again
  Given a stop of "m1" whose notification is due
    And the monitor of "m1" vanished before the sending
    And no human who acts on "m1"
  When nunki has launched the monitor again and the stop still holds
  Then the message is sent
```

### AC-393 — Un échec du canal se montre sans son secret

- **Statut** : Validé
- **Vérifie** : UC-16, UC-15, BR-212, BR-218

```gherkin
@AC-393
Scenario: A failure of the channel is shown without the secret that gives access to it
  Given a channel reached with the secret "S"
    And the channel that fails and returns a text containing "S"
  When the human asks where "m1" stands
  Then the status says that the try failed
    And neither the status nor the log of nunki contains "S"
    And no message contains "S"
```

### AC-404 — Tours épuisés, la fusion de la base par le codeur est attaquée une fois

- **Statut** : Remplacé par AC-624 (2026-12-23, *Proposition IA* de l'analyste métier, lot Q, d'après Q2.92 : la base s'intègre avant le contrôle complet, qui juge le tout)
- **Vérifie** : UC-14, UC-23, BR-204, BR-206, BR-110

```gherkin
@AC-404
Scenario: With the security rounds spent, the merge of the base by the coder is attacked by one added round
  Given the mission "m1" at the standard rigor, its security round played
    And the coder that merged the base after a conflict, in a volet, as "c7"
  When the verification reaches the security step
  Then the security agent is launched once, on "c7"
    And the state of "m1" records that this added round is played
    And "c7" is not named as not attacked by the security agent
```

### AC-405 — La correction d'un constat trouvé sur une fusion reçoit un tour ajouté

- **Statut** : Remplacé par AC-343 (2026-12-23, *Proposition IA* de l'analyste métier, lot Q : plus de tour propre à une fusion)
- **Vérifie** : UC-14, UC-19, BR-204, BR-188

```gherkin
@AC-405
Scenario: A fix of a finding of the round of a merge gets an added round of its own
  Given the mission "m1" at the standard rigor, its only round played
    And the added round of the merge "c7" that reported a "HIGH" finding, with a volet left
  When the coder fixes it in production code, in the commit "c8"
  Then the security agent is launched once on "c8" when the verification reaches the security step
```

### AC-406 — Un second conflit ouvre un second volet, avec son propre tour

- **Statut** : Remplacé par AC-627 (2026-12-23, *Proposition IA* de l'analyste métier, lot Q, d'après Q2.93 d : un conflit venu après la vérification ouvre un lot de correction)
- **Vérifie** : UC-14, UC-23, BR-204, BR-109

```gherkin
@AC-406
Scenario: A later conflict is a new volet with its own security round
  Given the round of the merge "c7" of "m1" played with nothing to report
    And the base that moved on again, in conflict with "c7"
  When a volet is left and the coder merges the base as "c9"
  Then the security agent is launched once on "c9"
```

### AC-407 — Une interruption ne rejoue pas un contrôle de sécurité conclu

- **Statut** : Validé
- **Vérifie** : UC-14, BR-204, BR-89

```gherkin
@AC-407
Scenario: An interruption never plays a concluded security control again
  Given the security control of the lot "L1" concluded and recorded on "c1"
    And the machine that goes to sleep right after
  When the verification of "m1" resumes
  Then the security agent is not launched again on "c1"
```

### AC-410 — Une configuration illisible refuse le démarrage sans se dire une absence de canal

- **Statut** : Validé
- **Vérifie** : UC-10, BR-214

```gherkin
@AC-410
Scenario: A project configuration that cannot be read refuses the start, and is not said to lack a channel
  Given a project configuration that cannot be read
  When the decider starts the mission "m1"
  Then the start is refused, saying that the configuration cannot be read
    And the refusal does not say that no channel is declared
    And "m1" is not started
```

### AC-411 — Un moniteur disparu est relancé après un redémarrage de la machine, sans geste

- **Statut** : Validé
- **Vérifie** : UC-14, UC-16, BR-225, BR-118

```gherkin
@AC-411
Scenario: A monitor lost to a restart of the machine is launched again without any gesture
  Given a run of the mission "m1" in progress, and the HQ session closed
    And the machine that restarts
  When the machine is back and nobody does anything about "m1"
  Then the monitor of "m1" is launched again by nunki
    And the interrupted run is played again
    And no attempt and no volet is consumed
```

### AC-412 — Un moniteur coupé par le décideur n'est pas relancé

- **Statut** : Validé
- **Vérifie** : UC-14, BR-225, BR-222

```gherkin
@AC-412
Scenario: A monitor switched off by the decider is not launched again, even after a restart
  Given the monitor of "m1" switched off by the decider
  When the machine restarts
  Then nunki does not launch the monitor of "m1"
    And the status of "m1" says that the monitor is switched off, not vanished
```

### AC-413 — Une mission n'a jamais deux moniteurs

- **Statut** : Validé
- **Vérifie** : UC-14, BR-225, BR-118

```gherkin
@AC-413
Scenario: A mission never has two monitors
  Given the monitor of "m1" vanished
  When nunki launches it again at the same time as a verification of "m1" does
  Then exactly one monitor watches "m1"
```

### AC-414 — Sans réponse sûre sur le moniteur, aucun second n'est lancé

- **Statut** : Validé
- **Vérifie** : UC-14, BR-225, BR-222

```gherkin
@AC-414
Scenario: While nunki cannot tell whether the monitor lives, it launches no second one
  Given a monitor of "m1" of which nunki cannot tell whether it lives
  When nunki looks at the monitors
  Then no second monitor of "m1" is launched
    And the status of "m1" says that this is not known
    And nunki looks again later
```

### AC-415 — Un moniteur qui disparaît à chaque relance est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-14, UC-16, BR-225, BR-180, BR-209

```gherkin
@AC-415
Scenario: A monitor that vanishes at every launch up to the threshold is a major problem
  Given the monitor of "m1" that vanished after each launch, one time fewer than the threshold
  When it vanishes once more
  Then "m1" is handed back to the human arbiter on a major problem that names its monitor
    And nunki launches that monitor no more before "m1" is resumed
    And nunki notifies that stop without the monitor
```

### AC-418 — Un constat corrigé par des tests seuls va à l'agent arbitre, sans autre contrôle

- **Statut** : Validé
- **Vérifie** : UC-14, UC-19, BR-204, BR-189

```gherkin
@AC-418
Scenario: A fix that touches only tests opens no other security control and never completes the lot by itself
  Given the security control of the lot "L1" that reported a "MEDIUM" finding on "c1"
    And a volet in which the coder answers it in the commit "c2", which touches only tests
  When the verification reaches the security step
  Then the security agent is not launched
    And the report goes to the arbiter agent, with "fixed" among the opinions offered
    And "L1" is not completed before that opinion is applied
```

### AC-419 — Une fenêtre épuisée et une retenue n'ont pas la même sortie

- **Statut** : Validé
- **Vérifie** : UC-15, BR-124

```gherkin
@AC-419
Scenario: A spent subscription window and a hold end the wait with two different exits
  Given the mission "m1" waiting for the reset of its spent subscription window
    And the mission "m2" held by a human
  When the HQ session waits for the next stop of each
  Then the wait on "m1" ends with an exit saying that nunki resumes on its own
    And the wait on "m2" ends with another exit, saying that a human is awaited
```

### AC-420 — Une mission fusionnée et une pull request fermée ont chacune leur sortie

- **Statut** : Validé
- **Vérifie** : UC-15, BR-124

```gherkin
@AC-420
Scenario: A merged mission and a pull request closed without a merge each have their own exit
  Given the mission "m1" merged
    And the mission "m2" whose pull request was closed without a merge
  When the HQ session waits for the next stop of each
  Then the wait on "m1" ends with the exit of a merged mission
    And the wait on "m2" ends with the exit of a pull request closed without a merge
    And neither is the exit of a verified mission
```

### AC-421 — Une livraison en cours n'est pas un arrêt

- **Statut** : Validé
- **Vérifie** : UC-15, BR-124

```gherkin
@AC-421
Scenario: A verified mission that nunki is delivering does not end the wait
  Given the mission "m1" verified, whose pull request waits for its required checks in a delivery by nunki
  When the HQ session waits for the next stop of "m1"
  Then the wait goes on
    And it ends with the exit of a merged mission once "m1" is merged
```

### AC-422 — Le message dit où agir, et qu'une réponse n'est pas un geste

- **Statut** : Validé
- **Vérifie** : UC-16, BR-211, BR-219

```gherkin
@AC-422
Scenario: The message says where the gesture is made and that a reply is not one
  Given the mission "m1" whose declared delivery stops at the pull request
  When nunki notifies that "m1" awaits its merge
  Then the message says that the merge is made on the forge, with the address of the feature pull request
    And it says that replying to the message is not a gesture
    And a reply sent through the channel changes nothing in "m1"
```

### AC-423 — Le suivi dit quel run a reçu une consigne

- **Statut** : Validé
- **Vérifie** : UC-17, UC-15, BR-129

```gherkin
@AC-423
Scenario: The status names the run that received an instruction, without claiming it was followed
  Given an instruction left during the run of the coder on the lot "L1" of "m1"
  When the next run of the coder is launched
  Then the status of "m1" says that this run received the instruction, with the time
    And it does not say that the instruction was followed
```

### AC-424 — Une consigne qu'aucun run n'a reçue se retire

- **Statut** : Validé
- **Vérifie** : UC-17, BR-226

```gherkin
@AC-424
Scenario: An instruction no run has received yet can be withdrawn
  Given an instruction left by the HQ session during the run of the coder on the lot "L1" of "m1"
  When the HQ session withdraws it before the next run of the coder
  Then that run does not receive it
    And the status of "m1" says who withdrew it, and when
```

### AC-425 — Une consigne déjà reçue ne se retire pas

- **Statut** : Validé
- **Vérifie** : UC-17, BR-226

```gherkin
@AC-425
Scenario: An instruction a run has already received cannot be withdrawn
  Given an instruction that the run of the coder on the lot "L2" of "m1" has received
  When the HQ session withdraws it
  Then the withdrawal is refused, naming that run
    And the refusal says that another instruction can be left
```

### AC-426 — Un cadre changé depuis sa relecture ne démarre rien

- **Statut** : Validé
- **Vérifie** : UC-10, BR-68, BR-71

```gherkin
@AC-426
Scenario: A framing that changed since the human reviewed it starts nothing
  Given the framing of "m1" shown to the human with the lots "L1" and "L2"
    And a lot "L3" added since to the framing in the folder of "m1"
  When the human validates the framing that was shown
  Then the start is refused, naming "L3" as what changed
    And no framing is frozen
    And "m1" has no run
```

### AC-461 — Un recadrage montre les différences et ne change rien

- **Statut** : Validé
- **Vérifie** : UC-11, BR-245

```gherkin
@AC-461
Scenario: A reframe shows the differences and changes nothing
  Given "m1" whose frozen framing allows 10 work hours
    And the mission folder of "m1" now says 15 work hours
  When the human asks to reframe "m1" without validating
  Then the difference is shown as 10 work hours before and 15 work hours after
    And the frozen framing of "m1" still allows 10 work hours
```

### AC-462 — Une limite relevée laisse la mission repartir avec ses comptes

- **Statut** : Validé
- **Vérifie** : UC-11, BR-245, BR-248

```gherkin
@AC-462
Scenario: A raised limit lets the mission go on with its counts
  Given "m1" handed over with 10 work hours spent out of 10
    And no run of "m1" in progress
  When the human validates a reframe that raises the limit to 15 work hours, then resumes "m1"
  Then the next run of "m1" is launched
    And "m1" has 5 work hours left
```

### AC-463 — Un recadrage interrompu ne laisse jamais un mélange

- **Statut** : Validé
- **Vérifie** : UC-11, BR-245

```gherkin
@AC-463
Scenario: An interrupted reframe never leaves a mix
  Given a reframe of "m1" that changes its lots and its cap, validated by the decider
  When the machine goes to sleep while the new framing is being frozen
  Then the frozen framing of "m1" is entirely the old one or entirely the new one
```

### AC-464 — Un recadrage est refusé pendant un run

- **Statut** : Validé
- **Vérifie** : UC-11, BR-246

```gherkin
@AC-464
Scenario: A reframe is refused during a run
  Given a run of the lot "L2" of "m1" in progress
  When the decider validates a reframe of "m1"
  Then the reframe is refused, naming that run
    And the frozen framing of "m1" does not change
```

### AC-465 — Retirer le lot en cours est refusé

- **Statut** : Validé
- **Vérifie** : UC-11, BR-247

```gherkin
@AC-465
Scenario: Removing the current lot is refused
  Given "m1" stopped on the lot "L2", with no run in progress
    And a new framing without the lot "L2"
  When the decider validates the reframe
  Then the reframe is refused, naming "L2"
```

### AC-466 — Un recadrage ne rend aucun volet

- **Statut** : Validé
- **Vérifie** : UC-11, BR-248

```gherkin
@AC-466
Scenario: A reframe gives back no volet
  Given the lot "L1" of "m1" with a bound of 3 volets, 2 of them spent
  When "m1" is reframed without changing that bound
  Then "L1" has 1 volet left
```

### AC-467 — Une mission vérifiée recadrée plus haut n'est plus vérifiée

- **Statut** : Validé
- **Vérifie** : UC-11, BR-249

```gherkin
@AC-467
Scenario: A verified mission reframed to a higher rigor is no longer verified
  Given "m1" verified at the standard rigor
  When the decider validates a reframe of "m1" to the critical rigor
  Then "m1" is no longer verified
    And it is neither pushed nor merged before the steps due at the critical rigor have concluded
```

### AC-468 — Un recadrage fait suivre la spécification changée

- **Statut** : Validé
- **Vérifie** : UC-11, BR-250

```gherkin
@AC-468
Scenario: A reframe makes the mission follow the changed specification
  Given the criterion "AC-3" changed on the base since "m1" started
    And the specification on the base has passed G2
  When the decider validates a reframe of "m1" that asks to follow it
  Then "m1" is judged on "AC-3" as the present commit of the base carries it
```

### AC-469 — Sans demande, la spécification figée reste

- **Statut** : Validé
- **Vérifie** : UC-11, BR-250

```gherkin
@AC-469
Scenario: Without being asked, a reframe keeps the frozen specification
  Given the criterion "AC-3" changed on the base since "m1" started
  When the decider validates a reframe of "m1" that only raises a cap
  Then "m1" is still judged on "AC-3" as it was at its start
```

### AC-470 — Une mission dépendante part seule après la fusion

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-13, BR-251, BR-254

```gherkin
@AC-470
Scenario: A dependent mission starts on its own after the merge
  Given a validated plan where "m2" depends on "m1"
    And no HQ session is open
  When the forge says that "m1" is merged into the base
  Then "m2" starts without any gesture of the human
    And its branch starts from a commit of the base that contains the merged commit of "m1"
    And no branch of the human's repository has moved
```

### AC-471 — Une dépendance non fusionnée empêche la mission de démarrer

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-13, BR-251

```gherkin
@AC-471
Scenario: A dependency that is not merged keeps the mission waiting
  Given a validated plan where "m2" depends on "m1"
    And the pull request of "m1" is open and not merged
  When the plan advances
  Then "m2" is not started
    And the follow-up says that "m2" waits for the merge of "m1"
```

### AC-472 — Une forge muette ne fait partir aucune mission

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-13, BR-251

```gherkin
@AC-472
Scenario: A silent forge starts no dependent mission
  Given a validated plan where "m2" depends on "m1"
    And the forge does not say whether "m1" is merged
  When the plan advances
  Then "m2" is not started
    And nunki asks the forge again later
```

### AC-473 — Deux missions sur le même module ne partent pas ensemble

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-13, BR-252

```gherkin
@AC-473
Scenario: Two missions on the same module do not fly together
  Given a validated plan where "m1" and "m3" do not depend on each other
    And "m1" declares the module "billing" and "m3" declares "billing/export"
    And "m1" is in flight
  When the plan advances
  Then "m3" is not started while "m1" is in flight
```

### AC-474 — Un problème majeur ne fait attendre que les missions dépendantes

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-13, BR-253

```gherkin
@AC-474
Scenario: A major problem keeps waiting only the missions that depend on it
  Given a validated plan where "m2" depends on "m1", and "m3" depends on no mission
    And "m3" is in flight
  When "m1" is handed over on a major problem
  Then "m2" is not started
    And "m3" goes on
    And one notification is sent, for "m1"
```

### AC-475 — Un plan interrompu ne démarre aucune mission deux fois

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-13, BR-254

```gherkin
@AC-475
Scenario: An interrupted plan starts no mission twice
  Given a validated plan whose mission "m2" is being started
  When the machine restarts, and nunki resumes the plan on its own
  Then "m2" is started with one slot and one first run
```

### AC-567 — Le plafond d'heures d'un plan arrête ses démarrages

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-13, BR-315, BR-180

```gherkin
@AC-567
Scenario: A plan whose cap on work hours is reached starts no further mission
  Given a validated plan with a cap of 40 work hours, 40 of them spent by its missions
    And "m2" in flight, and "m3" ready to start
  When the plan comes to start "m3"
  Then "m3" is not started
    And the decider is notified of a major problem that names the cap and "m3"
    And "m2" goes on
```

### AC-476 — Un critère changé depuis la validation empêche sa mission de démarrer

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-13, BR-255

```gherkin
@AC-476
Scenario: A criterion changed since the validation keeps its mission from starting
  Given a validated plan where a lot of "m2" cites the criterion "AC-7"
    And "AC-7" changed on the base since the plan was validated
  When "m2" is due to start
  Then "m2" is not started
    And the human is notified that "AC-7" changed
```

### AC-477 — Une base qui avance ne retient aucune mission

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-13, BR-255

```gherkin
@AC-477
Scenario: A base that moves on holds no mission
  Given a validated plan where "m2" depends on "m1"
    And "m1" is merged, and the criteria that "m2" cites are unchanged
  When "m2" is due to start
  Then "m2" starts on the framing validated with the plan
    And no gesture of the human is expected
```

### AC-503 — Un moteur de conteneurs muet fait attendre, et la vérification reprend seule

- **Statut** : Validé
- **Vérifie** : UC-14, BR-283, BR-19

```gherkin
@AC-503
Scenario: A silent container engine makes the verification wait, then it resumes on its own
  Given the mission "m1" with a step due that needs the container engine
    And the container engine does not answer, and the waiting ceiling is not reached
  When the verification of "m1" passes
  Then nothing is launched and nothing is concluded
    And no attempt, no volet and no notification is spent
    And once the engine answers, the verification goes on without any gesture
```

### AC-504 — Un moteur de conteneurs muet au-delà du plafond est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-14, BR-283, BR-180, BR-181

```gherkin
@AC-504
Scenario: A container engine silent beyond the waiting ceiling is a major problem that costs no intervention
  Given a container engine silent without a break since the verification of "m1" first asked it
  When the waiting ceiling is reached
  Then "m1" is handed over on a major problem caused by a technical incident
    And the stop is notified
    And the gesture that resumes "m1" does not count as an intervention
```

### AC-505 — Une mission retenue libère le fournisseur réel à la fin de son run

- **Statut** : Validé
- **Vérifie** : UC-14, BR-116

```gherkin
@AC-505
Scenario: A held mission frees the real provider once its run has ended
  Given the QA agent of "m2" running with the real provider "payment"
    And "m2" held by "Arnaud" with a reason, without interrupting the run
    And the QA agent of "m1", which declares "payment", due
  When the run of "m2" ends
  Then "payment" is free
    And the QA agent of "m1" is launched while "m2" is still held
```

### AC-506 — Un run gelé garde le fournisseur réel, et le suivi le dit

- **Statut** : Validé
- **Vérifie** : UC-14, BR-116

```gherkin
@AC-506
Scenario: A frozen run keeps the real provider and the follow-up says so
  Given the QA agent of "m2" frozen while it uses the real provider "payment"
    And the QA agent of "m1", which declares "payment", due
  When the verification of "m1" reaches the QA step
  Then the QA agent of "m1" is not launched
    And the follow-up of "m1" names the frozen run of "m2" as the holder of "payment"
    And no attempt is consumed
```

### AC-507 — Un démarrage refusé dans un plan repart seul une fois la cause levée

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-13, BR-284

```gherkin
@AC-507
Scenario: A mission of a plan refused at its start is started without another gesture once the cause is lifted
  Given a validated plan where "m2" was not started because the rendering of its services is not approved
  When the decider approves that rendering
  Then "m2" is started without any other gesture
```

### AC-508 — Le même refus de démarrage n'est notifié qu'une fois

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-13, BR-284, BR-216

```gherkin
@AC-508
Scenario: The same refused start of a plan is notified only once
  Given a validated plan where "m2" was not started, and one notification accepted for that stop
    And the cause of the refusal still there
  When the plan looks at "m2" again
  Then "m2" is not started
    And no second notification is sent
```

### AC-516 — Une mission arrêtée à la pull request garde ses modules

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-13, BR-252

```gherkin
@AC-516
Scenario: A mission stopped at the pull request keeps its modules until it is merged or closed
  Given a validated plan where "m1" is on "billing" and "m3" on "billing/export", with no dependency
    And the delivery of "m1" ended at its open pull request
  When the plan advances
  Then "m3" is not started
    And once the pull request of "m1" is merged, "m3" is started
```

### AC-519 — L'arbitre humain qui n'est pas le décideur n'approuve pas les services

- **Statut** : Validé
- **Vérifie** : UC-12, BR-77

```gherkin
@AC-519
Scenario: A human arbiter who is not the decider cannot approve the services
  Given the rendering of the services of "m1" shown with the digest "a1b2"
    And "Lea", human arbiter of "m1", who is not the decider
  When "Lea" approves "a1b2"
  Then the approval is refused, saying that only the decider approves
    And "a1b2" is not approved
```

### AC-520 — Une mission rendue pour ses services attend le décideur

- **Statut** : Validé
- **Vérifie** : UC-12, UC-15, BR-75, BR-121

```gherkin
@AC-520
Scenario: A mission handed over for unapproved services names the decider as the one expected
  Given "m1" whose human arbiter is "Lea", and whose decider is "Arnaud"
    And "m1" handed over because the rendering of its services is no longer approved
  When the human asks where "m1" stands
  Then "Arnaud" is named as expected, to approve the rendering
```

### AC-509 — Un renvoi relance le moniteur arrêté

- **Statut** : Validé
- **Vérifie** : UC-14, BR-118

```gherkin
@AC-509
Scenario: A send-back relaunches the monitor that had stopped
  Given the mission "m1" whose delivery ended at the pull request, and whose monitor has stopped
  When "Arnaud" sends "m1" back to the coder with a reason
  Then a monitor watches "m1" again
    And the coder is launched on a correction lot without the HQ session
```

### AC-510 — Un renvoi ne relance pas un moniteur que le décideur a coupé

- **Statut** : Validé
- **Vérifie** : UC-14, BR-118, BR-225

```gherkin
@AC-510
Scenario: A send-back does not relaunch a monitor the decider has cut
  Given the mission "m1" verified, and its monitor cut by the decider
  When "Arnaud" sends "m1" back to the coder with a reason
  Then the send-back is written
    And the monitor of "m1" stays cut
    And the answer says that no monitor makes "m1" advance
```

### AC-513 — L'arbitre humain relève une limite sans être le décideur

- **Statut** : Validé
- **Vérifie** : UC-11, BR-286, BR-245

```gherkin
@AC-513
Scenario: The human arbiter who is not the decider raises a limit to lift a major problem
  Given "m1" handed over at 10 work hours out of 10, whose human arbiter "Lea" is not the decider
  When "Lea" raises the limit to 15 work hours and validates the differences shown
  Then the frozen framing of "m1" allows 15 work hours
    And the reframe is signed "Lea"
```

### AC-514 — L'arbitre humain ne change pas la politique de risque par un recadrage

- **Statut** : Validé
- **Vérifie** : UC-11, BR-286, BR-235

```gherkin
@AC-514
Scenario: A reframe by the human arbiter that changes the risk policy is refused as a whole
  Given "m1" handed over on a "HIGH" finding, whose human arbiter "Lea" is not the decider
  When "Lea" asks to reframe "m1" with the severity level "HIGH" and one more run allowed
  Then the reframe is refused, saying that only the decider changes that level
    And the frozen framing of "m1" is unchanged
```

### AC-573 — L'arbitre humain ne change pas le niveau d'exigence par un recadrage

- **Statut** : Validé
- **Vérifie** : UC-11, BR-286

```gherkin
@AC-573
Scenario: A reframe by the human arbiter that lowers the rigor is refused as a whole
  Given "m1" at the critical rigor, handed over on a major problem, whose human arbiter "Lea" is not the decider
  When "Lea" asks to reframe "m1" at the standard rigor
  Then the reframe is refused, saying that only the decider changes the rigor
    And the frozen framing of "m1" is unchanged
```

### AC-518 — Un moniteur arrêté sur une erreur est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-14, BR-225, BR-180

```gherkin
@AC-518
Scenario: A monitor that stops on an error is a major problem and is not relaunched on its own
  Given the monitor of "m1" that stops, saying an error it cannot get past
    And the state of "m1" that can be read
  When nunki reads that stop
  Then "m1" is handed over on a major problem that names the error
    And the monitor is not relaunched until "m1" is resumed
```

### AC-526 — La session HQ ne retient pas une mission sans l'ordre d'un humain

- **Statut** : Validé
- **Vérifie** : UC-17, BR-288

```gherkin
@AC-526
Scenario: A hold asked for by the HQ session without a human who ordered it is refused
  Given the run of the lot "L1" of "m1" in progress
  When the HQ session holds "m1" with a reason, naming no human who ordered it
  Then the hold is refused, saying what is missing
    And the run of "L1" goes on
```

### AC-527 — Un gel fait par la session HQ porte le nom de l'humain qui l'a ordonné

- **Statut** : Validé
- **Vérifie** : UC-17, BR-288

```gherkin
@AC-527
Scenario: A freeze made by the HQ session bears the name of the human who ordered it
  Given the run of the lot "L1" of "m1" in progress
  When the HQ session freezes the agent of "m1" on the order of "Arnaud"
  Then "m1" is frozen
    And the freeze is shown as ordered by "Arnaud"
```

### AC-570 — La session HQ ne reprend pas une mission freinée sans l'ordre d'un humain

- **Statut** : Validé
- **Vérifie** : UC-17, BR-288, BR-135, BR-136

```gherkin
@AC-570
Scenario: A resume asked for by the HQ session without a human who ordered it is refused
  Given the mission "m1" held by the emergency brake
  When the HQ session resumes "m1", naming no human who ordered it
  Then the resume is refused, saying what is missing
    And "m1" stays held
    And no run of "m1" is launched
```

### AC-571 — Un frein d'urgence demandé par la session HQ sans l'ordre d'un humain est refusé

- **Statut** : Validé
- **Vérifie** : UC-17, BR-135, BR-288

```gherkin
@AC-571
Scenario: An emergency brake asked for by the HQ session without a human who ordered it is refused
  Given the run of the lot "L1" of "m1" in progress
  When the HQ session pulls the emergency brake of "m1", naming no human who ordered it
  Then the brake is refused, saying what is missing
    And the run of "L1" goes on
    And "m1" is not held
```

### AC-533 — Un arbitre humain sans accès au HQ fait refuser le cadre

- **Statut** : Validé
- **Vérifie** : UC-10, BR-291

```gherkin
@AC-533
Scenario: A framing that names a human arbiter without access to the HQ is refused
  Given "Lea", who has no access to the HQ of the project
    And the framing of "m1", shown to the decider, that names "Lea" as its human arbiter
  When the decider starts "m1"
  Then the start is refused, naming "Lea" and both remedies
    And "m1" is still not started
```

### AC-534 — Un accès non établi n'est pas dit absent

- **Statut** : Validé
- **Vérifie** : UC-10, BR-291

```gherkin
@AC-534
Scenario: An access that cannot be established refuses the framing for its own reason
  Given the framing of "m1" that names "Lea" as its human arbiter
    And nunki cannot establish whether "Lea" has access to the HQ
  When the decider starts "m1"
  Then the start is refused, saying that the access is not established
    And the refusal does not say that "Lea" has no access
```

### AC-535 — Un état illisible rend la mission sur un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-14, UC-15, UC-16, BR-294

```gherkin
@AC-535
Scenario: A mission state that cannot be read is a major problem and is never rebuilt
  Given the started mission "m1" whose state can no longer be read
    And the commits of "m1" that can be read
  When the verification of "m1" is played again
  Then "m1" is handed over on a major problem that names the state and the reason
    And the decider is named as expected
    And one notification is sent
    And no state is written for "m1" from its commits
    And no run is launched
```

### AC-536 — Un état réparé se reprend

- **Statut** : Validé
- **Vérifie** : UC-20, BR-294, BR-257

```gherkin
@AC-536
Scenario: A mission whose state can be read again is resumed where its state says
  Given "m1" handed over because its state could not be read
    And that state, repaired outside nunki, can be read again
  When the human arbiter resumes "m1" with a reason
  Then "m1" goes on from the stage its state gives
```

### AC-537 — Un état mis de côté est gardé, et la mission s'abandonne

- **Statut** : Validé
- **Vérifie** : UC-20, UC-24, BR-295, BR-265, BR-266

```gherkin
@AC-537
Scenario: A state set aside is kept, and the mission can be abandoned and archived
  Given the state of "m1" that cannot be read
    And what would be lost shown to the decider
  When the decider sets that state aside
  Then the damaged state is kept unchanged
    And the slot, the branch and the pull request of "m1" are unchanged
    And "m1" is never said to be not started
    And "m1" can be abandoned with a reason, then archived
```

### AC-538 — Un état n'est pas mis de côté sans que la perte soit montrée

- **Statut** : Validé
- **Vérifie** : UC-24, BR-295

```gherkin
@AC-538
Scenario: A state is not set aside before the loss has been shown
  Given the state of "m1" that cannot be read
    And nothing of the loss shown to the decider
  When the decider sets that state aside
  Then nothing changes
    And the loss is shown, with what cannot be known said to be unknown
```

### AC-539 — L'état illisible d'un plan se met de côté sans arrêter ses missions

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-13, BR-254, BR-295

```gherkin
@AC-539
Scenario: Setting aside the state of a plan leaves its started missions running
  Given a plan with "m1" in progress and "m2" not started
    And the state of the plan that cannot be read
    And what would be lost shown to the decider
  When the decider sets that state aside
  Then "m1" goes on from its own state
    And "m2" does not start from that plan any more
    And the damaged state of the plan is kept unchanged
```

### AC-559 — Les modules d'une mission en vol restent pris quand son plan est mis de côté

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-13, BR-310

```gherkin
@AC-559
Scenario: A mission in flight keeps its modules after its plan is set aside
  Given "m1" in flight on "billing", from a plan whose state was set aside
    And a new validated plan where "m5" declares "billing/export" and "m6" declares "search"
  When the new plan advances
  Then "m6" is started
    And "m5" is not started
    And once "m1" is merged, "m5" is started
```

### AC-578 — Une limite atteinte pendant un run arrête l'agent et garde son travail

- **Statut** : Validé
- **Vérifie** : UC-14, BR-99, BR-94

```gherkin
@AC-578
Scenario: A limit reached during a run stops the agent and keeps its uncommitted work
  Given the run of the lot "L2" of "m1", attempt 1, in progress with a file changed and not committed
  When the token budget of "m1" is reached
  Then the agent is stopped
    And the changed file is still in the slot of "m1"
    And "m1" is handed back to the human arbiter on a major problem that names the token budget
    And the attempt 1 of "L2" is not counted as failed
```

### AC-579 — Un jugement favorable ne prolonge aucune limite

- **Statut** : Validé
- **Vérifie** : UC-14, BR-316, BR-99

```gherkin
@AC-579
Scenario: A favourable judgment does not extend a limit
  Given the mission "m1" last judged "progresses" by the code reviewer agent
  When "m1" reaches its limit on work hours during a run
  Then "m1" is handed back to the human arbiter on a major problem
    And the limit on work hours of "m1" is unchanged
```

### AC-580 — Le même échec, vu deux fois dans un lot, fait juger le travail

- **Statut** : Validé
- **Vérifie** : UC-14, BR-317, BR-318

```gherkin
@AC-580
Scenario: The same failure seen twice in a lot has the work judged before the next run, at no cost in attempts
  Given the lot "L1" of "m1" at the standard level, sent back to the coder once because the test "t-4" fails
  When the gates of "L1" are red on "t-4" again
  Then the code reviewer agent judges the work before the next run of the coder is launched
    And that run receives the reason of the judgment
    And no attempt of "L1" is counted as failed for this judgment
    And the slot of "m1" is not changed by the code reviewer agent
```

### AC-581 — Un lot fini est jugé avant le lot suivant

- **Statut** : Abandonné (2026-12-22, décideur, Q2.84 : plus de jugement en fin de lot ; voir AC-632)
- **Vérifie** : UC-14, BR-317

```gherkin
@AC-581
Scenario: A finished lot is judged before the next lot is launched
  Given the lot "L1" of "m1" finished by the coder, its end-of-run gates green
  When the verification reads that run back
  Then the evaluation agent judges the work before "L2" is launched
    And no evaluation round of the end of the mission is spent
```

### AC-582 — Un codeur jugé en rond est arrêté, puis relancé à la tentative suivante

- **Statut** : Validé
- **Vérifie** : UC-14, BR-318, BR-95

```gherkin
@AC-582
Scenario: A coder judged to go in circles is stopped and relaunched with the reason, at the cost of one attempt
  Given the run of the lot "L2" of "m1", attempt 1 of 3, in progress
  When the code reviewer agent judges that the coder goes in circles
  Then the run is stopped and its work is kept in the slot
    And the attempt 2 of "L2" is launched with the reason of the judgment
    And no volet is opened
    And no human is awaited
```

### AC-583 — Une mission jugée impossible est rendue une fois ce jugement confirmé

- **Statut** : Validé
- **Vérifie** : UC-14, BR-319, BR-180

```gherkin
@AC-583
Scenario: A mission judged impossible as framed is handed back once the arbiter agent confirms it
  Given the run of the lot "L1" of "m1", attempt 1, stopped because the code reviewer agent judged "m1" impossible as framed
    And the coder that declared no obstacle
  When the arbiter agent confirms this judgment with a reason
  Then "m1" is handed back to the human arbiter on a major problem with both reasons
    And the work of "L1" is kept in the slot
    And no attempt of "L1" is counted as failed
```

### AC-584 — Un signal sans jugement lisible laisse le run continuer, et le suivi le dit

- **Statut** : Validé
- **Vérifie** : UC-14, UC-15, BR-320

```gherkin
@AC-584
Scenario: A signal that gets no readable judgment lets the run go on and says so
  Given the run of the lot "L1" of "m1" in progress, judged because its cost passed the threshold
  When the code reviewer agent ends without a readable judgment
  Then the run of "L1" goes on
    And the status of "m1" says that this signal was not judged, with the reason
    And the work is not said to progress
```

### AC-585 — Un jugement contesté est tranché par l'agent arbitre

- **Statut** : Validé
- **Vérifie** : UC-14, BR-321, BR-174

```gherkin
@AC-585
Scenario: A contested judgment is settled on the opinion of the arbiter agent
  Given the lot "L2" of "m1" relaunched at the attempt 2 after a judgment "off the frame"
    And the coder that contests this judgment with a reason
  When the arbiter agent sets the judgment aside
  Then "L2" goes on at the attempt 1, without what the judgment asked for
    And no human is awaited
    And the code reviewer agent is not asked to settle it
```

### AC-586 — La remise d'une mission arrêtée par une limite porte une seule évaluation finale

- **Statut** : Validé
- **Vérifie** : UC-14, UC-20, BR-322, BR-99

```gherkin
@AC-586
Scenario: The hand-back of a mission stopped by a limit gets one bounded final evaluation
  Given the mission "m1" with work done since its last judgment
  When "m1" is handed back because its token budget is reached
  Then the stop is notified without waiting for the evaluation
    And one final evaluation is launched, under its own limit
    And the hand-back then says what is done, what is missing and what is advised
    And no other run of "m1" is launched before it is resumed
```

### AC-587 — Une mission au niveau standard ne se passe pas de l'agent code reviewer

- **Statut** : Validé
- **Vérifie** : UC-10, BR-323

```gherkin
@AC-587
Scenario: A standard mission framed without the code reviewer agent is refused
  Given the framing of "m1" at the standard level, which declares the code reviewer agent absent
  When the human starts "m1"
  Then the start is refused, saying that only a prototype goes without the code reviewer agent
    And "m1" stays not started
```

### AC-588 — Une consommation illisible laisse le temps de travail borner la mission

- **Statut** : Validé
- **Vérifie** : UC-14, BR-324, BR-122

```gherkin
@AC-588
Scenario: A mission whose consumption cannot be read is still stopped by its work hours
  Given the run of "m1" in progress, with a harness that returns no consumption
  When the limit on work hours of "m1" is reached
  Then the agent is stopped
    And the hand-back says that the consumption is not measured, never zero
    And it names the limit on work hours as what stopped "m1"
```

### AC-589 — Le compte rendu garde la dépense réelle face aux limites

- **Statut** : Validé
- **Vérifie** : UC-24, UC-15, BR-325

```gherkin
@AC-589
Scenario: The record of a finished mission keeps what it spent against its limits
  Given the mission "m1" merged with 6 work hours spent out of 10 and one correction lot out of three
  When the decider reads the record of "m1" after it is archived
  Then the record says 6 work hours out of 10 and one correction lot out of three
    And it says the tokens spent, by kind and by role, against the budget
```

### AC-590 — Un script de lancement changé après le contrôle de sécurité est contrôlé

- **Statut** : Validé
- **Vérifie** : UC-14, BR-204, BR-107

```gherkin
@AC-590
Scenario: A launch script changed after the security control of a lot is controlled too
  Given the security control of the lot "L1" played with "nothing to report" on "c1"
    And a later volet in which the coder changes the launch script in "c2"
  When the verification reaches the security step
  Then the security agent is launched on "c2"
```

### AC-591 — Un lot long qui progresse n'est ni arrêté ni signalé à un humain

- **Statut** : Validé
- **Vérifie** : UC-14, BR-101

```gherkin
@AC-591
Scenario: A long lot that progresses is neither stopped nor referred to a human
  Given the run of the lot "L1" of "m1" that has progressed for nine hours
    And no limit of "m1" reached
  When the monitor checks the run
  Then the run goes on
    And no notification is due for "m1"
```

### AC-592 — Le budget de tokens d'un plan arrête ses démarrages

- **Statut** : Abandonné (2026-12-23, décideur, Q2.94 a : le plan de missions est mis de côté, avec UC-13)
- **Vérifie** : UC-13, BR-315, BR-180

```gherkin
@AC-592
Scenario: A plan whose token budget is spent starts no further mission
  Given a validated plan with a token budget, all of it spent by its missions
    And "m2" in flight, and "m3" ready to start
  When the plan comes to start "m3"
  Then "m3" is not started
    And the decider is notified of a major problem that names the token budget
    And "m2" goes on
```

### AC-596 — Une limite nulle fait refuser le cadre

- **Statut** : Validé
- **Vérifie** : UC-10, BR-67

```gherkin
@AC-596
Scenario: A limit of zero is refused, never read as no limit
  Given a frame for "m1" that sets a token budget of zero
  When the decider starts "m1"
  Then the start is refused, naming the token budget and its value
    And "m1" stays not started
```

### AC-597 — Une limite illisible fait refuser le cadre

- **Statut** : Validé
- **Vérifie** : UC-10, BR-67

```gherkin
@AC-597
Scenario: A limit that cannot be read is refused, and no default takes its place
  Given a frame for "m1" whose limit on work hours cannot be read as a number
  When the decider starts "m1"
  Then the start is refused, naming the limit on work hours and what was read
    And "m1" stays not started
```

### AC-598 — Un codeur jugé hors du cadre est arrêté, puis relancé avec la raison

- **Statut** : Validé
- **Vérifie** : UC-14, BR-318, BR-95

```gherkin
@AC-598
Scenario: A coder judged off the frame during a run is stopped and relaunched with the reason
  Given the run of the lot "L2" of "m1", attempt 1 of 3, in progress with a file changed and not committed
  When the code reviewer agent judges that the coder is off the frame
  Then the run is stopped and the changed file is still in the slot
    And the attempt 2 of "L2" is launched in a new session with the reason of the judgment
    And no human is awaited
```

### AC-599 — Un lot fini jugé hors du cadre n'est pas fini

- **Statut** : Abandonné (2026-12-22, décideur, Q2.84 : plus de jugement en fin de lot ; voir AC-632)
- **Vérifie** : UC-14, BR-318, BR-317

```gherkin
@AC-599
Scenario: A finished lot judged off the frame is relaunched before the next lot
  Given the mission "m1" with the lots "L1" and "L2"
    And "L1" said finished by the coder at the attempt 1, its end-of-run gates green
  When the evaluation agent judges the work of "L1" off the frame
  Then "L2" is not launched
    And the attempt 2 of "L1" is launched with the reason of the judgment
```

### AC-600 — Un jugement défavorable à la dernière tentative est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-14, BR-318, BR-95, BR-180

```gherkin
@AC-600
Scenario: An unfavourable judgment at the last attempt hands the mission back
  Given the run of the lot "L2" of "m1", attempt 3 of 3, in progress
  When the code reviewer agent judges that the coder goes in circles
  Then the run is stopped and its work is kept in the slot
    And no other attempt of "L2" is launched
    And "m1" is handed back to the human arbiter on a major problem, with the judgment and its reason
```

### AC-601 — Une mission jugée impossible reprend sans recadrage, avec une raison

- **Statut** : Validé
- **Vérifie** : UC-20, BR-319, BR-257

```gherkin
@AC-601
Scenario: A mission judged impossible as framed resumes without a reframe when the reason says why the frame holds
  Given the mission "m1" handed back at the attempt 1 of "L1" because it was judged impossible as framed, and this was confirmed
  When the human arbiter resumes "m1" with a reason that says why the frame holds
  Then "L1" is launched again at the attempt 1
    And the frozen frame of "m1" is unchanged
    And the code reviewer agent is given this reason at the next judgment
```

### AC-602 — Contester deux fois le même point est une tentative échouée

- **Statut** : Validé
- **Vérifie** : UC-14, BR-321, BR-94

```gherkin
@AC-602
Scenario: A second contestation of the same judgment is a failed attempt
  Given a judgment on the lot "L2" of "m1" that the arbiter agent has already said founded
    And "L2" at the attempt 2 of 3
  When the coder contests the same judgment again
  Then the attempt 2 of "L2" is counted as failed
    And the arbiter agent is not asked
```

### AC-603 — Un second jugement écarté sur le même lot ne rend aucune tentative

- **Statut** : Validé
- **Vérifie** : UC-14, BR-321, BR-316

```gherkin
@AC-603
Scenario: An attempt is given back only once per lot
  Given the lot "L2" of "m1", to which one attempt was already given back after a judgment set aside
    And a second judgment that relaunched "L2" at the attempt 2, contested by the coder with a reason
  When the arbiter agent sets this second judgment aside
  Then "L2" goes on at the attempt 2, without what the judgment asked for
    And no attempt is given back
```

### AC-607 — Une campagne arrêtée à une limite garde ses survivants rapportés

- **Statut** : Validé
- **Vérifie** : UC-14, BR-99, BR-112

```gherkin
@AC-607
Scenario: A campaign stopped by the work hours keeps what it reported and is never green
  Given the campaign of "m1" in progress, with three survivors already reported
  When the limit on work hours of "m1" is reached
  Then the campaign is stopped
    And the mutation gate is not green
    And "m1" is handed back to the human arbiter on a major problem that names the limit on work hours
    And the hand-back shows the three survivors
```

### AC-613 — L'évaluation finale s'arrête à son propre plafond

- **Statut** : Validé
- **Vérifie** : UC-14, UC-20, BR-322

```gherkin
@AC-613
Scenario: The final evaluation stops at its own limit and is not launched again
  Given the mission "m1" handed back at its token budget, with an earlier judgment on the commit "c1"
    And its final evaluation in progress, with nothing rendered yet
  When the final evaluation reaches its own limit
  Then it is stopped
    And the hand-back carries the earlier judgment, with "c1" and its date
    And no other evaluation is launched for this stop
```

### AC-614 — Sans consommation lisible, le coût d'un lot se lit sur son temps de travail

- **Statut** : Validé
- **Vérifie** : UC-14, BR-324, BR-317

```gherkin
@AC-614
Scenario: Without a readable consumption, the cost of a lot is read on its work time
  Given the run of the lot "L1" of "m1" in progress, with a harness that returns no consumption
  When the work time of "L1" passes the threshold of an abnormal cost
  Then the code reviewer agent is launched on the present state of the work
    And the run of "L1" goes on
```

### AC-615 — Le dernier lot n'a pas de jugement de fin de lot

- **Statut** : Abandonné (2026-12-22, décideur, Q2.84 : plus de jugement en fin de lot ; voir AC-632)
- **Vérifie** : UC-14, BR-317, BR-115

```gherkin
@AC-615
Scenario: The last lot goes to the final gates without an end-of-lot judgment
  Given the mission "m1" at the standard level, whose only lot is "L1"
    And "L1" finished by the coder, its end-of-run gates green
  When the verification reads that run back
  Then no end-of-lot judgment is asked of the evaluation agent
    And the final gates are played
    And the verdict of the evaluation agent is still due at the end of the mission
```

### AC-622 — Le lot suivant ne part que quand le précédent est terminé, et une seule fois

- **Statut** : Validé
- **Vérifie** : UC-14, BR-328, BR-89

```gherkin
@AC-622
Scenario: The next lot starts once, only when the previous one is completed
  Given a project that declares no check for lots, and the mission "m1" framed with the lots "L1" and "L2"
    And every control of "L1" green on its head commit, but its counter-proof still due
  When the counter-proof of "L1" is green, and the machine restarts right after "L1" is recorded as completed
  Then no control of "L1" is played again
    And one run of the coder, and only one, is launched on "L2"
```

### AC-623 — La branche d'un lot part du commit de tête du lot précédent

- **Statut** : Validé
- **Vérifie** : UC-14, BR-329

```gherkin
@AC-623
Scenario: The branch of a lot is stacked on the previous lot
  Given the lot "L1" of "m1" completed on the commit "c2"
  When the lot "L2" starts
  Then the branch of "L2" starts from "c2"
    And the branch of "L1" does not change any more
```

### AC-624 — Un conflit avec la base est résolu par le codeur avant l'agent QA

- **Statut** : Validé
- **Vérifie** : UC-14, BR-330

```gherkin
@AC-624
Scenario: The coder resolves a conflict with the base before the QA agent is launched
  Given every planned lot of "m1" completed, and its base in conflict with the stack
  When the verification integrates the base on top of the stack
  Then the coder resolves the conflict, without a rebase
    And the gates and the code reviewer agent judge what it resolved
    And the QA agent is launched only once they are green
    And no correction lot is counted
```

### AC-625 — Une intégration de la base interrompue n'est pas faite deux fois

- **Statut** : Validé
- **Vérifie** : UC-14, BR-330, BR-89

```gherkin
@AC-625
Scenario: An interrupted integration of the base is whole or absent, and never done twice
  Given every planned lot of "m1" completed, and its base that moved on without a conflict
  When the machine stops while the base is integrated, and nunki resumes "m1"
  Then the base is integrated once on top of the stack
    And the gates are played on that commit before the QA agent is launched
```

### AC-626 — L'agent QA n'est lancé qu'une fois tous les lots terminés

- **Statut** : Validé
- **Vérifie** : UC-14, BR-331

```gherkin
@AC-626
Scenario: The QA agent waits for the last lot and judges the whole feature
  Given the mission "m1" with "L1" completed and "L2" in progress
  When "L1" and "L2" are both completed, and the base integrated with green gates
  Then the QA agent is launched on the head commit of the stack, and not before
    And it writes its functional tests from the frozen specification
```

### AC-627 — Un critère qui échoue ouvre un lot de correction, puis tout se rejoue

- **Statut** : Validé
- **Vérifie** : UC-14, BR-332, BR-114, BR-92

```gherkin
@AC-627
Scenario: A failing acceptance criterion opens a correction lot, and the QA and full security control of the feature are played again
  Given the mission "m1" with an exposed surface, its lots completed and the base integrated
    And the scenario of "AC-4", complete and executed, that fails
  When the verification reads the result
  Then the full security control of the feature is not played
    And the correction lot "C1" opens on top of the stack, with this failure as its cause
    And no attempt of the QA agent is spent
    And once "C1" is completed, the QA agent, then the full security control of the feature, are played again in full
```

### AC-628 — Le quatrième lot de correction n'est pas ouvert

- **Statut** : Validé
- **Vérifie** : UC-14, BR-333, BR-180

```gherkin
@AC-628
Scenario: With the correction lots spent, the next red is a major problem
  Given the mission "m1" with 3 correction lots completed, and the default bound
  When the QA agent reports a deviation
  Then no correction lot is opened
    And "m1" is handed back to the human arbiter on a major problem that lists the four causes side by side
```

### AC-629 — Le contrôle de sécurité d'un lot est léger, ou complet au niveau critique

- **Statut** : Validé
- **Vérifie** : UC-14, BR-334

```gherkin
@AC-629
Scenario: The rigor level says whether the security control of a lot is light or full
  Given the mission "m1" at the standard level and the mission "m2" at the critical level, both with an exposed surface
  When the code review of the lot "L1" of each mission is green
  Then the security agent plays the light control on what "L1" of "m1" changes
    And it plays the full control on what "L1" of "m2" changes
```

### AC-630 — Un constat bloquant du contrôle complet de la fonctionnalité ouvre un lot de correction, et rien n'en est publié

- **Statut** : Validé
- **Vérifie** : UC-14, BR-335, BR-332, BR-168

```gherkin
@AC-630
Scenario: A blocking finding of the full security control of the feature opens a correction lot and is never published
  Given the mission "m1" with the QA agent "conform" on the head commit of the stack
  When the full security control of the feature reports a "HIGH" finding
  Then a correction lot opens, with this finding as its cause
    And nothing is merged
    And nothing sent to the forge mentions the finding
```

### AC-631 — Le codeur n'atteint pas un fournisseur réel

- **Statut** : Validé
- **Vérifie** : UC-14, BR-336, BR-116

```gherkin
@AC-631
Scenario: The coder gets the disposable services and never the real provider
  Given the mission "m1" with the approved service "db" and the real provider "payment"
  When the coder is launched on the lot "L1"
  Then "db" is lifted for "m1"
    And neither "payment" nor its credential is given to the coder
```

### AC-632 — La code review d'un lot vient après ses portes

- **Statut** : Validé
- **Vérifie** : UC-14, BR-92, BR-115

```gherkin
@AC-632
Scenario: A lot finished by the coder goes to its gates, then to one code review
  Given the mission "m1" at the standard level, whose only lot is "L1"
    And "L1" finished by the coder, its end-of-run gates green
  When the verification reads that run back
  Then the gates of "L1" and its mutation campaign are played first
    And the code reviewer agent is launched only once they are green
```

### AC-633 — Un recadrage ne change pas un lot terminé

- **Statut** : Validé
- **Vérifie** : UC-11, BR-247

```gherkin
@AC-633
Scenario: A reframe that changes a completed lot is refused
  Given the completed lot "L1" of "m1", and "m1" stopped on the lot "L2" with no run in progress
    And a new framing that changes the criteria of "L1"
  When the decider validates the reframe
  Then the reframe is refused, naming "L1"
    And the frozen framing of "m1" does not change
```

### AC-634 — Un lot ajouté à une mission vérifiée se pose en haut de la stack

- **Statut** : Validé
- **Vérifie** : UC-11, BR-249, BR-329

```gherkin
@AC-634
Scenario: A lot added to a verified mission goes on the top of the stack
  Given "m1" verified, with the completed lots "L1" and "L2"
  When the decider validates a reframe that adds the lot "L3"
  Then "m1" is no longer verified
    And the branch of "L3" starts from the top of the stack
    And "L1" and "L2" stay completed lots
    And once "L3" is a completed lot, the QA agent is launched again
```

### AC-635 — Un lot qui coûte anormalement cher est jugé une fois, pendant le run

- **Statut** : Validé
- **Vérifie** : UC-14, BR-317

```gherkin
@AC-635
Scenario: A lot whose cost passes the threshold is judged once while its run goes on
  Given the run of the lot "L1" of "m1" at the standard level in progress
  When the cost of "L1" passes the threshold of an abnormal cost
  Then the code reviewer agent is launched on the present state of the work
    And the run of "L1" goes on
    And no other judgment is asked for the cost of "L1"
```

### AC-636 — Un jugement « impossible » écarté laisse le lot reprendre

- **Statut** : Validé
- **Vérifie** : UC-14, BR-319

```gherkin
@AC-636
Scenario: A mission judged impossible as framed goes on when the arbiter agent sets this judgment aside
  Given the run of the lot "L1" of "m1", attempt 1, stopped because the code reviewer agent judged "m1" impossible as framed
  When the arbiter agent sets this judgment aside, with a reason
  Then "L1" is launched again at the attempt 1 with both reasons
    And no human is awaited
```

### AC-637 — Le codeur qui déclare le même obstacle confirme le jugement « impossible »

- **Statut** : Validé
- **Vérifie** : UC-14, BR-319, BR-180

```gherkin
@AC-637
Scenario: A mission judged impossible on an obstacle the coder declared is handed back at once
  Given the coder of "m1" that declared an obstacle in its resume block
  When the code reviewer agent judges "m1" impossible as framed for the same obstacle
  Then "m1" is handed back to the human arbiter on a major problem
    And the arbiter agent is not asked
```

### AC-638 — Un écart de l'agent QA écarté ferme son lot de correction

- **Statut** : Validé
- **Vérifie** : UC-14, BR-321, BR-332

```gherkin
@AC-638
Scenario: A deviation of the QA agent set aside closes its correction lot
  Given the correction lot "C1" of "m1", opened for a single deviation of the QA agent
    And the coder that contests this deviation with a reason
  When the arbiter agent sets the deviation aside
  Then "C1" is closed, adds nothing to the stack, and the follow-up says so
    And the QA agent is launched again with this reason
    And "C1" does not count as a correction lot spent
    And no human is awaited
```

### AC-639 — Le suivi montre la stack et ses bornes

- **Statut** : Validé
- **Vérifie** : UC-15, BR-337

```gherkin
@AC-639
Scenario: The status shows each lot of the stack and what is spent against each bound
  Given "m1" with the completed lot "L1", the lot "L2" at the attempt 2 with 1 volet spent, and the lot "L3" not begun
    And no correction lot opened, out of 3
  When the HQ session asks where "m1" stands
  Then "L1" is said completed, "L2" in progress and "L3" to come
    And the attempt and the volet of "L2" are shown against their bounds
    And the correction lots are shown as 0 out of 3
```

### AC-675 — Le codeur peut répondre à un rapport de sécurité sans rien commiter

- **Statut** : Validé
- **Vérifie** : UC-14, BR-91, BR-94, BR-188

```gherkin
@AC-675
Scenario: A coder that answers a security report without a commit, and says why, spends no attempt
  Given the severity level "MEDIUM" declared for "m1", at the critical rigor
    And the correction lot "C1" opened for a "MEDIUM" finding of the full security control
  When the coder finishes its run without any commit, and says in its resume block why the finding is a false positive
  Then no end-of-run gate is red, and no attempt of "C1" is spent
    And the report is submitted to the arbiter agent with that reason
```

### AC-676 — L'arbitre humain ne laisse pas un critère dehors par un recadrage

- **Statut** : Validé
- **Vérifie** : UC-11, BR-286, BR-247

```gherkin
@AC-676
Scenario: A reframe by the human arbiter that leaves a criterion out of every lot is refused as a whole
  Given "m1" handed over on the lot "L2", whose human arbiter "Lea" is not the decider
    And "L3", not begun, the only lot that quotes "AC-7"
  When "Lea" asks to reframe "m1" without "L3"
  Then the reframe is refused, naming "AC-7" and saying that only the decider leaves a criterion out
    And the frozen framing of "m1" is unchanged
```

### AC-677 — Une base que la forge ne donne pas ne fait pas attendre sans fin

- **Statut** : Validé
- **Vérifie** : UC-14, BR-199, BR-330

```gherkin
@AC-677
Scenario: Without any declared delivery, a forge silent at the integration of the base is a major problem at its ceiling
  Given a project without a declared delivery, and every lot of "m1" completed
    And the forge that does not answer when the base is to be integrated
  When the waiting ceiling passes
  Then "m1" is handed back to the human arbiter on a major problem that names the base it waits for
    And the QA agent is not launched
```
