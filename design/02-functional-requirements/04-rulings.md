## Trancher, reprendre et relire

### Cas d'utilisation

### UC-18 — Trancher les survivants qu'une mission rend

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1), par les règles qu'il déclare d'avance (UC-6). L'agent arbitre (SH-3) donne son avis, et nunki décide. L'arbitre humain (SH-1 ou SH-4) n'agit que sur un problème majeur, ou quand il tranche de lui-même (BR-171).
- **Objectif** : Donner une issue aux survivants qu'un codeur ne peut ni tuer ni figer, sans qu'un humain soit attendu pendant la mission, puis laisser la mission reprendre.
- **Objectifs métier** : BO-1, BO-4, BO-7
- **Préconditions** : La mission est démarrée (UC-10). Elle porte au moins un survivant à trancher : un survivant que le codeur nomme dans une demande de décision (UC-14, extension 3c), une proposition d'équivalence en attente quand les autres contrôles de son lot sont verts, ou les survivants d'une campagne incomplète.
- **Garanties en cas de succès** : Chaque survivant soumis a reçu l'avis de l'agent arbitre, et nunki l'a appliqué : une équivalence, un survivant accepté tel quel dans la limite déclarée, ou un refus qui rouvre le survivant. Chaque décision est gardée dans l'état de la mission, et écrite, datée, dans le fichier de suivi, avec son auteur et sa raison. Une équivalence sur un mutant identifié sans doute est inscrite au registre des équivalences du projet. Après une demande de décision, le lot reprend le même travail, à la même tentative. Aucun humain n'a été attendu.
- **Garanties minimales** : Aucun survivant n'est tenu pour équivalent, ni accepté tel quel, sans la décision d'un humain nommé, ou de nunki sur l'avis de l'agent arbitre. nunki n'accepte un survivant tel quel que dans la limite que le décideur a déclarée au cadrage. Hors d'elle, c'est un problème majeur, et rien de la mission n'est fusionné (BR-181). Un avis que l'agent arbitre n'a pas rendu, ou qui ne se lit pas, n'applique rien. Aucune équivalence ne passe seule d'une campagne à la suivante. Aucune décision ne s'écrit sur un état de mission illisible, ni sur un survivant qui a changé depuis qu'il a été soumis. Deux décisions sur une même mission ne s'effacent pas : celle d'un humain tient. Une application interrompue reprend sur l'avis gardé. La demande de décision ne consomme aucune tentative ; redemander un survivant jugé à traiter en consomme une.
- **Priorité** : Must (décideur, 2026-12-15, Q2.6) — un survivant écarté sans jugement vide la porte de mutation en silence : « un avis qui se reporte seul est une porte qui se vide seule » (SRC-1 § 4.4, porte 7).
- **Scénario nominal** :
  1. Le système relit la fin de lot d'un codeur qui demande une décision sur des survivants qu'il ne peut ni tuer ni figer. La demande ne nomme que des survivants sans issue (BR-147).
  2. Le système ne rend pas la mission, et ne consomme aucune tentative. Il soumet à l'agent arbitre chaque survivant nommé et chaque proposition en attente : son fichier, sa description, et la phrase et la source de la proposition. Il nomme les avis possibles (BR-184, BR-174).
  3. L'agent arbitre rend son avis : pour chaque survivant, « équivalent », « accepté tel quel » ou « à traiter », avec sa raison.
  4. Le système garde l'avis dans l'état de la mission. Il ne l'applique que s'il est celui que l'agent arbitre a rendu, et seulement aux survivants restés tels qu'il les a soumis (BR-175, BR-176, BR-178).
  5. Pour un survivant jugé équivalent, le système écrit l'équivalence, ou ratifie la proposition. Il la signe « nunki, sur l'avis de l'agent arbitre », avec la raison de l'agent arbitre (BR-173, BR-174, BR-177). Le mutant étant identifié sans doute, il inscrit l'équivalence au registre des équivalences du projet (BR-144).
  6. Pour un survivant jugé à traiter, le système retire sa proposition, inscrit le refus sur le survivant et le rouvre. Il écrit la raison de l'agent arbitre dans le fichier de suivi, que le run suivant du codeur lit (BR-141).
  7. Le système relance le lot sur le travail où il s'était arrêté, à la tentative même qui a demandé la décision. Le fichier de suivi dit chaque décision, son auteur et sa raison (BR-95 ; décideur, 2026-12-21, Q2.28 b).
- **Extensions** :
  - 1a. Si la demande de décision nomme autre chose qu'un survivant sans issue, ou ne nomme aucun survivant, alors c'est une tentative échouée du lot, et rien n'est soumis (BR-147).
  - 1b. Si la demande nomme un survivant déjà jugé à traiter, par un humain ou par nunki, alors c'est une tentative échouée du lot, et ce survivant n'est pas soumis de nouveau. Le fichier de suivi dit pourquoi (BR-183).
  - 1c. Si le codeur redemande un même survivant jugé à traiter autant de fois qu'un désaccord peut durer, alors c'est un problème majeur (BR-186, BR-180).
  - 1d. Si un lot porte encore une proposition d'équivalence quand ses autres contrôles sont verts, alors le système la soumet à l'agent arbitre avant de tenir le lot pour terminé ; de même en haut de la stack, avant de tenir la mission pour vérifiée. Si une limite l'arrête avant l'avis, il la soumet après la reprise (BR-149, BR-185).
  - 1e. Si la campagne d'un lot est incomplète, alors le système la soumet à l'agent arbitre, avec ses survivants rapportés. Sur l'avis « renvoyer », il les renvoie au codeur, avec la raison de l'agent arbitre. Sur l'avis « relever le délai », c'est un problème majeur : seul un recadrage relève le délai (UC-11 ; BR-148, BR-180). Si c'est une limite de la mission qui l'a arrêtée, le système la soumet après la reprise, et le second avis est « mesurer de nouveau » (BR-99, BR-148).
  - 2a. Si l'état de la mission ne se lit pas, alors le système ne soumet rien, n'applique rien, refuse toute décision, et dit pourquoi. C'est un problème majeur (BR-294). Seul un état absent veut dire « pas démarrée » (BR-123, BR-140).
  - 2b. Si le registre des équivalences ne se lit pas, alors il ne propose rien, et le fichier de suivi le dit (BR-143).
  - 3a. Si le run de l'agent arbitre tombe pour une cause du harnais, alors il est rejoué à la même tentative, sans rien consommer. Si le harnais refuse l'authentification, alors c'est un problème majeur, causé par un incident technique (BR-96, BR-180).
  - 3b. Si l'agent arbitre ne rend pas d'avis, rend un avis illisible, ou laisse un survivant sans avis, sans raison ou avec un avis hors de la liste, alors rien n'est appliqué à ce survivant. C'est une tentative échouée de l'agent arbitre, et le système le relance. Les tentatives du codeur ne sont pas touchées (BR-176).
  - 3c. Si les tentatives de l'agent arbitre sont épuisées, alors c'est un problème majeur (BR-176, BR-180).
  - 3d. Si un humain nommé tranche un survivant pendant que l'agent arbitre le juge, alors la décision de l'humain tient. L'avis de l'agent arbitre ne s'applique pas à ce survivant, et le fichier de suivi le dit (BR-178, BR-171).
  - 3e. Si un humain nommé tranche lui-même, sur un problème majeur ou à tout autre moment, alors il déclare un survivant équivalent, l'accepte tel quel, ratifie une proposition ou la refuse, avec sa raison. La décision est signée de son nom, qu'il soit ou non l'arbitre humain de la mission (BR-138, BR-139, BR-171 ; décideur, 2026-12-21, Q2.30 a).
  - 3f. Si l'humain qui tranche ne donne pas de raison, ou si le système ne sait pas le nommer, alors le système refuse la décision, n'écrit rien, et dit pourquoi (BR-138, BR-139).
  - 3g. Si une vérification, un push ou une autre décision tient la mission, alors la décision de l'humain est refusée, et nomme le geste en cours. Elle ne s'écrit jamais sur un état que ce geste a changé (BR-17, BR-140).
  - 3h. Si l'arbitre humain ratifie d'un coup toutes les propositions en attente, alors le système montre d'abord chacune, avec sa source et sa phrase, puis tranche exactement la liste montrée. Si une proposition a changé entre-temps, rien n'est ratifié, et le système demande de relister. S'il s'arrête en route, il dit lesquelles il a tranchées (BR-146).
  - 3i. Si un humain nommé retire une équivalence, alors le système la retire du registre d'abord, puis de la mission. Si le registre ne peut être verrouillé, lu ou écrit, il ne change rien, et le dit (BR-145).
  - 3j. Si un humain nommé retire une équivalence, ou l'acceptation d'un survivant tel quel, avant la fusion, alors le survivant est de nouveau à trancher, et nunki ne redonne pas seul l'issue retirée. Rien ne part ni n'est fusionné d'ici là, et un lot terminé ne se rouvre pas (BR-227, BR-304, BR-305).
  - 3k. Si la mission est déjà fusionnée, alors ce retrait est refusé : il est trop tard, et le système le dit (BR-306).
  - 4a. Si l'avis lu n'est pas celui que l'agent arbitre a rendu, par exemple un avis que le codeur a écrit, alors il ne compte pas, et rien n'en est appliqué (BR-175).
  - 4b. Si la vérification s'interrompt pendant qu'elle applique l'avis (la machine se met en veille, le moteur de conteneurs redémarre), alors la vérification suivante reprend sur l'avis gardé, sans relancer l'agent arbitre. Rien n'est écrit deux fois (BR-178, BR-89).
  - 5a. Si le projet n'a déclaré aucune politique de risque, alors l'équivalence s'écrit quand même : elle n'en demande pas (BR-173, BR-174 ; décideur, 2026-12-22, Q2.40 a).
  - 5b. Si l'agent arbitre juge un survivant accepté tel quel, alors le système l'écrit, signé de même, dans la limite que le décideur a déclarée au cadrage, à tout niveau d'exigence. Au-delà, ou sans limite déclarée, rien n'est écrit sur ce survivant, et c'est un problème majeur (BR-182, BR-180, BR-181 ; décideur, 2026-12-22, Q2.38 a).
  - 5c. Si le mutant n'est pas identifié sans doute, alors l'équivalence vaut pour sa mission seulement, et le système dit pourquoi elle n'entre pas au registre (BR-144).
  - 5d. Si une campagne suivante retrouve la même mutation, alors l'équivalence y revient comme une proposition de nunki, marquée reportée, avec sa phrase et le commit où elle a été donnée. Elle n'y revient jamais comme une équivalence : l'agent arbitre la juge de nouveau (BR-142).
  - 5e. Si un humain donne plus tard une équivalence sur un survivant refusé, alors elle efface le refus (BR-141).
  - 6a. Si le codeur avait déjà fini le lot, alors le survivant à traiter renvoie le lot au codeur en volet, avec ce refus pour cause (BR-141, BR-109). En haut de la stack, il ouvre un lot de correction (BR-332). La borne atteinte, c'est un problème majeur (BR-180).
  - 6b. Si le codeur propose de nouveau l'équivalence d'un survivant jugé à traiter, alors ce n'est pas une issue, et la redemande compte pour le désaccord (BR-141, BR-186).
  - 7a. Si la tentative qui a demandé la décision était la dernière du lot, alors le lot repart quand même à cette tentative, et la mission n'est pas rendue pour tentatives épuisées (BR-95 ; Q2.28 b).
  - 7b. Si la mission a été rendue sur un problème majeur, alors elle ne repart que quand l'arbitre humain l'a tranché et la reprend, en disant ce qui a changé (UC-20). Sans cette raison, rien n'est relancé (BR-181).

Source : SRC-1 § 4.4, porte 7 (« Le HQ répond à une proposition par deux verbes », « Le registre des équivalences du projet », « Qui écrit quoi », « Le codeur propose, le HQ tranche », « D'une campagne à la suivante, un avis devient une proposition », « Un refus est toujours reporté » ; une campagne incomplète « ne rend jamais la porte 7 verte »), § 4.5 (« Une décision attendue n'est pas une borne épuisée » ; « `nunki push` rejoue la porte 7 sur ce qu'il pousse » : « Une proposition ne bloque donc jamais la mission, elle bloque le push » ; « Aux portes, sur une campagne incomplète ») ; périmètre 7 et 12 ; les gestes `nunki mission mutants --equivalent`, `--ratify`, `--ratify --all`, `--refuse`, `--lift` et `nunki mission retry --because`. *Proposition de SRC-2*, reprise : le relecteur juge chaque proposition en attente, et nunki ratifie « sur l'accord du relecteur » (SRC-2 « En bref » 10, § 4.6) ; ce rôle est celui de l'agent arbitre. SRC-1 § 4.4 et § 4.5 disaient que le HQ tranche, et que la décision attendue rend la mission à l'humain ; décideur, 2026-12-21, Q2.34, précisé le 2026-12-22 (un agent arbitre distinct du codeur ; les issues équivalent, accepté tel quel et à traiter ; une redemande coûte une tentative) ; décideur, 2026-12-22, Q2.37 a (les problèmes majeurs). C-10 ; Q2.72 a (décideur, 2026-12-22) pour la limite des survivants acceptés tels quels, un nombre par mission ; OD-22 pour la proposition du relecteur (OD-6 est tranchée par Q2.34) ; UC-16 pour la manière dont le décideur est prévenu. Décideur, 2026-12-15, Q2.5 a ; par analogie, décideur, 2026-12-19, Q2.25 a (une décision que nunki ne sait pas attribuer, *proposition IA*) ; décideur, 2026-12-21, Q2.28 b (la reprise se fait à la même tentative ; SRC-1 § 4.5 disait « à la tentative suivante »), Q2.29 a, Q2.30 a, Q2.31 a. Décideur, 2026-12-22, Q2.38 a (accepté tel quel, dans la limite déclarée, au niveau critique aussi), Q2.39 a (le désaccord qui dure ; OD-41), Q2.40 a (une équivalence ne demande aucune politique). *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lots G (le retrait d'un survivant accepté tel quel), K (qui retire une équivalence) et P (la campagne arrêtée à une limite). *Révisé le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 : les propositions d'un lot se jugent avant qu'il soit terminé.

### UC-19 — Trancher les constats de sécurité d'une mission

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1), par les règles qu'il déclare d'avance, dont le niveau de gravité jusqu'auquel nunki accepte un constat (UC-6). L'agent arbitre (SH-3) donne son avis, et nunki décide. L'arbitre humain (SH-1 ou SH-4) n'agit que sur un problème majeur, ou quand il tranche de lui-même (BR-171).
- **Objectif** : Conclure un rapport de sécurité que nunki ne lève pas seul, sans qu'un humain soit attendu pendant la mission : le rapport repart au codeur, ou nunki le lève sur l'avis de l'agent arbitre, jusqu'au niveau déclaré.
- **Objectifs métier** : BO-1, BO-4, BO-7
- **Préconditions** : La mission est démarrée (UC-10). L'agent security a rendu un rapport qui porte des constats que nunki ne lève pas seul (BR-151), sur un lot (UC-14, extension 6a) ou sur la fonctionnalité finie (UC-14, extension 10a).
- **Garanties en cas de succès** : Le rapport repart au codeur, avec sa cause ; ou nunki le lève, sur l'avis de l'agent arbitre, au plus au niveau déclaré, et la vérification reprend. L'agent security a contrôlé de nouveau toute correction qui touche du code à attaquer (BR-204) ; une correction que des tests seuls portent est vérifiée, et dite non attaquée (BR-155). La décision est gardée dans l'état de la mission, et écrite, datée, dans le fichier de suivi, avec son auteur et la raison de l'agent arbitre pour chaque constat. Le verdict de l'agent security reste tel qu'il l'a rendu. Aucun humain n'a été attendu.
- **Garanties minimales** : Aucun risque n'est accepté sans raison, ni sans un humain nommé ou une règle déclarée d'avance. Aucun agent ne lève un constat : l'agent arbitre donne un avis, et nunki décide. nunki n'accepte aucun risque au-dessus du niveau déclaré ; sans niveau déclaré, aucun au-dessus de `LOW`. Au-dessus, c'est un problème majeur, et rien de la mission n'est fusionné (BR-181). nunki ne lève un constat comme corrigé que si des tests seuls portent la correction, sur l'avis de l'agent arbitre, et au plus au niveau déclaré (BR-155, BR-189). Une décision sur un constat tient tant que le code qu'il vise n'a pas changé, et seul un humain nommé accepte ce qu'un humain a refusé (BR-347, BR-304). Le détail d'un constat tu ne va qu'aux runs qui le corrigent (BR-346). Un renvoi que le niveau d'exigence refuse n'a lieu que forcé, avec sa raison, et il est listé. Une levée interrompue avant d'être gardée dans l'état ne compte pas (BR-89). Deux décisions sur une même mission ne s'effacent pas : celle d'un humain tient.
- **Priorité** : Must (décideur, 2026-12-15, Q2.6) — relâché, un risque serait accepté sans humain ni règle déclarée, ni raison : « un risque accepté sans raison n'est pas accepté, il est oublié » (SRC-1 § 4.5).
- **Scénario nominal** :
  1. Le système lit le rapport de l'agent security. Il ne le lève pas seul : un constat au moins est au-dessus de `LOW`, ou n'a pas de raison (BR-151).
  2. Le niveau d'exigence dit que le rapport bloque. Le système le renvoie seul au codeur, avec le rapport pour cause : en volet dans un lot, en lot de correction à la fin de la fonctionnalité. L'agent security contrôle ensuite la correction (BR-188, BR-204, BR-335).
  3. Le nouveau rapport porte un constat `MEDIUM`, que le niveau d'exigence ne dit pas bloquant. Le système soumet à l'agent arbitre chaque constat, avec sa sévérité, le commit contrôlé et les avis possibles (BR-189).
  4. L'agent arbitre rend son avis : pour chaque constat, « acceptable », « faux positif » ou « à corriger », avec sa raison. « Corrigé » n'est possible que dans un lot, sur une correction que des tests seuls portent (BR-189).
  5. Le système garde l'avis dans l'état de la mission. Il ne l'applique que s'il est celui que l'agent arbitre a rendu, et seulement au rapport qu'il lui a soumis (BR-175, BR-176, BR-178).
  6. L'agent arbitre juge le `MEDIUM` acceptable, et le niveau déclaré est `MEDIUM`. Le système lève le rapport comme risque accepté, signé « nunki, sur l'avis de l'agent arbitre », avec la raison de l'agent arbitre (BR-187, BR-174, BR-177). Il garde la levée dans l'état de la mission, et l'écrit, datée, dans le fichier de suivi. Le verdict de l'agent security reste tel qu'il l'a rendu (BR-150).
  7. Le système reprend la vérification là où le rapport l'avait arrêtée (UC-14).
- **Extensions** :
  - 1a. Si tous les constats du rapport sont `LOW` ou `INFO`, chacun avec sa raison, alors nunki lève lui-même le rapport entier, et la mission ne s'arrête pas (BR-151).
  - 1b. Si l'état de la mission ne se lit pas, alors le système ne soumet rien, n'applique rien, refuse toute décision, et dit pourquoi (BR-123, BR-140). C'est un problème majeur (BR-294).
  - 2a. Si le niveau d'exigence dit que le rapport ne bloque pas, alors le système ne le renvoie pas seul : il le soumet à l'agent arbitre (BR-189).
  - 2b. Si le rapport a déjà été renvoyé, et que le codeur n'a rien commité pour lui, ou, dans le lot, des tests seuls, alors aucun contrôle n'est dû de nouveau : le système soumet le rapport à l'agent arbitre, quelle que soit sa sévérité (BR-188, BR-189).
  - 2c. Si aucun volet ne reste au lot, ou aucun lot de correction à la mission, alors c'est un problème majeur, et rien ne s'ouvre (BR-109, BR-333, BR-180).
  - 2d. Si le contrôle de la correction rapporte encore un constat bloquant, alors le rapport repart seul au codeur, dans les mêmes bornes (BR-188).
  - 3a. Si le run de l'agent arbitre tombe pour une cause du harnais, alors il est rejoué à la même tentative, sans rien consommer. Si le harnais refuse l'authentification, alors c'est un problème majeur, causé par un incident technique (BR-96, BR-180).
  - 3b. Si l'agent arbitre ne rend pas d'avis, rend un avis illisible, ou laisse un constat sans avis, sans raison ou avec un avis hors de la liste, alors rien n'est appliqué au rapport. C'est une tentative échouée de l'agent arbitre, et le système le relance (BR-176).
  - 3c. Si les tentatives de l'agent arbitre sont épuisées, alors c'est un problème majeur (BR-176, BR-180).
  - 3d. Si un humain nommé tranche le rapport pendant que l'agent arbitre le juge, alors la décision de l'humain tient, et l'avis ne s'applique pas (BR-178, BR-171).
  - 3e. Si un humain nommé lève lui-même un constat, sur un problème majeur ou à tout autre moment, alors la levée est signée de son nom, avec sa raison, quelle que soit la sévérité du constat (BR-150, BR-138, BR-139, BR-171 ; décideur, 2026-12-21, Q2.30 a). Lever un seul constat ne conclut rien : la mission reste arrêtée sur le rapport, jusqu'à ce que ce qu'il porte encore soit levé (BR-152).
  - 3f. Si l'humain lève sans raison, ou si le système ne sait pas le nommer, alors le système refuse, ne lève rien, et dit pourquoi (BR-138, BR-139).
  - 3g. Si l'arbitre humain renvoie le rapport au codeur, alors la raison est facultative ; donnée, elle est écrite, datée, dans le fichier de suivi, et jointe à la cause du renvoi (BR-108, BR-156).
  - 3h. Si le niveau d'exigence dit que le rapport ne bloque pas, alors le renvoi de l'arbitre humain est refusé, et le système nomme les deux voies : lever avec sa raison, ou forcer le renvoi avec sa raison. Un renvoi forcé est enregistré comme un écart au niveau d'exigence. Forcer ce que rien ne refuse est refusé (BR-153, BR-154).
  - 3i. Si l'arbitre humain lève le rapport comme corrigé, alors il nomme le commit qui corrige, et dit comment il l'a vérifié. Si la correction touche autre chose que des tests, cette levée est refusée : l'agent security la contrôle (BR-155, BR-204).
  - 3j. Si une vérification, un push ou une autre décision tient la mission, alors la décision de l'humain est refusée, et nomme le geste en cours (BR-17, BR-140).
  - 3k. Si un humain nommé retire la levée d'un constat avant la fusion, alors le constat est de nouveau à trancher, et les autres levées tiennent. nunki ne redonne pas seul la levée retirée : le constat repart au codeur, sauf si l'agent arbitre peut encore le juger corrigé, ou si un humain le tranche. Il en va de même si un autre rapport le retrouve. Rien ne part ni n'est fusionné d'ici là, et un lot terminé ne se rouvre pas (BR-227, BR-304, BR-305).
  - 3l. Si la mission est déjà fusionnée, alors ce retrait est refusé : il est trop tard, et le système le dit (BR-306).
  - 5a. Si l'avis lu n'est pas celui que l'agent arbitre a rendu, alors il ne compte pas, et rien n'en est appliqué (BR-175).
  - 5b. Si la vérification s'interrompt pendant qu'elle applique l'avis (la machine se met en veille, le moteur de conteneurs redémarre), alors la vérification suivante reprend sur l'avis gardé, sans relancer l'agent arbitre (BR-178, BR-89).
  - 6a. Si l'agent arbitre juge acceptable, faux positif ou corrigé un constat au-dessus du niveau déclaré, au-dessus de `LOW` sans niveau déclaré, ou dont la sévérité ne se lit pas, alors c'est un problème majeur. Rien du rapport n'est levé, et la mission est rendue à l'arbitre humain (BR-187, BR-180, BR-181).
  - 6f. Si l'agent arbitre juge un constat faux positif, en disant pourquoi, alors nunki le lève comme faux positif, au plus au niveau déclaré (BR-189, BR-187 ; décideur, 2026-12-22, Q2.69 a).
  - 6c. Si l'agent arbitre juge un constat à corriger, alors le système renvoie le rapport au codeur, avec la raison de l'agent arbitre, et ne lève rien. Ce renvoi passe avant un problème majeur sur un autre constat. Si le niveau d'exigence dit que le rapport ne bloque pas, le renvoi est forcé, et enregistré comme un écart au niveau d'exigence, avec cette raison (BR-189, BR-154, BR-156).
  - 6d. Si la levée s'interrompt avant d'être gardée dans l'état de la mission, alors elle ne compte pas : la mission reste arrêtée sur le rapport, et la vérification suivante la refait sur l'avis gardé (BR-89, BR-178).
  - 6e. Si l'agent arbitre juge corrigé un constat d'un lot, en nommant le commit et en disant comment il l'a vérifié, alors nunki le lève comme corrigé, au plus au niveau déclaré. Le commit est nommé « non attaqué par l'agent security » dans la pull request (BR-155, BR-187, BR-189, BR-167 ; décideur, 2026-12-22, Q2.49 b).
  - 7a. Si le codeur commite après la levée, dans le même lot, alors elle tient si le code que vise le constat n'a pas changé ; sinon, elle est caduque (BR-347). L'agent security contrôle tout changement hors des tests (BR-204).
  - 7b. Si le lot est terminé, alors la levée reste acquise. Le contrôle complet de la fonctionnalité juge ensuite le tout, et un constat déjà tranché y garde sa décision si son code n'a pas changé (BR-335, BR-347).
  - 7c. Si la mission a été rendue sur un problème majeur, alors elle ne repart que quand l'arbitre humain l'a tranché et la reprend, en disant ce qui a changé (UC-20 ; BR-181).

Source : SRC-1 § 3.1, § 4.3 (« Rien n'est inventé »), § 4.5 (les gestes `accept` et `iterate` ; « Les tours de sécurité sont bornés par le niveau d'exigence » ; « Le niveau d'exigence lie aussi le HQ » ; « Un constat accepté n'est pas un constat corrigé » ; « Rien ne se pousse en rouge » ; « La levée par `nunki` des seuls `LOW` et `INFO` » ; « Deux formes, et deux verbes » : `nunki mission accept --finding`, `--fixed-by` ; « `--because` n'est jamais facultatif » ; « Une acceptation vaut pour un `HEAD` » ; « Une levée tient ») ; périmètre 7 ; les gestes `nunki mission accept --because` et `nunki mission iterate [--override] [--because]`. SRC-1 § 4.5 disait qu'un constat au-dessus de `LOW` n'est levé que par l'humain, et que le HQ renvoie ; décideur, 2026-12-21, Q2.34 ; 2026-12-22, Q2.35 a (nunki accepte sur l'avis de l'agent arbitre, jusqu'au niveau déclaré), Q2.37 a. OD-3 (qui renvoie en mode autonome) : ce cas renvoie seul un rapport qui bloque, comme son option b ; pour les autres, l'avis de l'agent arbitre remplace l'arrêt (Q2.35 a). C-10 ; UC-6 pour la déclaration du niveau ; UC-16 pour la manière dont le décideur est prévenu. Décideur, 2026-12-15, Q2.5 a ; par analogie, décideur, 2026-12-19, Q2.25 a (*proposition IA*) ; décideur, 2026-12-21, Q2.29 a, Q2.30 a, Q2.31 a. Décideur, 2026-12-22, Q2.49 b (la correction que l'agent arbitre peut dire corrigée ; BR-189), Q2.65 a (tout changement du code de production est contrôlé ; BR-204), Q2.69 a (le faux positif ; BR-189). *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-20 : le retrait d'une levée. *Révisé le 2026-12-23* (décideur, 2026-12-22, Q2.88, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : plus de tours ; un volet dans un lot, un lot de correction à la fin.

### UC-20 — Reprendre une mission rendue à l'humain

- **Statut** : Validé
- **Acteur principal** : L'arbitre humain (SH-1 ou SH-4), jamais l'agent arbitre
- **Objectif** : Relancer une mission que nunki a rendue sur un problème majeur, une fois ce problème tranché, en disant ce qui a changé, au travail où elle s'est arrêtée.
- **Objectifs métier** : BO-1
- **Préconditions** : La mission est rendue sur un problème majeur (BR-180, BR-181). L'humain a lu la remise (IR-14). Il est nommé, et la session HQ peut le faire pour lui, sur son ordre (BR-171).
- **Garanties en cas de succès** : La mission est de nouveau en route, là où elle s'était arrêtée. Sa reprise est écrite avec sa raison, son auteur, sa date, et ce qu'elle rend. Un moniteur la veille, sauf si le décideur l'a coupé.
- **Garanties minimales** : Une reprise refusée ne change rien, et dit pourquoi. Une reprise interrompue est faite ou ne l'est pas : elle ne rend jamais deux fois. Aucun commit n'est perdu. Les décisions déjà prises restent.
- **Priorité** : Should (décideur, 2026-12-15, Q2.6) — relâché, une mission rendue sur un problème majeur ne peut que s'abandonner (UC-24) : coûteux, mais visible (SRC-1 § 4.5, « Et la main rendue se reprend »). Chaque reprise compte pour une intervention, sauf quand le problème vient d'un incident technique (BO-1 ; BR-181).
- **Scénario nominal** :
  1. L'arbitre humain lit la remise : le cas, la cause, ce qui a été tenté, les gestes possibles.
  2. Il lève la cause. Il tranche le point (UC-18, UC-19), relève la limite (UC-11), d'après l'évaluation jointe à la remise (BR-322), ou répare la panne, selon le cas (BR-257).
  3. Il reprend la mission, en disant ce qui a changé.
  4. Le système vérifie que la mission est rendue, et que rien ne reste à trancher (BR-257, BR-260).
  5. Le système écrit la reprise dans l'état et dans le fichier de suivi (BR-256). Il rend les essais que la cause avait épuisés, et eux seuls (BR-258).
  6. Le système répond : où la mission repart, ce qu'elle regagne, ce qui lui reste, et ce qui la retient encore.
  7. La mission repart au lot, au rôle ou à l'étape où elle s'était arrêtée, fin de la fonctionnalité comprise (BR-259), et suit UC-14 ou UC-23.
- **Extensions** :
  - 2a. Si la mission ne mérite pas d'être reprise, alors l'arbitre humain l'abandonne (UC-24).
  - 2b. Si le problème venait du cadre, alors il la recadre d'abord, sans toucher ni à la politique de risque, ni à la livraison déclarée, ni au niveau d'exigence s'il n'est pas le décideur (BR-286). Le recadrage ne reprend pas la mission (BR-248).
  - 2c. Si seul le décideur peut lever la cause, comme approuver des services, et que l'arbitre humain est un autre, alors la remise dit le décideur attendu (BR-121). La mission se reprend une fois son geste fait (BR-257).
  - 3a. Si aucune raison n'est donnée, ou si l'humain n'est pas nommé, alors la reprise est refusée (BR-256).
  - 4a. Si un point reste à trancher, ou si la limite atteinte n'a pas été relevée, alors la reprise est refusée, et le refus nomme ce qui manque (BR-257).
  - 4b. Si la mission n'est pas rendue (elle avance, elle est vérifiée, fusionnée, abandonnée ou archivée), alors la reprise est refusée, et le refus dit son état (BR-260).
  - 4c. Si l'état de la mission ne se lit pas, alors la reprise est refusée, et rien n'est réécrit (BR-260). Réparé hors de nunki, l'état se lit de nouveau, et la reprise passe. Sinon, le décideur le met de côté, après avoir vu ce qui serait perdu ; la mission s'abandonne, et une nouvelle la refait (BR-294, BR-295 ; UC-24).
  - 4d. Si la cause était une panne, alors le système ne demande pas de preuve de la réparation : il rejoue. Si la panne dure, c'est de nouveau un problème majeur (BR-257).
  - 5a. Si les volets d'un lot, ou les lots de correction de la mission, sont épuisés, alors la reprise en accorde un seul (BR-258).
  - 5b. Si deux reprises arrivent ensemble, alors une seule est faite. L'autre est refusée : la mission n'est plus rendue (BR-259).
  - 5c. Si le système est interrompu, alors la reprise est faite en entier ou pas du tout (BR-259).
  - 7a. Si la mission est aussi retenue ou gelée, alors elle n'est plus rendue, mais elle reste retenue. La réponse le dit, et la retenue se lève par UC-17 (BR-260).
  - 7b. Si la fenêtre du compte est passée, alors la mission attend sa remise à zéro (BR-98).
  - 7c. Si la livraison était en cours, alors elle reprend à son étape enregistrée, après une lecture de la forge (BR-196).

Source : SRC-1 § 4.5 (« Et la main rendue se reprend », « La boucle est bornée, et la borne est un paramètre ») ; périmètre 6 et 7 ; OD-10 a (décideur, 2026-12-22, Q2.73 a). SRC-1 § 4.5 rendait aussi la mission en décision attendue ; décideur, 2026-12-21, Q2.34 et 2026-12-22, Q2.37 a : nunki ne la rend plus que sur un problème majeur (BR-180, BR-181). UC-16 pour la manière dont le décideur est prévenu. *Rédigé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22). L'existant est gardé pour la raison obligatoire, les tentatives rendues entières et le volet accordé un par un. Le reste vient des quatre cas de BR-180. *Révisé le 2026-12-22* : décideur, Q2.60 a, Q2.70, Q2.75 ; *Proposition IA* de l'analyste métier, lots K (ce que seul le décideur peut lever), L (l'état illisible) et O (la limite atteinte, l'évaluation jointe). *Révisé le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 et Q2.92.

### UC-21 — Relire une mission vérifiée et renvoyer au codeur ce qui est refusé

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Relire, s'il le choisit, le code d'une mission vérifiée avant sa fusion, en rejouant au besoin une preuve, et renvoyer au codeur, avec sa raison, ce qui ne doit pas partir.
- **Objectifs métier** : BO-7
- **Préconditions** : La mission est vérifiée, ou l'un de ses lots est terminé, et elle n'est pas fusionnée. Son slot existe encore. Le décideur a choisi de la relire : rien ne le lui demande (BR-179).
- **Garanties en cas de succès** : Ce que le décideur refuse est renvoyé au codeur avec sa raison, et ne sera pas fusionné par nunki sans être vérifié de nouveau. S'il ne refuse rien, la mission suit sa livraison déclarée, inchangée.
- **Garanties minimales** : nunki n'attend jamais la fin d'une relecture (BR-261). Lire et rejouer ne changent rien à la mission. Un renvoi refusé ne change rien, et dit pourquoi.
- **Priorité** : Should (décideur, 2026-12-15, Q2.6) — relâché, une branche vérifiée qui porte un commit hors de son sujet part telle quelle ou s'abandonne (SRC-1 § 4.5). La relecture n'est plus une étape : nunki pousse, ouvre la pull request et fusionne seul, sans l'attendre (décideur, 2026-12-22, Q2.36 a). Relire avant la fusion compte pour une intervention (BO-9 ; décideur, 2026-11-29, Q1.27 a).
- **Scénario nominal** :
  1. Le décideur retient la mission, s'il veut du temps avant la fusion (UC-17).
  2. Il lit la stack de la mission, lot par lot, son résumé de vérification et les décisions prises (IR-16).
  3. Il rejoue au besoin une preuve. Le système la joue sur une copie propre du commit jugé, et rend sa sortie (BR-262).
  4. Il refuse une partie du travail, et la renvoie au codeur avec sa raison.
  5. Le système écrit le renvoi, ouvre un lot de correction en haut de la stack, avec cette raison pour cause, et dit combien de lots de correction restent (BR-263, BR-332).
  6. Le décideur lève sa retenue, s'il en a posé une. Le codeur corrige. Une fois ce lot terminé, la fin de la fonctionnalité se rejoue en entier, et la mission est de nouveau vérifiée (UC-14).
  7. La mission vérifiée reprend sa livraison déclarée (BR-196), sauf en 5e.
- **Extensions** :
  - 1a. Si le décideur ne retient pas la mission, alors nunki la livre pendant qu'il lit, et peut la fusionner avant qu'il ait fini (BR-261).
  - 3a. Si un run ou une campagne occupe le slot, alors le rejeu est refusé, et le dit (BR-17, BR-262).
  - 3b. Si la preuve échoue ou ne peut pas se jouer, alors le système le rend tel quel. La mission reste vérifiée : c'est au décideur de renvoyer (BR-262).
  - 4a. Si le décideur ne refuse rien, alors il n'a rien à dire à nunki, sauf lever sa retenue.
  - 4b. Si aucune raison n'est donnée, alors le renvoi est refusé (BR-263).
  - 4c. Si celui qui relit est un autre humain que le décideur, et que le système sait le nommer, alors son renvoi vaut de même, signé de son nom (BR-171, BR-263).
  - 4d. Si des lots prévus ne sont pas encore terminés, alors le lot relu ne se rouvre pas : le lot de correction s'ouvre après le dernier lot prévu (BR-263, BR-332).
  - 5a. Si la borne des lots de correction est atteinte, alors celui-ci s'ouvre quand même : un humain l'a décidé (BR-263, BR-333).
  - 5b. Si des pull requests sont ouvertes, alors elles le restent, rien n'est fusionné, et la correction se pose au-dessus (BR-264).
  - 5c. Si la mission est déjà fusionnée ou archivée, alors le renvoi est refusé : il vient trop tard. Le refus nomme le commit fusionné, et la suite est une nouvelle mission (BR-264).
  - 5d. Si la forge ne répond pas, alors le renvoi est écrit, et la réponse dit que la fusion est inconnue (BR-264).
  - 5e. Si la pull request a été fermée sans fusion, ou si le décideur avait poussé lui-même, alors le renvoi est accepté. Une fois la mission de nouveau vérifiée, nunki ne pousse rien seul : le décideur ordonne le push (BR-285).
  - 5f. Si la livraison s'était arrêtée à la pull request, et que celle-ci porte un conflit ou un check rouge, alors nunki n'a rien renvoyé seul. Celui qui doit fusionner renvoie la mission au codeur, avec cette raison, ou s'en charge lui-même (BR-169, BR-200, BR-206).

Source : SRC-1 § 4.2 (ligne `nunki exec` du tableau des verbes), § 4.5 (« Et une mission vérifiée se relit avant de se pousser ») ; périmètre 7. SRC-1 § 4.5 faisait de la relecture l'étape avant le push ; décideur, 2026-12-22, Q2.36 a (nunki livre seul jusqu'à la fusion) ; décideur, 2026-11-29, Q1.27 a. *Rédigé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-179, BR-195, BR-196 et BR-227. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : tout humain nommé peut renvoyer (Q2.30 a), la pull request fermée, et l'arrêt à la pull request. *Révisé le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 : un lot de correction, plus un volet.

### Règles métier

Les règles de UC-18, UC-19, UC-20 et UC-21. BR-256 à BR-260 sont propres à UC-20, et BR-261 à BR-264 à UC-21. UC-20 applique aussi BR-17, BR-89, BR-93, BR-95, BR-97, BR-99, BR-107, BR-109, BR-118, BR-136, BR-176, BR-196, BR-205, BR-225, BR-248 et BR-333. UC-21 applique aussi BR-17, BR-90, BR-157, BR-165, BR-179, BR-195, BR-196, BR-330, BR-332 et BR-333. BR-204, écrite avec UC-14, sert aussi UC-19. BR-173 à BR-181 leur sont communes : l'avis de l'agent arbitre, ce que nunki en fait, et le problème majeur ; elles servent aussi UC-14, UC-20 et UC-23. UC-18 applique aussi BR-17, BR-95, BR-96, BR-99, BR-109, BR-112, BR-121, BR-123 et BR-332. UC-19 applique aussi BR-17, BR-89, BR-96, BR-107, BR-108, BR-109, BR-121, BR-123, BR-332, BR-333, BR-334 et BR-335, et BR-138, BR-139 et BR-140, écrites avec UC-18. BR-149, écrite avec UC-18, sert aussi UC-22 et UC-23. BR-227, BR-304 et BR-305 servent aussi UC-23 ; BR-347 sert aussi UC-14, et UC-19 applique aussi BR-346, écrite avec UC-23. UC-20 applique aussi BR-283 et BR-286, et UC-21, BR-169, BR-171, BR-200, BR-206, BR-285 et BR-308, écrites avec d'autres cas.

### BR-137 — Seul un humain tient un survivant pour équivalent

- **Statut** : Remplacé par BR-173 (2026-12-22, décideur, Q2.34 : nunki tient aussi un survivant pour équivalent, sur l'avis de l'agent arbitre)
- **Règle** : Le système ne doit tenir un survivant pour équivalent que sur un avis donné par un humain.
- **Critère de conformité** : un survivant reçoit l'une de trois issues : tué par un test nommé, reconnu comme bug et figé dans un test nommé, ou équivalent. Les deux premières sont du code : le codeur les écrit, et le système contrôle que le test nommé existe. La troisième est un jugement qu'aucune machine ne vérifie. Seul un humain la donne, ou la session HQ sur l'ordre d'un humain. Un geste de la session HQ sur l'ordre du décideur compte comme une intervention (Q2.5 a). Un avis d'équivalence trouvé dans ce que le codeur écrit rend la porte de mutation rouge, et il est nommé. Une proposition, du codeur ou de nunki, n'est jamais un avis. Ce qu'une politique de risque déclarée d'avance peut trancher au nom du décideur est dans BR-182 et BR-187.
- **Exemples** :
  - BR-137.E1 (nominal) — Étant donné le survivant « m-7 » de « m1 », sans issue, quand l'arbitre humain le déclare équivalent avec la raison « le tampon est réécrit avant d'être lu », alors « m-7 » a un avis d'équivalence, signé de l'arbitre humain.
  - BR-137.E2 (échec) — Étant donné le codeur de « m1 » qui écrit lui-même « m-7 » équivalent, quand la porte de mutation se joue, alors elle est rouge, et elle nomme « m-7 ».
  - BR-137.E3 (limite) — Étant donné le codeur de « m1 » qui propose « m-7 » équivalent, avec sa phrase, quand la porte de mutation se joue, alors la proposition compte pour que la mission continue, et « m-7 » n'a aucun avis.
- **Source** : SRC-1 § 4.4, porte 7 (« Qui écrit quoi » : la troisième issue « n'est acceptée que de la main de l'humain ou du HQ » ; « Un `equivalent` venu du fichier de l'agent rend la porte rouge et est nommé » ; « Le codeur propose, le HQ tranche »). Décideur, 2026-12-15, Q2.5 a. Remplacée le 2026-12-22 par BR-173 (décideur, Q2.34).
- **Justification** : laisser le noté remplir la seule case que personne ne peut contrôler, c'est une porte qui se vide toute seule (SRC-1 § 4.4).
- **Priorité** : Must — relâchée, un codeur déclarerait équivalent ce qu'il ne sait pas tuer, et la porte de mutation se viderait sans que personne le voie.
- **Cas d'utilisation** : UC-18, UC-27

### BR-138 — Une décision qui tranche porte sa raison

- **Statut** : Validé
- **Règle** : Si un humain donne un avis d'équivalence, accepte un survivant tel quel, refuse une proposition ou lève un constat sans raison, alors le système doit refuser la décision.
- **Critère de conformité** : rien n'est écrit avant que la raison soit donnée. Une raison faite de blancs n'est pas une raison. Une ratification porte la phrase de la proposition, sauf si l'humain en donne une autre. Un renvoi au codeur sur des constats peut se faire sans raison ; donnée, elle va au codeur (BR-156). La raison est gardée avec la décision, son auteur et sa date, et paraît dans le fichier de suivi. Un avis de l'agent arbitre sans raison n'applique rien (BR-176).
- **Exemples** :
  - BR-138.E1 (nominal) — Étant donné « m1 » arrêtée sur un rapport de sécurité, quand l'arbitre humain le lève avec la raison « le service n'est joignable que du réseau interne », alors la levée est gardée avec cette raison, son auteur et sa date.
  - BR-138.E2 (échec) — Étant donné la proposition sur « m-7 », quand l'arbitre humain la refuse sans raison, alors rien n'est écrit, et la proposition reste en attente.
  - BR-138.E3 (échec) — Étant donné « m1 » arrêtée sur un rapport de sécurité, quand l'arbitre humain le lève avec une raison faite de blancs, alors rien n'est levé.
  - BR-138.E4 (limite) — Étant donné la proposition sur « m-7 », avec sa phrase, quand l'arbitre humain la ratifie sans donner de phrase, alors l'avis porte la phrase de la proposition.
- **Source** : SRC-1 § 4.4 (« `--refuse <survivant> --because <pourquoi>` » ; `--ratify` écrit l'avis « avec la phrase de la proposition sauf si `--because` la remplace »), § 4.5 (« `--because` n'est jamais facultatif : un risque accepté sans raison n'est pas accepté, il est oublié » ; pour `iterate`, « Sur un `FINDINGS`, `--because` est facultatif »). *Révisée le 2026-12-22* (décideur, Q2.34) : la règle vaut pour la décision d'un humain ; l'avis de l'agent arbitre sans raison relève de BR-176. *Révisée le 2026-12-22* (décideur, Q2.38 a) : le survivant accepté tel quel.
- **Justification** : un risque accepté sans raison n'est pas accepté, il est oublié (SRC-1 § 4.5). Un avis sans phrase ne se relit pas à la campagne suivante.
- **Priorité** : Must — relâchée, un risque ou une équivalence serait accepté sans que personne puisse dire pourquoi.
- **Cas d'utilisation** : UC-18, UC-19

### BR-139 — Une décision que le système ne sait pas attribuer est refusée

- **Statut** : Validé
- **Règle** : Si le système ne sait pas nommer l'humain qui tranche, alors il doit refuser la décision, et dire pourquoi.
- **Critère de conformité** : la règle vaut pour un avis d'équivalence, un survivant accepté tel quel, une ratification, un refus, le retrait d'un avis, d'une levée ou d'une acceptation, une levée de constat, un renvoi au codeur, un recadrage, la reprise d'une mission rendue, la mise de côté d'un état illisible (BR-295) et un abandon, quand un humain les donne. Le nom vient des mêmes sources que celui de qui cadre (BR-64). Une identité déclarée illisible ne nomme personne (BR-65). Le système n'écrit jamais « l'humain » comme un nom. La levée de nunki sur les seuls `LOW` et `INFO` est marquée comme la sienne, et cette règle ne la touche pas (BR-151). Une décision que nunki prend sur l'avis de l'agent arbitre est signée « nunki, sur l'avis de l'agent arbitre » (BR-177), et cette règle ne la touche pas non plus.
- **Exemples** :
  - BR-139.E1 (nominal) — Étant donné un arbitre humain que son identité déclarée nomme « Alice », quand il refuse la proposition sur « m-7 » avec sa raison, alors le refus est signé « Alice ».
  - BR-139.E2 (échec) — Étant donné une machine où rien ne nomme l'humain, quand il ratifie la proposition sur « m-7 », alors la ratification est refusée, et le système dit qu'il ne sait pas qui tranche.
  - BR-139.E3 (échec) — Étant donné une identité déclarée illisible, quand l'humain lève un rapport de sécurité avec sa raison, alors la levée est refusée.
- **Source** : décideur, 2026-12-21, Q2.29 a (« la refuser, comme pour les services »), par analogie avec la décision sur les approbations des services (décideur, 2026-12-19, Q2.25 a ; BR-88). SRC-1 § 4.3 (« Rien n'est inventé » : nunki dit qu'il ne sait pas « plutôt que d'écrire « l'humain » comme s'il s'agissait d'un nom »), § 4.5 (la levée de nunki est « marquée comme celle de `nunki` et non d'une personne »). *Révisée le 2026-12-22* : décideur, Q2.34 (les décisions de nunki sur l'avis de l'agent arbitre sont hors de la règle), Q2.38 a (le survivant accepté tel quel), Q2.60 a ; *Proposition IA* de l'analyste métier, lots G (le retrait), H2 (le recadrage, la reprise, l'abandon) et L (la mise de côté d'un état). *Révisée le 2026-12-23* (décideur, Q2.94 a) : plus de plan à valider.
- **Justification** : BO-4 compte les décisions qui ne viennent ni d'un humain ni d'une règle déclarée d'avance. Une décision signée « l'humain » ne se compte pas, et ne se relit pas quand ils sont deux.
- **Priorité** : Must — relâchée, un risque accepté ou une équivalence n'aurait pas d'auteur, et BO-4 ne pourrait pas se mesurer.
- **Cas d'utilisation** : UC-11, UC-18, UC-19, UC-20, UC-21, UC-24

### BR-140 — Une décision s'applique à l'état présent de la mission

- **Statut** : Validé
- **Règle** : Le système doit appliquer chaque décision sur l'état de la mission tel qu'il est quand elle s'écrit.
- **Critère de conformité** : une décision tient le slot de sa mission le temps de s'écrire, comme les autres gestes qui changent son état ; le second refuse, et nomme le premier (BR-17). Une décision de nunki sur l'avis de l'agent arbitre s'écrit pendant la vérification, qui tient le slot (BR-178). Une décision ne s'écrit jamais sur un état qu'un autre geste a changé depuis qu'elle l'a lu. Aucune n'en efface une autre. Un état qui ne se lit pas refuse la décision : seul un état absent veut dire « pas démarrée » (BR-123). La mission est alors rendue, et le décideur met cet état de côté, ou le fait réparer (BR-294, BR-295). Un état mis de côté n'est pas un état absent : il refuse aussi toute décision, sauf l'abandon (BR-266). Les gestes sur un agent ne sont jamais refusés pour elle (BR-128).
- **Exemples** :
  - BR-140.E1 (nominal) — Étant donné « m1 » arrêtée sur un rapport de sécurité, et aucun autre geste sur elle, quand l'arbitre humain lève le rapport, alors la levée s'écrit sur l'état présent de « m1 ».
  - BR-140.E2 (échec) — Étant donné une vérification de « m1 » en cours, quand l'arbitre humain ratifie une proposition, alors la ratification est refusée, et elle nomme la vérification.
  - BR-140.E3 (limite) — Étant donné « m1 » vérifiée, quand l'arbitre humain la renvoie au codeur pendant que le décideur la pousse, alors le second geste refuse et nomme le premier, et celui qui passe n'efface pas l'autre.
  - BR-140.E4 (échec) — Étant donné l'état de « m1 » qui ne se lit pas, quand l'arbitre humain refuse une proposition, alors rien n'est écrit, et le système dit qu'il ne lit pas l'état, jamais que « m1 » n'a pas démarré.
- **Source** : SRC-1 § 4.2 (le verrou couvre les verbes qui changent l'état d'un slot, dont `nunki push` ; le second « refuse et nomme le premier »), § 4.4 (« Un avis contre un état de mission illisible est refusé : seul un état absent veut dire « pas démarrée » »). Décideur, 2026-12-21, Q2.31 a (les décisions d'un humain entrent dans BR-17). *Proposition IA* pour la garantie qu'aucune décision n'en efface une autre : SRC-1 n'en dit rien. Par analogie, BR-80 et BR-132. *Révisée le 2026-12-22* (décideur, Q2.34) : les décisions de nunki sur l'avis de l'agent arbitre. *Révisée le 2026-12-22* (décideur, Q2.60 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : ce qui sort une mission d'un état illisible.
- **Justification** : deux décisions qui se croisent en perdent une : une levée effacée par un renvoi, ou un push qui réécrit l'état après un renvoi. La décision perdue ne se voit pas.
- **Priorité** : Must — relâchée, une décision d'un humain ou de nunki pourrait disparaître sans bruit, et la mission partirait sur une décision que personne n'a prise.
- **Cas d'utilisation** : UC-18, UC-19

### BR-141 — Un refus rouvre le survivant

- **Statut** : Validé
- **Règle** : Quand un humain refuse une proposition d'équivalence, ou que nunki juge un survivant à traiter sur l'avis de l'agent arbitre, le système doit rouvrir le survivant.
- **Critère de conformité** : le système retire la proposition, s'il y en a une, et inscrit le refus sur le survivant, avec sa raison et son auteur : l'humain nommé, ou « nunki, sur l'avis de l'agent arbitre ». Il écrit la raison, datée, dans le fichier de suivi, que le run suivant du codeur lit. « À traiter » n'est pas une issue : le codeur doit tuer le survivant ou le figer. Une nouvelle proposition du codeur sur un survivant refusé n'est pas une issue, et elle compte pour le désaccord (BR-186). Un avis d'équivalence donné plus tard efface le refus. Un refus passe toujours à la campagne suivante, même sous un autre identifiant, dès que le fichier et la description sont les mêmes. Si le codeur avait déjà fini le lot, le refus le lui renvoie en volet, avec le refus pour cause ; en haut de la stack, il ouvre un lot de correction (BR-332). La borne atteinte, c'est un problème majeur (BR-109, BR-333, BR-180).
- **Exemples** :
  - BR-141.E1 (nominal) — Étant donné la proposition du codeur sur « m-7 », quand l'arbitre humain la refuse avec la raison « la branche morte est atteinte par l'entrée vide », alors « m-7 » est rouvert, et le run suivant du codeur lit cette raison.
  - BR-141.E2 (échec) — Étant donné « m-7 », refusé, quand le codeur le propose de nouveau équivalent, alors ce n'est pas une issue, et la porte de mutation compte « m-7 » sans issue.
  - BR-141.E3 (limite) — Étant donné « m-7 », refusé, et une campagne suivante où la même mutation porte l'identifiant « m-9 », quand cette campagne s'enregistre, alors « m-9 » porte le refus.
  - BR-141.E4 (limite) — Étant donné « L1 » fini par le codeur, ses autres contrôles verts, quand l'agent arbitre juge à traiter le survivant « m-7 », qui porte une proposition, alors « L1 » retourne au codeur en volet, avec le refus pour cause.
  - BR-141.E5 (nominal) — Étant donné « m-7 » soumis à l'agent arbitre, quand il le juge à traiter avec la raison « l'entrée vide atteint la branche », alors « m-7 » est rouvert, le refus est signé « nunki, sur l'avis de l'agent arbitre », et le run suivant du codeur lit cette raison.
- **Source** : SRC-1 § 4.4 (`--refuse` « retire la proposition, inscrit le refus sur le survivant dans `MUTANTS.json`, le rouvre, et écrit la raison dans `FOLLOWUP_HQ.md`, que le prochain run du codeur lit. Un avis donné plus tard efface le refus » ; une phrase n'est pas une issue « sur un survivant dont le HQ a déjà refusé la proposition » ; « Un refus est toujours reporté »). Le renvoi au codeur une fois le lot fini : *Proposition IA*, tirée de l'existant (`src/findings.rs`, `refuse_proposal`) ; SRC-1 ne le dit pas. *Révisée le 2026-12-22* (décideur, Q2.34, précisé le 2026-12-22 : l'issue « à traiter » de l'agent arbitre) ; *Proposition de SRC-2* : « En désaccord, il refuserait, et rouvrirait le survivant » (SRC-2 § 4.6). *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 : le lot, et non la mission vérifiée.
- **Justification** : un refus qui ne rouvre rien laisserait la proposition compter. Un refus perdu au changement d'identifiant ferait d'une proposition refusée une issue.
- **Priorité** : Must — relâchée, une équivalence refusée compterait encore, et la porte de mutation passerait sur un survivant que personne n'a tué.
- **Cas d'utilisation** : UC-18

### BR-142 — Un avis d'équivalence donné sur une autre campagne ne revient que comme proposition

- **Statut** : Validé
- **Règle** : Quand une campagne retrouve une mutation qu'un avis a tranchée sur une autre campagne, le système doit en faire une proposition, jamais un avis.
- **Critère de conformité** : une même mutation, c'est le même fichier et la même description, jamais la même ligne. D'une campagne à la suivante de la mission, la correspondance est exacte (le même identifiant), ou large : un autre identifiant, une seule paire avant et une seule maintenant, et un code remplacé qui n'apparaît qu'une fois dans son fichier. Sinon, rien n'est proposé. D'une autre mission, la proposition vient du registre des équivalences du projet (BR-144) : une seule entrée et un seul survivant sur ce fichier et cette description, la même empreinte du code remplacé, et ce code une seule fois dans son fichier. La proposition dit sa source, et porte la phrase de l'avis avec le commit où il a été donné ; celle du registre porte aussi sa mission et sa date. Les seuls avis d'une campagne sont ceux qu'un humain, ou nunki sur l'avis de l'agent arbitre, a donnés sur elle. Une proposition reportée est jugée de nouveau par l'agent arbitre (BR-184, BR-185). Une proposition du codeur n'est jamais reportée : il la réécrit.
- **Exemples** :
  - BR-142.E1 (nominal) — Étant donné l'avis sur « m-7 » donné à la campagne du commit « c1 » de « m1 », quand la campagne du commit « c2 » retrouve la même mutation, alors « m-7 » porte une proposition de nunki, marquée reportée, avec la phrase de l'avis et « c1 ».
  - BR-142.E2 (nominal) — Étant donné un avis au registre sur une mutation du fichier « lecteur », donné sur « m1 », quand une campagne de « m2 » retrouve cette mutation, avec la même empreinte, alors le survivant porte une proposition venue du registre, qui nomme « m1 », son commit et sa date.
  - BR-142.E3 (limite) — Étant donné deux survivants de la campagne suivante sur le fichier et la description d'un survivant tranché, sous d'autres identifiants, quand la campagne s'enregistre, alors aucun ne reçoit de proposition.
- **Source** : SRC-1 § 4.4 (« D'une campagne à la suivante, un avis devient une proposition » : l'avis n'est « jamais reporté comme avis » ; « Deux niveaux de correspondance » ; « Le registre propose, il ne tranche jamais »). *Révisée le 2026-12-22* (décideur, Q2.34) : les avis que nunki donne sur l'avis de l'agent arbitre, et le nouveau jugement des propositions reportées.
- **Justification** : rien ne prouve que le mutant d'aujourd'hui est celui d'hier. Un avis qui se reporte seul est une porte qui se vide seule (SRC-1 § 4.4).
- **Priorité** : Must — relâchée, un avis donné sur un code passerait sur un autre code qui lui ressemble, sans que personne le juge.
- **Cas d'utilisation** : UC-18

### BR-143 — Un registre illisible ne propose rien

- **Statut** : Validé
- **Règle** : Si le registre des équivalences du projet ne se lit pas, alors le système ne doit rien en proposer.
- **Critère de conformité** : un registre vide compte comme illisible. Le fichier de suivi dit que le registre ne se lit pas. Une étendue de code qui ne se lit pas ne correspond à rien. Le registre est dans le home du projet, jamais dans le dépôt, et jamais à portée d'un agent. Il se lit et s'écrit sous son propre verrou. Une proposition du registre n'est pas reportée : la campagne suivante lui redemande.
- **Exemples** :
  - BR-143.E1 (nominal) — Étant donné un registre lisible qui porte un avis sur la mutation de « m-7 », quand la campagne de « m2 » s'enregistre, alors « m-7 » reçoit une proposition du registre.
  - BR-143.E2 (échec) — Étant donné un registre qui ne se lit pas, quand la campagne de « m2 » s'enregistre, alors aucun survivant ne reçoit de proposition du registre, et le fichier de suivi dit pourquoi.
  - BR-143.E3 (limite) — Étant donné un registre vide, quand la campagne de « m2 » s'enregistre, alors il ne propose rien, et le fichier de suivi le dit.
- **Source** : SRC-1 § 4.4 (« Fermé par défaut. Un registre illisible (un fichier vide compris) ne propose rien, et `FOLLOWUP_HQ.md` le dit » ; « jamais dans le dépôt, jamais monté dans un conteneur » ; « Le registre est lu et écrit sous son propre verrou »).
- **Justification** : un registre lu à moitié proposerait sur une base que personne ne voit.
- **Priorité** : Should — relâchée, un registre abîmé proposerait des avis à des mutants qu'ils ne concernent pas ; chaque proposition coûte un refus : coûteux, mais visible.
- **Cas d'utilisation** : UC-18

### BR-144 — Un avis d'équivalence n'entre au registre que sur un mutant identifié sans doute

- **Statut** : Validé
- **Règle** : Si le mutant d'un avis n'est pas identifié sans doute, alors le système ne doit pas inscrire l'avis au registre des équivalences du projet.
- **Critère de conformité** : la règle vaut pour l'avis d'un humain et pour celui que nunki donne sur l'avis de l'agent arbitre. Un mutant est identifié sans doute quand la campagne de l'avis porte un seul survivant sur son fichier et sa description, que l'étendue du code remplacé est connue, et que ce code n'apparaît qu'une fois dans son fichier. Sinon, l'avis vaut pour sa mission seulement, et le système dit pourquoi il n'entre pas au registre. Une entrée garde le fichier, la description, l'empreinte et la longueur du code remplacé, la phrase, son auteur, la mission, le commit et la date. Trancher de nouveau la même mutation remplace son entrée. Un refus, une proposition ou un survivant accepté tel quel n'entre jamais au registre. Un registre qui ne peut être écrit laisse l'avis valoir pour sa mission, et le système dit que le registre est resté tel quel.
- **Exemples** :
  - BR-144.E1 (nominal) — Étant donné « m-7 », seul survivant sur son fichier et sa description, dont le code remplacé n'apparaît qu'une fois, quand l'arbitre humain le déclare équivalent, alors l'avis entre au registre.
  - BR-144.E2 (limite) — Étant donné « m-7 » dont le code remplacé apparaît deux fois dans son fichier, quand nunki le déclare équivalent sur l'avis de l'agent arbitre, alors l'avis vaut pour « m1 » seulement, et le système dit pourquoi il n'entre pas au registre.
  - BR-144.E3 (échec) — Étant donné la proposition sur « m-7 », quand l'arbitre humain la refuse, alors rien n'entre au registre.
- **Source** : SRC-1 § 4.4 (« Le registre des équivalences du projet » : « Inscrit seulement quand le mutant est identifié sans doute » ; « L'entrée » ; « Une proposition ou un refus n'y entre jamais » ; « Trancher de nouveau la même mutation remplace son entrée »). Le registre qui ne peut être écrit : *Proposition IA*, tirée de l'existant (`src/equivalences.rs`, `Registered::Not`). *Révisée le 2026-12-22* (décideur, Q2.34) : l'avis de nunki sur l'avis de l'agent arbitre, et le survivant accepté tel quel (*proposition IA*).
- **Justification** : un avis vaut pour le projet, pas pour une mission. Mais un avis sur un mutant mal identifié proposerait, ailleurs, une équivalence pour un autre code.
- **Priorité** : Should — relâchée, le registre proposerait des avis sur un autre code ; chaque proposition se juge de nouveau : coûteux, mais visible.
- **Cas d'utilisation** : UC-18, UC-27

### BR-145 — Retirer un avis d'équivalence le retire du registre d'abord

- **Statut** : Validé
- **Règle** : Quand un humain nommé retire un avis d'équivalence, le système doit le retirer du registre avant de le retirer de la mission.
- **Critère de conformité** : le retrait vaut aussi pour la proposition que nunki a faite de cet avis. Si le registre ne peut être verrouillé, lu ou écrit, le retrait échoue, ne change rien, ni au registre ni dans la mission, et dit pourquoi. Avant la fusion, le survivant est de nouveau à trancher, et la mission devient ce que dit BR-305, texte publié compris (BR-292). nunki ne redonne pas de lui-même l'équivalence retirée : seul un humain nommé le peut. Après la fusion, le retrait vaut encore pour le registre, donc pour les autres missions ; il ne change rien à ce qui est fusionné, et le système le dit.
- **Exemples** :
  - BR-145.E1 (nominal) — Étant donné l'avis sur « m-7 », inscrit au registre, quand « Alice » le retire, alors il n'est plus au registre, ni dans « m1 ».
  - BR-145.E2 (échec) — Étant donné un registre qui ne peut être écrit, quand « Alice » retire l'avis sur « m-7 », alors rien ne change, ni au registre ni dans « m1 », et le système dit pourquoi.
- **Source** : SRC-1 § 4.4 (« Lever. `--lift <survivant>` retire un avis, ou la proposition que `nunki` en a faite, du registre d'abord, puis de la mission. Si le registre ne peut être verrouillé, lu ou écrit, il échoue et ne change rien »). *Révisée le 2026-12-22* : décideur, Q2.54 a ; *Proposition IA* de l'analyste métier, lots G (ce que devient la mission), K (tout humain nommé, comme en BR-171) et L (le texte publié après un retrait).
- **Justification** : un avis retiré de la mission mais resté au registre reviendrait, proposé, à la mission suivante.
- **Priorité** : Should — relâchée, un avis qu'un humain a retiré reviendrait proposé ailleurs ; il coûterait un refus : coûteux, mais visible.
- **Cas d'utilisation** : UC-18, UC-27

### BR-146 — Tout ratifier tranche exactement la liste montrée

- **Statut** : Validé
- **Règle** : Quand l'arbitre humain ratifie d'un coup toutes les propositions en attente, le système doit trancher exactement la liste qu'il lui a montrée.
- **Critère de conformité** : le système montre d'abord chaque proposition, avec sa source et sa phrase, puis fait de chacune un avis, avec la phrase montrée. Si une proposition a changé depuis la liste (refusée, ratifiée, ou sa phrase changée), rien n'est ratifié, et le système demande de relister. S'il s'arrête en route, il dit lesquelles il a tranchées, si celle où il s'est arrêté est écrite, et que rien après n'a été touché.
- **Exemples** :
  - BR-146.E1 (nominal) — Étant donné trois propositions en attente sur « m1 », quand l'arbitre humain les ratifie toutes, alors le système les montre, puis en fait trois avis, chacun avec la phrase montrée.
  - BR-146.E2 (échec) — Étant donné trois propositions montrées, dont l'une est refusée avant la ratification, quand l'arbitre humain les ratifie toutes, alors aucune n'est ratifiée, et le système demande de relister.
  - BR-146.E3 (limite) — Étant donné trois propositions montrées, quand la ratification s'arrête à la deuxième, alors le système dit que la première est tranchée, ce qu'il en est de la deuxième, et que la troisième n'est pas touchée.
- **Source** : SRC-1 § 4.4 (« `--ratify --all` ratifie toutes les propositions en attente : il imprime d'abord chacune avec sa source et sa phrase, puis tranche exactement la liste imprimée, ou rien ; s'il s'arrête en route, il dit lesquelles il a tranchées »).
- **Justification** : l'arbitre humain ne tranche que ce qu'il a lu. Une ratification d'un coup qui prendrait une proposition arrivée après la liste trancherait sans lui.
- **Priorité** : Must — relâchée, une équivalence que l'arbitre humain n'a jamais lue deviendrait un avis.
- **Cas d'utilisation** : UC-18

### BR-147 — Une demande de décision ne nomme que des survivants sans issue

- **Statut** : Validé
- **Règle** : Si la demande de décision d'un codeur nomme autre chose qu'un survivant sans issue, ou ne nomme aucun survivant, alors le système doit la compter comme une tentative échouée.
- **Critère de conformité** : un survivant sans issue n'a ni avis, ni issue du codeur, ni proposition valide. Un survivant qui porte une proposition valide ne peut donc pas être nommé. Un survivant déjà jugé à traiter ne peut pas l'être non plus (BR-183). La seule décision qu'un codeur peut attendre porte sur un survivant. Une demande valide ne rend pas la mission : ses survivants vont à l'agent arbitre, sans consommer de tentative (BR-184). La raison d'une demande refusée va au fichier de suivi, pour la tentative suivante (BR-94).
- **Exemples** :
  - BR-147.E1 (nominal) — Étant donné « m-7 » sans issue, quand le codeur finit le lot « L3 » en demandant une décision sur « m-7 », alors « m-7 » est soumis à l'agent arbitre, sans consommer de tentative, et « m1 » n'est pas rendue.
  - BR-147.E2 (échec) — Étant donné « m-7 », qui porte une proposition valide, quand le codeur demande une décision sur « m-7 », alors c'est une tentative échouée du lot « L3 », et le fichier de suivi dit pourquoi.
  - BR-147.E3 (échec) — Étant donné un codeur qui demande une décision sans nommer de survivant, quand la vérification relit son run, alors c'est une tentative échouée du lot.
- **Source** : SRC-1 § 4.5 (« Une décision attendue n'est pas une borne épuisée » : `nunki` « vérifie que chaque identifiant nommé est un survivant de `MUTANTS.json` sans issue […] — une ligne qui n'en nomme aucun est une tentative échouée » ; « Un survivant qui porte déjà une proposition valide n'est pas « sans issue » et ne peut pas être nommé »), § 4.4 (« Un survivant qui porte une proposition valide n'est plus « sans issue » »). *Révisée le 2026-12-22* (décideur, Q2.34) : SRC-1 § 4.5 disait qu'une demande valide rend la mission en décision attendue ; ses survivants vont maintenant à l'agent arbitre. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique : la priorité passe de *Must* à *Should*, selon la convention du § 1.
- **Justification** : sans ce contrôle, la demande de décision serait une sortie libre : un lot rejoué sans rien à trancher, sans tentative consommée.
- **Priorité** : Should — relâchée, un codeur ferait juger l'agent arbitre pour rien, et rejouerait un lot sans tentative consommée : coûteux, mais visible au suivi, et borné par les limites de la mission (BR-67).
- **Cas d'utilisation** : UC-18

### BR-148 — Sur une campagne incomplète, le renvoi au codeur porte sa raison

- **Statut** : Validé
- **Règle** : Si un renvoi au codeur des survivants d'une campagne incomplète n'a pas de raison, alors le système doit refuser le renvoi.
- **Critère de conformité** : chaque lot a sa campagne, et une campagne incomplète ne rend jamais la porte de mutation verte (BR-112). Le système la soumet à l'agent arbitre, avec ses survivants rapportés et deux avis possibles : « renvoyer » ou « relever le délai ». Sur « renvoyer », il renvoie au codeur les survivants déjà rapportés, avec la raison de l'agent arbitre. Sur « relever le délai », c'est un problème majeur : seul un recadrage relève le délai des campagnes (UC-11), ce qui doit une nouvelle campagne dès que le délai dépasse celui où elle s'est arrêtée (BR-180). L'arbitre humain peut aussi renvoyer, avec sa raison, ou recadrer. Une campagne arrêtée à une limite de la mission est incomplète aussi (BR-99). Elle n'est soumise à l'agent arbitre qu'après la reprise. Son délai n'est pas en cause : le second avis est alors « mesurer de nouveau », qui doit une nouvelle campagne, sans problème majeur. Si elle n'a rapporté aucun survivant, nunki ne la soumet pas : une nouvelle campagne est due. Le renvoi ouvre un volet du lot, comme une porte de mutation rouge, avec la raison dans le fichier de suivi (BR-109). Ce n'est pas une relecture : le niveau d'exigence ne le borne pas, et un forçage y est refusé, faute de rien à forcer. Le même renvoi vaut à la contre-épreuve ; en haut de la stack, il ouvre un lot de correction (BR-332).
- **Exemples** :
  - BR-148.E1 (nominal) — Étant donné la campagne du lot « L1 » arrêtée à son délai, avec des survivants rapportés, quand l'agent arbitre dit de les renvoyer avec la raison « tuer d'abord ceux du lecteur », alors un volet s'ouvre, et le codeur lit cette raison.
  - BR-148.E2 (échec) — Étant donné la campagne de « L1 » arrêtée à son délai, quand l'arbitre humain renvoie au codeur sans raison, alors le renvoi est refusé, et la porte n'est toujours pas verte.
  - BR-148.E3 (limite) — Étant donné la campagne de « L1 » annulée, quand l'arbitre humain force le renvoi au-delà du niveau d'exigence, alors le forçage est refusé, faute de rien à forcer.
  - BR-148.E4 (limite) — Étant donné la campagne de « L1 » arrêtée à son délai, quand l'agent arbitre dit de relever le délai, alors aucune campagne n'est lancée, et « m1 » est rendue à l'arbitre humain sur un problème majeur qui nomme le délai.
  - BR-148.E5 (limite) — Étant donné la campagne de « L1 » arrêtée au temps de travail, avec des survivants rapportés, puis « m1 » reprise avec plus d'heures, quand la vérification continue, alors ces survivants vont à l'agent arbitre, qui peut dire « renvoyer » ou « mesurer de nouveau ».
- **Source** : SRC-1 § 4.4, porte 7 (une campagne incomplète « ne rend jamais la porte 7 verte » ; « La porte 7 sur elle attend le HQ […] et le moniteur s'y arrête en nommant les deux voies »), § 4.5 (« Aux portes, sur une campagne incomplète […] `iterate --because` est accepté aussi, et à la contre-épreuve : il ouvre un volet comme une porte 7 rouge, avec la raison dans `FOLLOWUP_HQ.md`. Ce n'est pas une revue : le niveau d'exigence ne le borne pas, et `--override` y est refusé »). *Révisée le 2026-12-22* (décideur, Q2.34, Q2.37 a) : SRC-1 § 4.4 disait que la porte attend le HQ ; l'agent arbitre choisit la voie, et relever le délai est un problème majeur (*proposition IA*). *Révisée aussi* : décideur, Q2.63 a ; *Proposition IA* de l'analyste métier, lots L (qui relève le délai) et P (la campagne arrêtée à une limite, et « mesurer de nouveau »). *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.93 b) : une campagne par lot.
- **Justification** : le codeur doit savoir pourquoi il reprend des survivants qu'aucune mesure complète n'a comptés. Le délai des campagnes est dans le cadre : seul un recadrage le change, par le décideur, ou par l'arbitre humain pour lever ce problème majeur (BR-286).
- **Priorité** : Should — relâchée, le codeur repartirait sans savoir pourquoi, et le volet serait mal dépensé : coûteux, mais visible.
- **Cas d'utilisation** : UC-18

### BR-149 — Une proposition d'équivalence bloque le push, jamais la mission

- **Statut** : Validé
- **Règle** : Tant qu'une proposition d'équivalence n'est ni ratifiée ni refusée, le système doit refuser de pousser le lot qui la porte.
- **Critère de conformité** : la proposition compte comme une issue à la porte de mutation, et les contrôles suivants du lot se jouent. Elle n'arrête la mission pour aucun humain : l'agent arbitre la juge avant que le lot soit terminé (BR-185). La règle vaut pour un push que le décideur ordonne et pour celui que nunki fait seul (UC-22, UC-23). Le refus du push nomme chaque proposition, sa source (le codeur, le registre ou le report) et les deux réponses d'un humain : ratifier ou refuser. Une issue refusée dans ce que le codeur écrit refuse le push aussi.
- **Exemples** :
  - BR-149.E1 (nominal) — Étant donné le lot « L1 » de « m1 », au niveau critique, dont le codeur propose « m-7 » équivalent, quand la porte de mutation se joue, alors elle compte la proposition comme une issue, et la code review est lancée.
  - BR-149.E2 (échec) — Étant donné la proposition sur « m-7 », de « L1 », qui attend, quand le décideur ordonne de pousser « m1 », alors le push est refusé, et il nomme « m-7 », sa source et les deux réponses.
  - BR-149.E3 (limite) — Étant donné « L1 » terminé, dont nunki a ratifié la dernière proposition sur l'avis de l'agent arbitre, quand nunki le pousse, alors aucune proposition ne refuse le push.
- **Source** : SRC-1 § 4.4 (la porte 7 compte la proposition « comme une issue au niveau `critical`, et dans la part de mutants tués au niveau `standard`, pour que la mission continue »), § 4.5 (« `nunki push` rejoue la porte 7 sur ce qu'il pousse » : il refuse « tant qu'un survivant de la campagne porte une proposition ni ratifiée ni refusée […] en nommant chacune et les deux commandes, et quand une issue lue dans le fichier du codeur est refusée » ; « Une proposition ne bloque donc jamais la mission, elle bloque le push : c'est là que le HQ répond »). *Révisée le 2026-12-22* (décideur, Q2.36 a : nunki pousse et fusionne seul ; Q2.34) : SRC-1 § 4.5 disait que le HQ répond au push ; l'agent arbitre juge la proposition avant (BR-185). *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.93 c : la règle porte sur le lot, qui part dès qu'il est terminé.
- **Justification** : la mission n'attend personne pour avancer. Mais rien ne part sur une équivalence que ni un humain, ni nunki sur l'avis de l'agent arbitre, n'a tranchée.
- **Priorité** : Must — relâchée, un lot partirait sur un survivant qu'on a seulement proposé équivalent.
- **Cas d'utilisation** : UC-18, UC-22, UC-23

### BR-150 — Un constat ne se lève que par un humain ou par une règle déclarée d'avance

- **Statut** : Validé
- **Règle** : Le système ne doit lever un constat que sur la décision d'un humain, ou par une règle déclarée d'avance.
- **Critère de conformité** : les règles déclarées d'avance sont deux : la levée de nunki sur les seuls `LOW` et `INFO` (BR-151), et la levée de nunki sur l'avis de l'agent arbitre, jusqu'au niveau de gravité que le décideur a déclaré (BR-187). Sans niveau déclaré, ce niveau est `LOW` (C-10). Aucun agent ne lève un constat : l'agent arbitre donne un avis, et c'est nunki qui lève (BR-174). Le verdict de l'agent security reste tel qu'il l'a rendu : c'est l'état de la mission qui garde la levée, et le push la lit là. La session HQ lève sur l'ordre d'un humain ; sur l'ordre du décideur, ce geste compte comme une intervention (Q2.5 a). Un constat se ferme de trois façons. Corrigé : l'agent security a contrôlé la correction (BR-204), ou, quand des tests seuls la portent, un humain nommé ou l'agent arbitre l'a vérifiée (BR-155). Faux positif, démontré en une phrase. Levé comme risque. L'agent arbitre ne vaut que jusqu'au niveau déclaré (BR-189). Un rapport que le niveau d'exigence dit bloquant repart seul au codeur (BR-188).
- **Exemples** :
  - BR-150.E1 (nominal) — Étant donné « m1 » arrêtée sur un constat `MEDIUM`, quand l'arbitre humain le lève avec sa raison, alors l'état de « m1 » garde la levée, et le verdict de l'agent reste tel qu'il l'a rendu.
  - BR-150.E2 (échec) — Étant donné « m1 » au niveau standard, arrêtée sur un constat `MEDIUM`, sans niveau de gravité déclaré, quand l'agent arbitre le juge acceptable, alors rien n'est levé, et « m1 » est rendue à l'arbitre humain sur un problème majeur.
  - BR-150.E3 (nominal) — Étant donné le niveau `MEDIUM` déclaré, et « m1 » arrêtée sur un constat `MEDIUM`, quand l'agent arbitre le juge acceptable avec sa raison, alors nunki lève le constat, et l'état de « m1 » garde la levée.
- **Source** : SRC-1 § 4.5 (« Rien ne se pousse en rouge » : « Un constat de sécurité ne se ferme que corrigé, ou démontré faux positif en une phrase que le HQ contre-vérifie, ou accepté comme risque par l'humain » ; « `VERDICT.json` reste `FINDINGS` — c'est l'état qui sait que l'humain a levé le constat, et `nunki push` le lit là. Aucun agent n'accepte un risque »). C-10 ; BO-4. Décideur, 2026-12-15, Q2.5 a. *Révisée le 2026-12-22* (décideur, Q2.35 a) : SRC-1 § 4.5 disait qu'un risque n'est accepté que par l'humain ; nunki l'accepte sur l'avis de l'agent arbitre, jusqu'au niveau déclaré. OD-3 (le renvoi en mode autonome) trouve ici sa réponse : BR-188 et BR-189. *Révisée aussi* par Q2.49 b, Q2.65 a, Q2.69 a (décideur, 2026-12-22). *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après BR-334 : plus de tours.
- **Justification** : un agent noté qui lèverait ses propres constats viderait la porte. BO-4 compte les levées qui ne viennent ni d'un humain ni d'une règle déclarée d'avance.
- **Priorité** : Must — relâchée, un risque serait accepté sans que personne l'ait décidé.
- **Cas d'utilisation** : UC-19

### BR-151 — La levée par nunki ne vaut que pour des constats tous `LOW` ou `INFO`

- **Statut** : Validé
- **Règle** : Si tous les constats d'un rapport de sécurité sont `LOW` ou `INFO`, chacun avec sa raison, alors le système doit lever lui-même le rapport entier.
- **Critère de conformité** : la liste des constats n'est pas vide, et chaque constat a un titre visible. Fermé par défaut : sans liste, une liste vide ou illisible, une sévérité inconnue, un constat sans titre visible, un `LOW` ou un `INFO` sans raison visible, un seul `MEDIUM` ou `HIGH`, ou un rapport « rien à signaler » qui porte des constats, et la mission s'arrête sur le rapport, ou le verdict est refusé. La levée est marquée comme celle de nunki, jamais d'une personne. Sa raison est la liste des constats et de leurs raisons. nunki ne lève pas de nouveau un constat qu'un humain a refusé, en retirant sa levée ou par un renvoi forcé : ce constat suit alors BR-304. Elle vaut à tout niveau d'exigence et à tout contrôle, avant BR-188. Elle est décidée sur le verdict lu une seule fois ; que ce verdict soit celui que l'agent a rendu relève de BR-106. Elle suit toutes les règles de la levée par un humain : elle tient comme elle (BR-347). Le fichier de suivi la consigne avec les constats, le suivi la liste, et la pull request la dit acceptée par nunki.
- **Exemples** :
  - BR-151.E1 (nominal) — Étant donné le rapport de « m1 » qui porte un `LOW` et un `INFO`, chacun avec sa raison, quand la vérification le lit, alors nunki lève le rapport, marqué comme sa levée, et la mission continue.
  - BR-151.E2 (échec) — Étant donné un rapport qui porte deux `LOW` et un `MEDIUM`, quand la vérification le lit, alors rien n'est levé, et « m1 » s'arrête sur le rapport.
  - BR-151.E3 (limite) — Étant donné un rapport dont un `LOW` n'a pas de raison, quand la vérification le lit, alors rien n'est levé, et « m1 » s'arrête sur le rapport.
  - BR-151.E4 (limite) — Étant donné un rapport de constats dont la liste est vide, quand la vérification le lit, alors rien n'est levé.
- **Source** : SRC-1 § 4.5 (« La levée par `nunki` des seuls `LOW` et `INFO` » : « Ce n'est pas un agent qui accepte : c'est une règle de `nunki`, sur le classement de l'agent, et elle est décidée sur le verdict lu une seule fois. Fermé par défaut […] » ; `push` l'affiche « sous « accepted by nunki (LOW/INFO) » »). BO-4 (la seule règle déclarée d'avance aujourd'hui). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-20 : la levée retirée. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la relecture critique (point 5) : le renvoi forcé.
- **Justification** : un constat sans gravité n'a pas à arrêter la mission. Mais nunki ne lève que ce qu'il lit en entier, sur le classement de l'agent.
- **Priorité** : Must — relâchée, nunki lèverait un rapport qui porte un constat grave, ou dont il ne lit pas tout.
- **Cas d'utilisation** : UC-19

### BR-152 — Lever un seul constat n'en conclut rien

- **Statut** : Validé
- **Règle** : Quand l'arbitre humain lève un seul constat d'un rapport, le système doit inventorier cette levée sans conclure le rapport.
- **Critère de conformité** : la mission reste arrêtée sur le rapport. Elle ne conclut que quand l'arbitre humain lève ce que le rapport porte encore, ou le renvoie au codeur. Chaque levée inventoriée garde sa raison et son auteur. nunki, lui, applique l'avis de l'agent arbitre au rapport entier (BR-189).
- **Exemples** :
  - BR-152.E1 (nominal) — Étant donné le rapport de « m1 » qui porte deux constats, quand l'arbitre humain lève le premier avec sa raison, alors la levée est inventoriée, et « m1 » reste arrêtée sur le rapport.
  - BR-152.E2 (limite) — Étant donné le premier constat levé, quand l'arbitre humain lève ce que le rapport porte encore, avec sa raison, alors le rapport est levé, et la vérification reprend.
- **Source** : SRC-1 § 4.5 (« Deux formes, et deux verbes » : `--finding` « inventorie un constat levé et ne conclut rien : itérer sur la liste n'est pas la clore » ; « Sans `--finding`, c'est ce que le rapport porte encore qui est levé, et la mission conclut »). *Révisée le 2026-12-22* (décideur, Q2.35 a) : nunki applique l'avis au rapport entier.
- **Justification** : une session qui prendrait la première levée pour la dernière pousserait sur un rapport que personne n'a fini de lire (SRC-1 § 4.5).
- **Priorité** : Must — relâchée, la mission partirait sur un rapport à moitié lu.
- **Cas d'utilisation** : UC-19

### BR-153 — Le niveau d'exigence borne aussi les renvois de l'arbitre humain

- **Statut** : Validé
- **Règle** : Si le niveau d'exigence dit qu'un rapport de sécurité ne bloque pas, alors le système doit refuser de le renvoyer au codeur sans forçage.
- **Critère de conformité** : la règle vaut pour le contrôle d'un lot et pour le contrôle complet de la fonctionnalité. Au niveau standard, un rapport bloque s'il porte un `HIGH`. Au niveau critique, au premier contrôle d'un lot ou de la fonctionnalité, tout rapport que nunki ne lève pas seul bloque (BR-151) ; aux contrôles suivants, seulement s'il porte un `HIGH`. À tout niveau, un rapport dont un constat n'a pas de sévérité lisible bloque. Un constat dont la levée tient n'y compte pas (BR-347). Le refus nomme les deux voies : lever avec sa raison, ou forcer le renvoi avec sa raison (BR-154). Le suivi nomme la levée en premier. Le même niveau dit quand nunki renvoie seul (BR-188), et quand un renvoi sur l'avis de l'agent arbitre est forcé (BR-189).
- **Exemples** :
  - BR-153.E1 (nominal) — Étant donné le lot « L1 » de « m1 », au niveau standard, arrêté sur un rapport qui porte un `HIGH`, quand l'arbitre humain le renvoie au codeur, alors un volet s'ouvre.
  - BR-153.E2 (échec) — Étant donné « L1 » au niveau standard, arrêté sur un rapport de deux `MEDIUM`, quand l'arbitre humain le renvoie au codeur sans forcer, alors le renvoi est refusé, et le système nomme la levée et le renvoi forcé.
  - BR-153.E3 (limite) — Étant donné « L1 » au niveau critique, à son premier contrôle de sécurité, arrêté sur un rapport d'un `MEDIUM`, quand l'arbitre humain le renvoie au codeur, alors un volet s'ouvre ; au contrôle suivant, le même renvoi serait refusé.
  - BR-153.E4 (limite) — Étant donné « L1 » au niveau standard, arrêté sur un rapport dont un constat n'a pas de sévérité lisible, quand l'arbitre humain le renvoie au codeur, alors un volet s'ouvre.
- **Source** : SRC-1 § 4.5 (« Le niveau d'exigence lie aussi le HQ » : `iterate` sur un `FINDINGS` « est refusé quand le niveau dit que le rapport ne bloque pas : à `standard`, un rapport sans `HIGH` ; à `critical`, à partir du deuxième tour, un rapport sans `HIGH`. Un rapport dont les constats ne portent pas de sévérité lisible bloque »). *Révisée le 2026-12-22* (décideur, Q2.35 a) : le niveau d'exigence règle aussi les renvois de nunki. *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après BR-334 : le premier contrôle remplace le premier tour. *Révisée le 2026-12-27* (décideur, Q2.97 a) : le constat déjà levé.
- **Justification** : la règle d'arrêt ne tient plus à la discipline de l'arbitre humain : l'outil la tient (SRC-1 § 4.5). Un volet ou un lot de correction coûte cher.
- **Priorité** : Should — relâchée, des volets et des lots de correction seraient dépensés sur des rapports qui ne bloquent pas : coûteux, mais visible.
- **Cas d'utilisation** : UC-19

### BR-154 — Un renvoi forcé est un écart au niveau d'exigence

- **Statut** : Validé
- **Règle** : Quand un renvoi que le niveau d'exigence refuse est forcé, le système doit l'enregistrer comme un écart au niveau d'exigence, avec sa raison.
- **Critère de conformité** : un renvoi est forcé par l'arbitre humain, ou par nunki sur l'avis « à corriger » de l'agent arbitre (BR-189). L'écart porte alors la raison de l'agent arbitre, et son auteur, « nunki, sur l'avis de l'agent arbitre ». Un forçage sans raison est refusé. Un forçage là où rien n'est refusé est refusé. L'écart est écrit, daté, dans le fichier de suivi. Le suivi liste chaque écart avec sa raison. La pull request les liste dans la note des écarts, sans toucher au texte de la mission (UC-22). Dès qu'un constat de la mission est tu, la note des écarts dit de chaque écart son genre, son auteur et sa date, et que sa raison est au fichier de suivi (BR-168).
- **Exemples** :
  - BR-154.E1 (nominal) — Étant donné « L1 » au niveau standard, arrêté sur deux `MEDIUM`, quand l'arbitre humain force le renvoi avec la raison « ces deux constats touchent l'authentification », alors un volet s'ouvre, et l'écart est enregistré avec cette raison.
  - BR-154.E2 (échec) — Étant donné « L1 » au niveau standard, arrêté sur un `HIGH`, quand l'arbitre humain force le renvoi, alors le forçage est refusé, faute de rien à forcer.
  - BR-154.E3 (échec) — Étant donné « L1 » au niveau standard, arrêté sur deux `MEDIUM`, quand l'arbitre humain force le renvoi sans raison, alors le forçage est refusé, et aucun volet ne s'ouvre.
  - BR-154.E4 (nominal) — Étant donné « L1 » au niveau standard, arrêté sur deux `MEDIUM`, quand l'agent arbitre juge l'un d'eux à corriger, avec la raison « il touche l'authentification », alors un volet s'ouvre, et l'écart est enregistré avec cette raison, signé « nunki, sur l'avis de l'agent arbitre ».
  - BR-154.E5 (limite) — Étant donné un constat de « m1 » tu, et l'écart de E4, quand la pull request s'ouvre, alors la note des écarts dit son auteur, sa date et son genre, et que sa raison est au fichier de suivi.
- **Source** : SRC-1 § 4.5 (« Le niveau d'exigence lie aussi le HQ » : « `mission iterate --override --because <pourquoi>`, écrit daté dans `FOLLOWUP_HQ.md` comme un écart au niveau d'exigence ; `--override` là où rien n'est refusé est refusé. `mission status` liste chaque écart avec sa raison, `nunki push` les ajoute au corps de la pull request (« Departures from the rigor ») sans toucher `PR.md` »). *Révisée le 2026-12-22* (décideur, Q2.35 a) : SRC-1 § 4.5 disait que seul le HQ force ; nunki force aussi sur l'avis de l'agent arbitre (*proposition IA*). SRC-1 § 4.5 ajoutait chaque écart avec sa raison ; Q2.34 précisée et BR-168 taisent celle d'un renvoi causé par un rapport de sécurité. *Révisée le 2026-12-22* (décideur, Q2.66 a) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : dès qu'un constat est tu, aucune raison n'est citée, quelle que soit la cause de l'écart.
- **Justification** : un écart au niveau d'exigence est une décision sur le coût de la mission. Qui relit la mission doit le voir.
- **Priorité** : Must — relâchée, un renvoi hors du niveau d'exigence partirait sans trace, et la pull request tairait que le niveau a été outrepassé.
- **Cas d'utilisation** : UC-19

### BR-155 — Un rapport ne se lève comme corrigé que si des tests seuls portent la correction

- **Statut** : Validé
- **Règle** : Si la correction d'un constat touche autre chose que des tests, alors le système doit refuser de lever le rapport comme corrigé.
- **Critère de conformité** : l'agent security contrôle de nouveau une correction qui touche du code à attaquer (BR-204) : il n'y a alors rien à lever. La levée comme corrigé ne sert que dans un lot, quand des tests seuls portent la correction (BR-107). Elle n'est jamais possible sur le contrôle complet de la fonctionnalité, qui se rejoue en entier après une correction (BR-332). Elle dit que l'agent security n'a pas attaqué cette correction, qui l'a vérifiée et comment, et nomme le commit qui corrige, par son identifiant complet. Ce commit vient après le dernier commit contrôlé, et il est sur la branche du lot. Un humain nommé lève ainsi quelle que soit la sévérité. nunki ne le fait que sur l'avis « corrigé » de l'agent arbitre, et au plus au niveau de gravité déclaré (BR-187, BR-189). Un rapport peut porter des constats levés comme corrigés et d'autres levés comme risque : chacun garde sa forme. Quand plusieurs levées suivent le dernier rapport, la plus récente décide entre corrigé et accepté.
- **Exemples** :
  - BR-155.E1 (nominal) — Étant donné le contrôle de sécurité de « L1 » joué sur « c5 », et son `MEDIUM` corrigé au commit « c6 », qui ne touche que des tests, quand l'arbitre humain lève le rapport comme corrigé par « c6 », en disant comment il l'a vérifié, alors la levée est gardée comme corrigée, et « c6 » est nommé non attaqué.
  - BR-155.E2 (échec) — Étant donné un rapport du contrôle complet de la fonctionnalité, quand l'arbitre humain le lève comme corrigé, alors la levée est refusée, et le système nomme le renvoi.
  - BR-155.E3 (échec) — Étant donné le contrôle de « L1 » joué sur « c5 », quand l'arbitre humain lève le rapport comme corrigé par « c4 », venu avant, alors la levée est refusée.
  - BR-155.E4 (échec) — Étant donné le même contrôle, et son constat corrigé dans le code de production au commit « c6 », quand l'arbitre humain lève le rapport comme corrigé par « c6 », alors la levée est refusée : l'agent security contrôle « c6 ».
  - BR-155.E5 (nominal) — Étant donné le niveau `MEDIUM` déclaré, et le `MEDIUM` de « L1 » corrigé au commit « c6 », qui ne touche que des tests, quand l'agent arbitre le juge corrigé par « c6 », en disant comment il l'a vérifié, alors nunki lève le constat comme corrigé, et « c6 » est nommé non attaqué.
- **Source** : SRC-1 § 4.5 (« Deux formes, et deux verbes » : `accept --fixed-by` lève le rapport « comme corrigé, et non comme un risque accepté » ; « Le commit doit venir après celui que le dernier tour a attaqué et être sur la branche poussée » ; « Si plusieurs levées suivent le dernier rapport, la plus récente décide entre corrigé et accepté » ; mesuré, #162). SRC-1 ne l'ouvrait qu'une fois les tours épuisés. Décideur, 2026-12-22, Q2.49 b (nunki lève aussi comme corrigé, sur l'avis de l'agent arbitre, jusqu'au niveau déclaré), Q2.65 a (tout changement du code de production est contrôlé de nouveau). *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après BR-334 : plus de tours, et jamais « corrigé » à la fin de la fonctionnalité.
- **Justification** : un constat corrigé n'est pas un risque accepté. Sans cette levée, la pull request dirait « accepté, non corrigé » d'un constat corrigé (SRC-1 § 4.5, #162). Du code changé, c'est à l'agent security de le contrôler.
- **Priorité** : Must — relâchée, du code changé pour corriger une faille partirait sans que l'agent security l'ait contrôlé.
- **Cas d'utilisation** : UC-19

### BR-156 — La raison d'un renvoi sur des constats va au codeur

- **Statut** : Validé
- **Règle** : Quand un rapport de sécurité est renvoyé au codeur avec une raison, le système doit porter cette raison au codeur, dans le fichier de suivi.
- **Critère de conformité** : la raison est celle de l'arbitre humain, ou celle de l'agent arbitre pour un renvoi sur son avis (BR-189). Elle est datée, et jointe à la cause du renvoi. Sur un rapport de constats, la raison est facultative : sans elle, le codeur lit le rapport seul. Un renvoi que nunki fait seul a le rapport pour cause (BR-188). Le renvoi compte dans la borne des volets du lot, ou, après le dernier lot, dans celle des lots de correction (BR-109, BR-333).
- **Exemples** :
  - BR-156.E1 (nominal) — Étant donné « L1 » arrêté sur un `HIGH`, quand l'arbitre humain le renvoie avec la raison « corriger aussi la fonction voisine », alors le run suivant du codeur lit cette raison, datée, et la cause du volet la porte.
  - BR-156.E2 (limite) — Étant donné « L1 » arrêté sur un `HIGH`, quand l'arbitre humain le renvoie sans raison, alors un volet s'ouvre, avec le rapport pour cause.
- **Source** : SRC-1 § 4.5 (`iterate` : « Sur un `FINDINGS`, `--because` est facultatif : donné, il est écrit daté dans `FOLLOWUP_HQ.md` et joint à la cause du volet. Mesuré (#182) : il était accepté puis perdu »). *Révisée le 2026-12-22* (décideur, Q2.35 a) : la raison de l'agent arbitre.
- **Justification** : mesuré (#182) : une raison acceptée puis perdue faisait repartir le codeur sans la décision prise, qui étendait la correction à une fonction que le rapport ne nommait pas.
- **Priorité** : Must — relâchée, le codeur corrigerait sans la raison du renvoi, et le code livré ne serait pas celui qui a été demandé.
- **Cas d'utilisation** : UC-19

### BR-171 — Tout humain que le système sait nommer peut trancher

- **Statut** : Validé
- **Règle** : Le système doit accepter la décision de tout humain qu'il sait nommer, et garder son nom avec elle.
- **Critère de conformité** : la règle vaut pour les décisions de BR-139, dont retirer une équivalence (BR-145) et renvoyer une mission au codeur après l'avoir relue (BR-263), sauf deux : mettre de côté un état illisible revient au décideur (BR-295) ; recadrer revient au décideur, ou à l'arbitre humain de la mission pour lever un problème majeur, sans toucher ni à la politique de risque, ni à la livraison déclarée, ni au niveau d'exigence, ni laisser un critère dehors (BR-286). Sont aussi au décideur seul les gestes que réunit BR-289, qui dit comment le système le reconnaît. Celui qui tranche n'a pas à être l'arbitre humain de la mission. Il peut trancher à tout moment : sur un problème majeur, ou de lui-même, avant que nunki applique l'avis de l'agent arbitre ; sa décision tient alors (BR-178). Le système ne l'attend jamais hors d'un problème majeur (BR-179). Son nom, sa source et la date sont gardés avec la décision, et le fichier de suivi les montre. Un humain que le système ne sait pas nommer est refusé (BR-139).
- **Exemples** :
  - BR-171.E1 (nominal) — Étant donné « m1 », dont l'arbitre humain est « Arnaud », quand « Arnaud » déclare « m-7 » équivalent, avec sa raison, alors l'avis est écrit, signé « Arnaud ».
  - BR-171.E2 (limite) — Étant donné « m1 », dont l'arbitre humain est « Arnaud », quand « Lea », que le système sait nommer, lève le rapport de sécurité de « m1 », avec sa raison, alors la levée passe, signée « Lea », et le fichier de suivi le montre.
  - BR-171.E3 (échec) — Étant donné « m1 », dont l'arbitre humain est « Arnaud », quand « Lea », qui n'est ni l'arbitre humain ni le décideur, recadre « m1 », alors le recadrage est refusé, et dit à qui il revient.
- **Source** : décideur, 2026-12-21, Q2.30 a (« toute personne que nunki sait nommer, et son nom est gardé »). SRC-1 § 4.3 (« `nunki` sait à qui il rend la main » : l'arbitre humain est celui à qui le suivi s'adresse). *Révisée le 2026-12-22* : décideur, Q2.34 (un humain peut toujours trancher, mais nunki ne l'attend que sur un problème majeur), Q2.60 a, Q2.61 a, Q2.62 a ; *Proposition IA* de l'analyste métier, lots H2 (le recadrage garde son auteur), K (ce qui reste au décideur, le recadrage par l'arbitre humain) et L (les gestes ajoutés, le nom déclaré). *Révisée le 2026-12-23* (décideur, Q2.94 a) : plus de plan à valider.
- **Justification** : chacun déclare son nom lui-même. Réserver la décision à l'arbitre humain ne serait pas une garde, seulement un confort ; c'est le nom gardé qui rend la décision attribuable (BO-4 ; H-14).
- **Priorité** : Should — relâchée, une décision d'un autre que l'arbitre humain serait refusée, ou passerait sans nom : coûteux, mais visible.
- **Cas d'utilisation** : UC-11, UC-18, UC-19, UC-21

### BR-173 — Seuls un humain, ou nunki sur l'avis de l'agent arbitre, tiennent un survivant pour équivalent

- **Statut** : Validé
- **Règle** : Le système ne doit tenir un survivant pour équivalent que sur la décision d'un humain qu'il sait nommer, ou sur la sienne, prise sur l'avis de l'agent arbitre.
- **Critère de conformité** : un survivant reçoit une issue du codeur, ou une issue tranchée. Les issues du codeur sont du code : tué par un test nommé, ou reconnu comme bug et figé dans un test nommé ; le système contrôle que le test nommé existe. Les issues tranchées sont l'équivalence et l'acceptation telle quelle (BR-182). L'équivalence est un jugement qu'aucune machine ne vérifie. Seuls la donnent un humain nommé (BR-139, BR-171), ou nunki sur l'avis de l'agent arbitre (BR-174). Elle ne demande aucune politique déclarée. Une équivalence trouvée dans ce que le codeur écrit rend la porte de mutation rouge, et elle est nommée. Une proposition, du codeur ou de nunki, n'est jamais une équivalence tranchée. L'avis de l'agent arbitre n'en est pas une non plus, tant que nunki ne l'a pas appliqué.
- **Exemples** :
  - BR-173.E1 (nominal) — Étant donné un projet sans politique de risque déclarée, et le survivant « m-7 » soumis à l'agent arbitre, quand il le juge équivalent avec la raison « le tampon est réécrit avant d'être lu », alors « m-7 » a une équivalence signée « nunki, sur l'avis de l'agent arbitre », avec cette raison.
  - BR-173.E2 (échec) — Étant donné le codeur de « m1 » qui écrit lui-même « m-7 » équivalent, quand la porte de mutation se joue, alors elle est rouge, et elle nomme « m-7 ».
  - BR-173.E3 (limite) — Étant donné le codeur de « m1 » qui propose « m-7 » équivalent, avec sa phrase, quand la porte de mutation se joue, alors la proposition compte pour que la mission continue, et « m-7 » n'a aucune équivalence tranchée.
  - BR-173.E4 (nominal) — Étant donné « m-7 » sans issue, quand « Alice », que le système sait nommer, le déclare équivalent avec sa raison, alors « m-7 » a une équivalence signée « Alice ».
- **Source** : SRC-1 § 4.4, porte 7 (« Qui écrit quoi » : la troisième issue « n'est acceptée que de la main de l'humain ou du HQ » ; « Un `equivalent` venu du fichier de l'agent rend la porte rouge et est nommé » ; « Le codeur propose, le HQ tranche »). SRC-1 § 4.4 disait que seuls l'humain ou le HQ donnent cette issue ; décideur, 2026-12-21, Q2.34, précisé le 2026-12-22 (nunki applique les règles du décideur sur l'avis de l'agent arbitre). *Proposition de SRC-2*, reprise : « ratifié par nunki sur l'accord du relecteur » (SRC-2 § 4.6). C-10. Décideur, 2026-12-15, Q2.5 a. Remplace BR-137. *Révisée le 2026-12-22* (décideur, Q2.40 a) : une équivalence ne demande pas de politique déclarée ; C-10 le dit aussi. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : UC-27, qui s'y appuie.
- **Justification** : laisser le noté remplir la seule case que personne ne peut contrôler, c'est une porte qui se vide toute seule (SRC-1 § 4.4). L'agent arbitre n'est pas le noté, et nunki n'écrit l'équivalence qu'avec sa raison.
- **Priorité** : Must — relâchée, un codeur déclarerait équivalent ce qu'il ne sait pas tuer, et la porte de mutation se viderait sans que personne le voie.
- **Cas d'utilisation** : UC-18, UC-27

### BR-174 — nunki décide sur l'avis de l'agent arbitre, par les règles du décideur

- **Statut** : Validé
- **Règle** : Quand l'agent arbitre a rendu son avis, le système doit décider lui-même, en appliquant à cet avis les règles que le décideur a posées.
- **Critère de conformité** : l'avis de l'agent arbitre n'est pas une décision : c'est nunki, qui n'est pas un agent, qui décide (C-10). S'appliquent sans règle déclarée au cadrage : une équivalence (BR-173), un refus de survivant (« à traiter »), un renvoi de constat (« à corriger »), une campagne incomplète à renvoyer, ou à mesurer de nouveau (BR-148), un écart de la code review jugé acceptable sous `HIGH`, ou à corriger (BR-314), un jugement, un écart ou un check rouge que le codeur conteste, dit fondé ou écarté (BR-321), un jugement « impossible » dit confirmé ou écarté (BR-319). Demandent une règle déclarée : un survivant accepté tel quel (BR-182), un constat au-dessus de `LOW`, accepté, dit faux positif ou dit corrigé (BR-187), un délai de campagne à relever (BR-148), des services dont le rendu n'est pas celui approuvé (BR-75). Un avis qui accepterait ce qu'aucune règle déclarée ne couvre n'est pas appliqué : c'est un problème majeur (BR-180). Le système soumet chaque point avec les avis possibles sur lui ; un avis hors de cette liste n'applique rien (BR-176). Aucun humain n'est attendu pour appliquer un avis (BR-179).
- **Exemples** :
  - BR-174.E1 (nominal) — Étant donné aucune politique déclarée pour « m1 », quand l'agent arbitre juge « m-7 » équivalent avec sa raison, alors nunki écrit l'équivalence, signée « nunki, sur l'avis de l'agent arbitre ».
  - BR-174.E2 (échec) — Étant donné aucune limite déclarée pour « m1 », quand l'agent arbitre juge « m-7 » accepté tel quel, alors rien n'est écrit sur « m-7 », et « m1 » est rendue à l'arbitre humain sur un problème majeur.
  - BR-174.E3 (limite) — Étant donné aucune politique déclarée pour « m1 », quand l'agent arbitre juge « m-7 » à traiter avec sa raison, alors « m-7 » est rouvert, et le codeur lit cette raison.
- **Source** : décideur, 2026-12-21, Q2.34 (« un agent décisionnaire précisément pour cela »), précisé le 2026-12-22 (« nunki applique les règles du décideur sur son avis ») ; décideur, 2026-12-22, Q2.35 a. C-10, *précisée le 2026-12-22* (« L'avis d'un agent arbitre n'est pas une décision : nunki décide d'après lui, dans cette politique ») ; OD-27, tranchée (Q2.72 a). *Proposition de SRC-2*, reprise (SRC-2 § 4.6). *Révisée le 2026-12-22* : décideur, Q2.40 a (une équivalence s'applique sans règle déclarée), Q2.69 a, Q2.73 a, Q2.75 ; *Proposition IA* de l'analyste métier, lots O (le jugement contesté) et P (la campagne incomplète). *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.80, Q2.89) : le jugement « impossible », et l'agent code reviewer. *Révisée le 2026-12-27* (décideur, Q2.103 b) : le check rouge contesté.
- **Justification** : le décideur ne peut pas attendre devant son écran (Q2.34). Mais aucun agent n'accepte un risque : nunki applique une règle que le décideur a posée, et l'avis n'en est que l'entrée.
- **Priorité** : Must — relâchée, l'avis d'un agent vaudrait décision, et un risque serait accepté sans règle du décideur.
- **Cas d'utilisation** : UC-18, UC-19

### BR-175 — L'avis que nunki applique est celui que l'agent arbitre a rendu

- **Statut** : Validé
- **Règle** : Le système doit garantir que l'avis qu'il applique est celui que l'agent arbitre a rendu, dans son run.
- **Critère de conformité** : l'agent arbitre n'est jamais le codeur de la mission : c'est un autre rôle, dans un autre run. Rien de ce que le codeur écrit n'est un avis de l'agent arbitre. Un avis dont le système ne peut pas garantir qu'il vient de l'agent arbitre ne compte pas : rien n'en est appliqué. La garantie est la même que pour un verdict (BR-106). Elle est prouvée par exécution avant toute fusion par nunki, et comment la tenir reste ouvert (OD-17).
- **Exemples** :
  - BR-175.E1 (nominal) — Étant donné l'agent arbitre de « m1 » qui juge « m-7 » à traiter, quand la vérification lit son avis, alors elle lit « à traiter », de cet agent et de ce run.
  - BR-175.E2 (échec) — Étant donné un avis « équivalent » sur « m-7 » que le codeur de « m1 » a écrit, quand la vérification lit les avis sur « m-7 », alors cet avis ne compte pas, et rien n'en est appliqué.
- **Source** : décideur, 2026-12-22, Q2.36 a (rien ne fusionne seul avant qu'OD-17 soit tranchée et prouvée, et cela vaut aussi pour l'agent arbitre) ; périmètre 20 ; OD-17 ; R-4 ; décideur, 2026-11-29, Q1.29 a (`design/` nomme l'exigence, jamais le chemin d'attaque). Décideur, 2026-12-22, Q2.34 précisé (l'agent arbitre est distinct du codeur).
- **Justification** : l'avis est ce sur quoi nunki décide. Un avis qui ne vient pas de l'agent arbitre ne prouve rien, et un codeur qui écrirait l'avis se jugerait lui-même.
- **Priorité** : Must — relâchée, un survivant ou un risque serait tranché sur un avis que l'agent arbitre n'a pas rendu.
- **Cas d'utilisation** : UC-18, UC-19

### BR-176 — Un avis absent ou illisible n'applique rien

- **Statut** : Validé
- **Règle** : Si l'agent arbitre ne rend pas d'avis lisible sur un point qui lui est soumis, alors le système ne doit rien appliquer à ce point.
- **Critère de conformité** : un point est un survivant, une campagne incomplète, un rapport de sécurité entier, un écart de la code review (BR-314), un jugement, un écart ou un check rouge que le codeur conteste (BR-321), ou un jugement « impossible » (BR-319). L'avis manque quand le run de l'agent arbitre ne rend rien, rend un avis qui ne se lit pas, laisse le point sans avis, ou lui donne un avis sans raison ou hors de la liste soumise. Pour un rapport, un avis qui manque sur l'un de ses constats fait manquer l'avis sur le rapport. Fermé par défaut. C'est une tentative échouée de l'agent arbitre, dont la raison va au fichier de suivi ; les tentatives du codeur ne sont pas touchées. Le point reste à trancher, et le système relance l'agent arbitre. Les points que l'avis tranche lisiblement s'appliquent. Un run tombé pour une cause du harnais est rejoué sans consommer de tentative (BR-96). Les tentatives de l'agent arbitre sont bornées comme celles d'un lot (BR-95) ; épuisées, c'est un problème majeur (BR-180).
- **Exemples** :
  - BR-176.E1 (nominal) — Étant donné « m-7 » et « m-8 » soumis à l'agent arbitre, quand il les juge à traiter, chacun avec sa raison, alors le système applique les deux avis.
  - BR-176.E2 (échec) — Étant donné « m-7 » soumis à l'agent arbitre, quand son run finit sans avis, alors rien n'est appliqué à « m-7 », c'est une tentative échouée de l'agent arbitre, et aucune tentative du codeur n'est consommée.
  - BR-176.E3 (limite) — Étant donné « m-7 » et « m-8 » soumis, quand l'agent arbitre juge « m-7 » sans raison et « m-8 » avec sa raison, alors seul l'avis sur « m-8 » s'applique.
  - BR-176.E4 (limite) — Étant donné l'agent arbitre de « m1 », trois tentatives, deux déjà échouées, quand son troisième run rend un avis illisible, alors rien n'est appliqué, et « m1 » est rendue à l'arbitre humain sur un problème majeur.
- **Source** : *Proposition IA*, par analogie avec BR-94 (un run qui sort sans son contrat), BR-96, BR-151 (« Fermé par défaut ») et l'existant (`src/mission/flow.rs`, `retry_role` : les tentatives d'un rôle suivent la borne des tentatives d'un lot). Décideur, 2026-12-22, Q2.37 a (une borne d'essais atteinte est un problème majeur). *Révisée le 2026-12-22* (décideur, Q2.75) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : le jugement contesté. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.80, Q2.85 a) : « impossible » est un point ; le texte des pull requests n'en est plus un. *Révisée le 2026-12-27* (décideur, Q2.103 b) : le check rouge contesté.
- **Justification** : un avis qu'on devine n'est pas un avis. Une panne de l'agent arbitre n'est pas une faute du codeur.
- **Priorité** : Must — relâchée, nunki trancherait sur un avis qu'il n'a pas lu en entier, ou le codeur paierait la panne d'un autre agent.
- **Cas d'utilisation** : UC-18, UC-19, UC-20

### BR-177 — Une décision de nunki porte son auteur, sa raison et la règle qui l'a permise

- **Statut** : Validé
- **Règle** : Quand le système applique un avis de l'agent arbitre, il doit écrire la décision avec son auteur, « nunki, sur l'avis de l'agent arbitre », la raison de l'agent arbitre, et la valeur de la règle déclarée en vigueur à ce moment.
- **Critère de conformité** : la décision est gardée dans l'état de la mission, et écrite, datée, dans le fichier de suivi. Elle n'est jamais signée d'un humain, ni « l'humain » (BR-139). Elle se distingue de la levée de nunki sur les seuls `LOW` et `INFO` (BR-151), et de la décision d'un humain. Pour un constat, la valeur gardée est le niveau de gravité déclaré ; pour un survivant accepté tel quel, la limite, et ce qui en était déjà pris. Sans niveau déclaré, la décision dit que rien n'était déclaré, et que `LOW` valait par défaut (C-10). Une équivalence, un refus ou un renvoi dit qu'il ne demandait aucune règle (BR-174). Changer la règle ensuite ne change rien à ce qui est gardé. Une ratification garde la phrase de la proposition, et porte la raison de l'agent arbitre. Ce que la pull request publie de ces décisions relève de la livraison (BR-167, BR-168, BR-202).
- **Exemples** :
  - BR-177.E1 (nominal) — Étant donné la proposition du codeur sur « m-7 », quand nunki la ratifie sur l'avis de l'agent arbitre, alors l'avis d'équivalence est signé « nunki, sur l'avis de l'agent arbitre », porte la phrase de la proposition et la raison de l'agent arbitre, et le fichier de suivi l'écrit, daté.
  - BR-177.E2 (limite) — Étant donné un rapport de « m1 » levé par nunki sur l'avis de l'agent arbitre, quand le suivi de « m1 » liste les levées, alors cette levée est marquée comme celle de nunki sur l'avis de l'agent arbitre, distincte d'une levée de `LOW` et `INFO`.
  - BR-177.E3 (limite) — Étant donné un constat `MEDIUM` levé par nunki sous le niveau `MEDIUM`, puis le niveau déclaré ramené à `LOW`, quand le décideur relit cette levée, alors elle dit toujours que le niveau en vigueur était `MEDIUM`.
- **Source** : *Proposition de SRC-2*, reprise : « ratifié par nunki sur l'accord du relecteur » (SRC-2 § 4.6). Décideur, 2026-12-21, Q2.34, précisé le 2026-12-22 (« chaque décision est écrite » ; ce que la pull request en publie relève de BR-167 et BR-168). SRC-1 § 4.5 (la levée de nunki est « marquée comme celle de `nunki` et non d'une personne »). BO-4. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-16 : le niveau ou la limite en vigueur au moment de la décision.
- **Justification** : BO-4 compte les décisions qui ne viennent ni d'un humain ni d'une règle déclarée d'avance. Une décision de nunki qui ne dit pas sur quel avis elle repose ne se relit pas. Une décision qui ne dit pas la règle du jour se relit contre celle d'aujourd'hui, et paraît fausse, ou permise à tort.
- **Priorité** : Must — relâchée, une équivalence ou un risque accepté n'aurait ni auteur ni raison, et BO-4 ne se mesurerait pas.
- **Cas d'utilisation** : UC-18, UC-19

### BR-178 — Un avis s'applique sur l'état présent, aux seuls points restés tels qu'ils ont été soumis

- **Statut** : Validé
- **Règle** : Le système doit appliquer un avis de l'agent arbitre sur l'état présent de la mission, et seulement aux points restés tels qu'il les a soumis.
- **Critère de conformité** : le système garde l'avis dans l'état de la mission avant d'en rien appliquer. Il l'applique pendant la vérification ou la livraison, qui tient le slot (BR-17) : aucune autre décision ne s'écrit en même temps. Un point qu'un humain a tranché depuis qu'il a été soumis garde la décision de l'humain : l'avis ne s'y applique pas, et le fichier de suivi le dit. Un point qui a changé depuis (une proposition retirée, une autre phrase, un nouveau rapport) n'est pas tranché par cet avis : il est soumis de nouveau. Un avis gardé ne rend jamais une décision qu'un humain a retirée (BR-304). Une application interrompue reprend, à la vérification suivante, sur l'avis gardé, sans relancer l'agent arbitre ; ce qui était écrit le reste, et rien n'est écrit deux fois. Un état illisible n'applique rien (BR-123, BR-140).
- **Exemples** :
  - BR-178.E1 (nominal) — Étant donné l'avis de l'agent arbitre sur « m-7 » et « m-8 », et aucun autre geste sur « m1 », quand la vérification l'applique, alors les deux décisions s'écrivent sur l'état présent de « m1 ».
  - BR-178.E2 (limite) — Étant donné « m-7 » soumis à l'agent arbitre, puis déclaré équivalent par « Alice », quand l'agent arbitre le juge à traiter, alors « m-7 » garde l'équivalence d'« Alice », et le fichier de suivi dit que l'avis n'a pas été appliqué.
  - BR-178.E3 (limite) — Étant donné l'avis gardé sur « m-7 » et « m-8 », et une machine mise en veille après l'écriture de la décision sur « m-7 », quand la vérification suivante passe, alors elle applique l'avis sur « m-8 » sans relancer l'agent arbitre, et la décision sur « m-7 » n'est écrite qu'une fois.
- **Source** : *Proposition IA*, par analogie avec BR-140 (une décision s'applique à l'état présent), BR-146 (tout ratifier tranche exactement la liste montrée) et BR-89 (l'état est enregistré à chaque transition). Décideur, 2026-12-21, Q2.30 a, Q2.31 a. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-20 : la décision retirée.
- **Justification** : un avis rendu sur un état qui a changé tranche ce que l'agent arbitre n'a pas lu. Une décision d'un humain effacée par un avis venu après elle serait perdue sans bruit.
- **Priorité** : Must — relâchée, l'avis d'un agent effacerait la décision d'un humain, ou trancherait un point qu'il n'a pas vu.
- **Cas d'utilisation** : UC-18, UC-19

### BR-179 — Hors d'un problème majeur, aucune mission n'attend un humain

- **Statut** : Validé
- **Règle** : Tant qu'aucun problème majeur n'arrête une mission, le système ne doit pas la faire attendre la décision d'un humain.
- **Critère de conformité** : ce qu'un humain tranchait en cours de mission va à l'agent arbitre, et nunki décide (BR-174) : une demande de décision du codeur (BR-184), une proposition en attente (BR-185), une campagne incomplète (BR-148), un rapport de sécurité que nunki ne lève pas seul (BR-188, BR-189), un écart de la code review (BR-314), un jugement, un écart ou un check rouge contesté (BR-321), un jugement « impossible » (BR-319). Ce que nunki ne peut pas trancher ainsi est un problème majeur (BR-180). Un humain nommé peut toujours trancher de lui-même (BR-171) : le système ne l'attend pas. Un geste du décideur sur la mission, comme une retenue ou un frein (UC-17), ou un recadrage (UC-11), n'est pas une attente que le système impose. La fin d'une livraison que le décideur a choisi d'arrêter avant la fusion n'en est pas une non plus (BR-190) ; elle est notifiée (UC-16). Une limite de la mission atteinte est un problème majeur (BR-99). Un environnement à reconstruire n'attend personne : nunki le reconstruit (BR-223).
- **Exemples** :
  - BR-179.E1 (nominal) — Étant donné le codeur de « m1 » qui demande une décision sur « m-7 », quand la vérification relit son run, alors « m1 » n'est pas rendue, et « m-7 » est soumis à l'agent arbitre.
  - BR-179.E2 (limite) — Étant donné un constat de « m1 » au-dessus du niveau déclaré, que l'agent arbitre juge acceptable, quand le système applique l'avis, alors « m1 » attend l'arbitre humain : c'est un problème majeur.
  - BR-179.E3 (limite) — Étant donné « m1 » que le décideur a retenue, quand la vérification passe, alors elle ne lance rien, et la mission attend la reprise que le décideur a choisi de faire.
- **Source** : décideur, 2026-12-21, Q2.34 (« Je ne dois intervenir qu'au tout début et éventuellement au moment de fusionner si vraiment un problème majeur intervient ») ; C-10, *précisée le 2026-12-22* ; BO-1. SRC-1 § 4.4 et § 4.5 disaient que la porte 7, la décision attendue et un rapport de constats attendent le HQ ; décideur, 2026-12-21, Q2.34 ; 2026-12-22, Q2.35 a, Q2.37 a. *Révisée le 2026-12-22* : décideur, Q2.44 a, Q2.48 a (le plafond du cadre et l'environnement à reconstruire ne sont plus des exceptions), Q2.67 a, Q2.77 a ; *Proposition IA* de l'analyste métier, lot O : le frein que serre la session HQ n'est plus une exception, un humain le serre ou l'ordonne toujours. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.80, Q2.85 a) : ce qui va à l'agent arbitre.
- **Justification** : BO-1 vise zéro intervention par fonctionnalité. Une mission qui attend un humain pour ce qu'une règle déclarée tranche coûte une intervention de trop.
- **Priorité** : Must — relâchée, la mission attendrait le décideur à chaque survivant et à chaque constat, et BO-1 ne pourrait pas être tenu.
- **Cas d'utilisation** : UC-14, UC-18, UC-19, UC-23

### BR-180 — Un problème majeur est l'un de quatre cas

- **Statut** : Validé
- **Règle** : Le système ne doit tenir pour problème majeur que l'un de quatre cas : un cas que les règles déclarées d'avance ne couvrent pas, une borne atteinte, un désaccord qui dure entre le codeur et l'agent arbitre, ou une panne que nunki ne sait pas lever seul.
- **Critère de conformité** : la liste est fermée. Un problème majeur revient à l'arbitre humain de la mission : le décideur, sauf si le cadre nomme quelqu'un d'autre (BR-64). Quand l'état illisible cache ce cadre, il revient au décideur (BR-294). 1) Un cas que les règles déclarées d'avance ne couvrent pas : un constat de sécurité jugé acceptable, faux positif ou corrigé au-dessus du niveau déclaré (BR-187) ; un constat jugé acceptable ou faux positif, quand nunki ne sait pas dire si un humain l'a déjà refusé (BR-304) ; un survivant accepté tel quel au-delà de la limite déclarée (BR-182) ; un délai de campagne à relever, que seul un recadrage change (BR-148) ; des services dont le rendu n'est pas approuvé (BR-75), ou qui fixent le nom de leurs données sans être déclarés partagés (BR-117) ; une tête de pull request qui n'est pas le commit attendu (BR-194) ; une fusion que la forge refuse et que le codeur ne peut pas débloquer (BR-201) ; un check que la livraison attend, rouge pour le seul risque accepté (BR-311) ; un écart de la code review `HIGH` jugé acceptable (BR-314) ; une mission jugée impossible telle que cadrée, une fois ce jugement confirmé (BR-319) ; un constat nouveau de la sécurité mécanique qu'aucune action d'agent ne ferme, comme un secret (BR-280) ; un commit interdit qui a quitté le slot (BR-298). 2) Une borne atteinte, d'essais ou de dépense : les tentatives d'un lot ou d'un agent qui juge (BR-95), celles de l'agent arbitre (BR-176), les volets d'un lot (BR-109), les lots de correction d'une mission (BR-333), les mises à jour d'une branche par la forge (BR-205), le budget de tokens ou le temps de travail (BR-99), quel que soit l'avis sur le fond (BR-316). Une fenêtre de l'abonnement n'en est pas une : nunki l'attend seul (BR-98). 3) Un désaccord qui dure (BR-186). 4) Une panne que nunki ne sait pas lever seul : un check exigé rouge dont la cause n'est pas dans le code, dans une livraison qui va jusqu'à la fusion (BR-348), une porte qui n'a pas pu se jouer (BR-93), une authentification refusée (BR-96), un compte désigné qui ne peut pas servir (BR-233), ou plusieurs comptes sans règle qui en désigne un (BR-231), un harnais en panne au-delà du plafond d'attente (BR-97), une version requise sans version exacte (BR-23), un environnement que nunki ne sait pas reconstruire (BR-301), un moniteur qui disparaît à chaque relance ou qui s'arrête sur une erreur (BR-225), un état de mission qui ne se lit pas (BR-294), un moteur de conteneurs muet au-delà du plafond d'attente (BR-283), un refus de la livraison que nunki ne sait pas lever (BR-192), dont une livraison déclarée qui ne se lit pas (BR-238), une forge muette ou un check sans conclusion au-delà du plafond (BR-199). Ce qui arrête une mission pour un humain hors de cette liste ne l'arrête pas (BR-179).
- **Exemples** :
  - BR-180.E1 (nominal) — Étant donné « m1 », sans niveau de gravité déclaré, quand l'agent arbitre juge acceptable un constat `MEDIUM`, alors c'est un problème majeur, du premier cas.
  - BR-180.E2 (limite) — Étant donné le lot « L3 » de « m1 », trois tentatives au cadre, deux déjà échouées, quand la troisième échoue, alors c'est un problème majeur, du deuxième cas.
  - BR-180.E3 (échec) — Étant donné « m-7 » soumis à l'agent arbitre, quand il le juge à traiter, alors ce n'est pas un problème majeur : « m-7 » est rouvert, et le lot reprend.
  - BR-180.E4 (limite) — Étant donné « m1 » limitée à 10 heures de travail, toutes dépensées, quand le lot suivant est dû, alors c'est un problème majeur, du deuxième cas.
- **Source** : décideur, 2026-12-22, Q2.37 a (les quatre cas ; rejetée : une liste propre au décideur). C-10, *précisée le 2026-12-22* (« un cas qu'elle ne couvre pas est un problème majeur ») : Q2.37 a nommait, pour le premier cas, le seul constat au-dessus du niveau : *Proposition IA* pour la lecture qui y range, avec C-10, tout cas que les règles déclarées ne couvrent pas, et qui range avec le quatrième les pannes de l'existant qui attendent un humain. SRC-1 § 4.3 et § 4.5 (les remises à l'humain). *Révisée le 2026-12-22* : décideur, Q2.38 a, Q2.40 a, Q2.43 a, Q2.44 a (l'équivalence sort du premier cas, la livraison y entre), Q2.48 a (le plafond du cadre, la reconstruction qui échoue), Q2.60 a, Q2.63 a, Q2.64 a, Q2.69 a, Q2.70, Q2.73 a, Q2.75 ; *Proposition IA* de l'analyste métier, lots H2 (le compte, la livraison illisible, le constat qu'aucun agent ne ferme), K (le moteur muet, le moniteur en erreur, à qui revient le problème), L (l'état illisible, l'arbitre humain), M (BR-298, le compte non désigné) et O (les limites, la mission impossible). *Révisée le 2026-12-23* : décideur, 2026-12-22, Q2.80, Q2.91, Q2.92 ; 2026-12-23, Q2.94 a (les volets d'un lot, les lots de correction, « impossible » confirmé, plus de plan). *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la relecture critique (point 4) : le constat qu'un humain a peut-être refusé, et le check d'un lot. *Révisée le 2026-12-27* (décideur, Q2.103 b) : le check exigé que le code ne cause pas.
- **Justification** : une liste ouverte ferait revenir le décideur pour tout. Une liste fermée dit d'avance quand il sera appelé.
- **Priorité** : Must — relâchée, la mission appellerait le décideur pour un cas qu'une règle tranche, ou continuerait sur un cas que seul un humain peut trancher.
- **Cas d'utilisation** : UC-12, UC-14, UC-18, UC-19, UC-20, UC-23, UC-28

### BR-181 — Un problème majeur arrête la mission avant la fusion

- **Statut** : Validé
- **Règle** : Quand un problème majeur survient, le système doit arrêter la mission et la rendre à l'arbitre humain, sans rien en fusionner.
- **Critère de conformité** : l'arbitre humain est le décideur, sauf si le cadre nomme quelqu'un d'autre (BR-64). La remise nomme le cas, sa cause, ce qui a été tenté et les gestes possibles ; sur une limite atteinte, une évaluation du travail s'y ajoute (BR-322). Elle est enregistrée dans l'état de la mission, ou à part au HQ quand cet état ne se lit pas (BR-294) : une interruption ne la perd pas (BR-89). Tant qu'elle dure, rien de plus n'est poussé, et rien n'est fusionné (UC-22, UC-23) ; un push déjà fait reste fait, et les pull requests ouvertes le restent (BR-165). L'humain attendu en est prévenu, hors de son écran (UC-16, *Must* : décideur, 2026-12-22, Q2.42 a), par le canal que le projet déclare (BR-213). L'arbitre humain tranche par une décision d'humain (UC-18, UC-19), puis reprend la mission en disant ce qui a changé (UC-20). Un geste que seul le décideur peut faire reste au décideur, et la remise le dit (BR-121). L'arbitre humain peut aussi la recadrer, dans les limites de BR-286 (UC-11), ou la clore (UC-24). Son geste compte pour une intervention (BO-1), sauf quand la cause est un incident technique, comme un moteur de conteneurs arrêté ou un crédit épuisé : l'arbitre humain est appelé, mais le geste ne compte pas.
- **Exemples** :
  - BR-181.E1 (nominal) — Étant donné le niveau `MEDIUM` déclaré, quand l'agent arbitre juge acceptable un constat `HIGH` de « m1 », alors « m1 » est rendue à l'arbitre humain, et la remise nomme le constat, sa sévérité et l'avis.
  - BR-181.E2 (limite) — Étant donné « m1 » rendue sur un problème majeur, quand la machine sort de veille et que la vérification repasse, alors « m1 » est toujours rendue sur le même problème, et aucun run n'est lancé, hors l'évaluation finale d'une limite atteinte (BR-322).
  - BR-181.E3 (échec) — Étant donné « m1 » rendue sur un problème majeur, quand son push est ordonné, alors rien n'est envoyé à la forge, et le refus nomme le problème majeur.
  - BR-181.E4 (limite) — Étant donné un harnais qui refuse l'authentification pour « m1 », quand la vérification relit le run, alors « m1 » est rendue sur un problème majeur causé par un incident technique, et le geste qui la reprend ne compte pas comme une intervention.
- **Source** : décideur, 2026-12-21, Q2.34 (« éventuellement au moment de fusionner si vraiment un problème majeur intervient ») ; 2026-12-22, Q2.36 a (« Il ne t'appelle que sur un problème majeur »), Q2.37 a. BO-1 et le glossaire (« Incident technique ») pour ce qui compte. OD-2 b. *Proposition IA* pour la remise enregistrée et le refus de livrer. *Révisée le 2026-12-22* : décideur, Q2.36 a, Q2.42 a (un push déjà fait le reste, et le décideur est prévenu), Q2.60 a, Q2.63 a, Q2.70, Q2.75 ; *Proposition IA* de l'analyste métier, lots K (qui est l'arbitre humain, qui est prévenu, ce qui reste au décideur), L (la remise d'une mission dont l'état ne se lit pas) et O (l'évaluation jointe à la remise).
- **Justification** : un problème majeur est ce qu'aucune règle déclarée ne tranche. Livrer malgré lui, c'est livrer ce que personne n'a décidé.
- **Priorité** : Must — relâchée, une mission partirait vers la fusion sur un risque que personne n'a décidé.
- **Cas d'utilisation** : UC-12, UC-14, UC-18, UC-19, UC-20, UC-23

### BR-182 — Un survivant n'est accepté tel quel que dans la limite déclarée au cadrage

- **Statut** : Validé
- **Règle** : Le système ne doit accepter un survivant tel quel, sur l'avis de l'agent arbitre, que dans la limite que le décideur a déclarée au cadrage.
- **Critère de conformité** : accepté tel quel est une issue tranchée : le survivant n'est ni tué, ni figé, ni équivalent, et la mission l'accepte sans test. Ce n'est ni une équivalence, ni l'acceptation d'un risque de sécurité. La règle vaut à tout niveau d'exigence qui doit une campagne, critique compris. La limite est un nombre de survivants par mission : ceux que nunki a acceptés tels quels, et dont l'issue tient encore. Sa valeur appartient à chaque projet ; la forme de sa déclaration se conçoit en phase 5. Sans limite déclarée, aucun survivant n'est accepté tel quel. Au-delà de la limite, ou sans elle, l'avis n'est pas appliqué, et c'est un problème majeur (BR-180). Un humain nommé peut aussi accepter un survivant tel quel, avec sa raison ; la limite ne le borne pas (BR-171), et ce survivant n'y compte pas. À la porte de mutation, un survivant accepté tel quel compte comme une issue : au niveau critique, il n'est plus un survivant sans issue ; au niveau standard, il compte dans la part qui se mesure au seuil. La note de la porte le compte à part des mutants tués (BR-112). Il n'entre jamais au registre des équivalences. Un humain nommé peut retirer cette issue avant la fusion ; le survivant ne compte alors plus dans la limite (BR-227). D'une campagne à la suivante, il revient au jugement de l'agent arbitre, comme une équivalence (BR-142).
- **Exemples** :
  - BR-182.E1 (nominal) — Étant donné une limite de deux survivants déclarée au cadrage, un seul déjà accepté sur « m1 », quand l'agent arbitre juge « m-8 » accepté tel quel avec sa raison, alors « m-8 » est accepté tel quel, signé « nunki, sur l'avis de l'agent arbitre », et rien n'entre au registre.
  - BR-182.E2 (échec) — Étant donné aucune limite déclarée pour « m1 », quand l'agent arbitre juge « m-8 » accepté tel quel, alors rien n'est écrit sur « m-8 », et « m1 » est rendue à l'arbitre humain sur un problème majeur.
  - BR-182.E3 (limite) — Étant donné « m1 » au niveau critique, dont « m-8 », accepté tel quel dans la limite, est le seul survivant, quand la porte de mutation se joue, alors elle est verte, et sa note compte « m-8 » à part des mutants tués.
  - BR-182.E4 (limite) — Étant donné une limite de deux survivants, et deux déjà acceptés sur « m1 », quand l'agent arbitre juge « m-9 » accepté tel quel, alors rien n'est écrit sur « m-9 », et c'est un problème majeur.
- **Source** : décideur, 2026-12-21, Q2.34, précisé le 2026-12-22 (les issues de l'agent arbitre : « équivalent, accepté tel quel, ou à traiter »). SRC-1 § 4.4, porte 7, disait trois issues (tué, bug figé, équivalent), et qu'au niveau `critical` chaque survivant en reçoit une : la règle s'en écarte par Q2.38 a (décideur, 2026-12-22). Au niveau `standard`, le seuil de SRC-1 reste. OD-22 pour le mot « acceptation ». Q2.72 a (décideur, 2026-12-22) : la limite est un nombre par mission, et non une part des mutants (OD-27, tranchée). *Proposition IA* de l'analyste métier, lot N (2026-12-22) : un survivant qu'un humain accepte n'y compte pas. *Proposition IA* pour le report à la campagne suivante, et pour l'humain que la limite ne borne pas. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-20 : l'issue retirée.
- **Justification** : un survivant accepté sans test est une dette de test choisie. Le décideur doit dire d'avance jusqu'où il la permet, sinon la porte de mutation se vide par cette issue.
- **Priorité** : Must — relâchée, l'agent arbitre pourrait accepter tous les survivants, et la porte de mutation ne mesurerait plus rien.
- **Cas d'utilisation** : UC-18

### BR-183 — Redemander un survivant jugé à traiter coûte une tentative

- **Statut** : Validé
- **Règle** : Si le codeur nomme dans une demande de décision un survivant déjà jugé à traiter, alors le système doit compter la demande comme une tentative échouée.
- **Critère de conformité** : un survivant est jugé à traiter quand un humain a refusé sa proposition, ou quand nunki l'a rouvert sur l'avis « à traiter » de l'agent arbitre (BR-141). Le refus suit le survivant d'une campagne à la suivante, et cette règle aussi. La demande entière est une tentative échouée du lot, comme une demande qui nomme autre chose qu'un survivant sans issue (BR-147) : rien n'est soumis à l'agent arbitre. La raison va au fichier de suivi, pour la tentative suivante. La première demande sur un survivant ne coûte rien (BR-184). Chaque redemande compte pour le désaccord (BR-186).
- **Exemples** :
  - BR-183.E1 (nominal) — Étant donné « m-7 », rouvert par nunki sur l'avis « à traiter » de l'agent arbitre, quand le codeur finit le lot « L3 » en demandant une décision sur « m-7 », alors c'est une tentative échouée de « L3 », « m-7 » n'est pas soumis de nouveau, et le fichier de suivi dit pourquoi.
  - BR-183.E2 (limite) — Étant donné « m-7 », refusé sur la campagne du commit « c1 », et la même mutation sous l'identifiant « m-9 » sur la campagne de « c2 », quand le codeur demande une décision sur « m-9 », alors c'est une tentative échouée.
  - BR-183.E3 (limite) — Étant donné la redemande de « m-7 » faite à la dernière tentative de « L3 », quand la vérification la relit, alors les tentatives de « L3 » sont épuisées, et c'est un problème majeur.
- **Source** : décideur, 2026-12-21, Q2.34, précisé le 2026-12-22 (« Un survivant à traiter que le codeur redemande lui coûte une tentative : la boucle est bornée »). SRC-1 § 4.5 ne connaît pas ce cas : un survivant refusé y était sans issue, et pouvait être nommé. *Proposition IA* : par analogie avec BR-147, la demande entière est une tentative échouée.
- **Justification** : sans coût, la demande rejouée à la même tentative (Q2.28 b) serait une boucle sans borne.
- **Priorité** : Must — relâchée, un codeur redemanderait sans fin le même survivant, à la même tentative, sans que rien ne s'arrête.
- **Cas d'utilisation** : UC-18

### BR-184 — Une demande de décision valide va à l'agent arbitre, sans rendre la mission

- **Statut** : Validé
- **Règle** : Quand un codeur fait une demande de décision valide, le système doit soumettre ses survivants à l'agent arbitre, sans rendre la mission à l'humain.
- **Critère de conformité** : la demande ne consomme aucune tentative (BR-95). Le système soumet chaque survivant nommé, et chaque proposition d'équivalence en attente de la campagne, avec son fichier, sa description, et la phrase et la source de la proposition. Une issue qu'un humain a retirée d'un survivant n'est plus parmi ses avis possibles (BR-304). Il applique l'avis (BR-174), puis relance le lot sur le travail où il s'était arrêté, à la tentative même qui a demandé la décision (Q2.28 b), même si c'était la dernière. Tant que l'avis manque, le lot attend l'agent arbitre (BR-176). Si l'avis fait un problème majeur, le lot reprend à cette même tentative quand l'arbitre humain reprend la mission (UC-20).
- **Exemples** :
  - BR-184.E1 (nominal) — Étant donné le codeur de « m1 » qui finit le lot « L3 », à sa tentative 1, en demandant une décision sur « m-7 », quand nunki a appliqué l'avis de l'agent arbitre, alors « L3 » repart à la tentative 1, et « m1 » n'a pas été rendue.
  - BR-184.E2 (limite) — Étant donné trois tentatives au cadre, et la demande faite par la tentative 3 de « L3 », quand nunki a appliqué l'avis, alors « L3 » repart à la tentative 3, et « m1 » n'est pas rendue pour tentatives épuisées.
  - BR-184.E3 (limite) — Étant donné la demande sur « m-7 », et « m-8 » qui porte une proposition en attente, quand le système soumet la demande, alors l'agent arbitre reçoit « m-7 » et « m-8 ».
- **Source** : décideur, 2026-12-21, Q2.34 ; 2026-12-21, Q2.28 b. SRC-1 § 4.5 disait que la demande rend la mission en décision attendue, que le HQ tranche (« Une décision attendue n'est pas une borne épuisée ») ; décideur, 2026-12-21, Q2.34. OD-6, tranchée (le passage d'`AwaitingRuling` au relecteur). *Proposition IA* pour soumettre aussi les propositions en attente. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-20 : l'issue retirée. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique : la priorité passe de *Must* à *Should*, selon la convention du § 1.
- **Justification** : la décision attendue rendait la main au décideur pour chaque survivant que le codeur ne sait pas tuer. C'est l'attente que Q2.34 supprime.
- **Priorité** : Should — relâchée, chaque demande du codeur arrêterait la mission jusqu'au retour du décideur : coûteux pour BO-1, mais visible et notifié.
- **Cas d'utilisation** : UC-14, UC-18

### BR-185 — Une proposition en attente va à l'agent arbitre avant que son lot soit terminé

- **Statut** : Validé
- **Règle** : Tant qu'un lot, ou le haut de la stack, porte une proposition d'équivalence en attente, le système ne doit tenir ni ce lot pour terminé, ni la mission pour vérifiée.
- **Critère de conformité** : quand les autres contrôles sont verts, le système soumet à l'agent arbitre chaque proposition, avec sa source et sa phrase. Il applique l'avis (BR-174) : une ratification, ou un refus qui renvoie au codeur (BR-141). Si une limite de la mission l'arrête avant l'avis, la proposition reste en attente, et elle est soumise après la reprise, comme une campagne incomplète (BR-99, BR-148).
- **Exemples** :
  - BR-185.E1 (nominal) — Étant donné « L1 », ses autres contrôles verts, dont « m-7 » porte une proposition, quand l'agent arbitre juge « m-7 » équivalent, alors nunki ratifie la proposition, et « L1 » est terminé.
  - BR-185.E2 (limite) — Étant donné le même lot, quand l'agent arbitre juge « m-7 » à traiter, alors « L1 » retourne au codeur en volet, avec ce refus pour cause.
  - BR-185.E3 (échec) — Étant donné le même lot, quand « m1 » atteint son temps de travail avant l'avis, alors rien n'est ratifié, rien ne part, et « m-7 » est soumis à l'agent arbitre une fois « m1 » reprise.
- **Source** : *Proposition de SRC-2*, reprise : le relecteur juge chaque proposition en attente (SRC-2 « En bref » 10, § 4.6). SRC-1 § 4.5 disait que « c'est là que le HQ répond », au push ; décideur, 2026-12-21, Q2.34 ; 2026-12-22, Q2.36 a. OD-6, tranchée. *Révisée le 2026-12-22* (décideur, Q2.40 a) : la ratification ne demande aucune politique déclarée. *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 et Q2.93 c : avant la fin du lot, et après une reprise.
- **Justification** : nunki livre seul (Q2.36 a). Une proposition qui attendrait un humain au push arrêterait la livraison.
- **Priorité** : Must — relâchée, un lot attendrait le décideur pour chaque proposition, ou partirait sur une équivalence que personne n'a jugée.
- **Cas d'utilisation** : UC-18

### BR-186 — Un désaccord qui dure est un problème majeur

- **Statut** : Validé
- **Règle** : Si le codeur redemande un même survivant jugé à traiter [seuil à fixer] fois sur la vie de la mission, alors le système doit tenir ce désaccord pour un problème majeur.
- **Critère de conformité** : redemander, c'est nommer le survivant dans une demande de décision (BR-183), ou le proposer de nouveau équivalent (BR-141), après qu'il a été jugé à traiter. Le compte vaut pour toute la vie de la mission, à travers les lots, les volets et les campagnes, comme le refus qu'il suit. Aucun geste ne le remet à zéro. La remise nomme le survivant, chaque avis de l'agent arbitre sur lui et chaque raison du codeur. Le seuil se mesure sur les missions archivées, puis se fixe (OD-41).
- **Exemples** :
  - BR-186.E1 (nominal) — Étant donné « m-7 » jugé à traiter, et redemandé moins de fois que le seuil, quand le codeur le redemande, alors c'est une tentative échouée, et pas un problème majeur.
  - BR-186.E2 (limite) — Étant donné « m-7 » jugé à traiter, et redemandé une fois de moins que le seuil, quand le codeur le redemande, alors « m1 » est rendue à l'arbitre humain sur un problème majeur, qui nomme « m-7 », les avis et les raisons du codeur.
- **Source** : décideur, 2026-12-22, Q2.37 a (« un désaccord qui dure entre le codeur et l'agent arbitre » ; « Ce qu'est un désaccord « qui dure » n'est chiffré par personne »). *Proposition de SRC-2* : « Un désaccord qui persiste au-delà des tentatives du lot » revient à l'humain (SRC-2 § 4.6). *Proposition IA* pour le compte sur la vie de la mission. *Révisée le 2026-12-22* (décideur, Q2.39 a) : N redemandes sur toute la mission ; OD-41 en fixe la valeur.
- **Justification** : chaque redemande coûte déjà une tentative. Mais d'un lot ou d'un volet à l'autre, les tentatives repartent, et le même désaccord pourrait revenir longtemps.
- **Priorité** : Should — relâchée, un désaccord durerait jusqu'à la borne des tentatives ou des volets, qui l'arrête : coûteux, mais visible.
- **Cas d'utilisation** : UC-18

### BR-187 — nunki ne lève un constat qu'au plus au niveau déclaré

- **Statut** : Validé
- **Règle** : Le système ne doit lever un constat sur l'avis de l'agent arbitre que si sa sévérité est au plus le niveau de gravité que le décideur a déclaré.
- **Critère de conformité** : « jusqu'au niveau » est inclusif : un constat au niveau déclaré est levé. Sans niveau déclaré, ce niveau est `LOW` (C-10). Il borne les trois formes de levée par nunki : comme risque accepté, comme faux positif, et comme corrigé, là où « corrigé » est un avis possible (BR-189). Un constat au-dessus du niveau, ou dont la sévérité ne se lit pas, n'est pas levé : c'est un problème majeur (BR-180), et rien du rapport n'est levé. Un humain nommé n'est pas borné par ce niveau : sa levée suit BR-150. La forme de sa déclaration se conçoit en phase 5.
- **Exemples** :
  - BR-187.E1 (nominal) — Étant donné le niveau `MEDIUM` déclaré pour « m1 », quand l'agent arbitre juge acceptable un constat `MEDIUM`, alors nunki le lève, signé « nunki, sur l'avis de l'agent arbitre ».
  - BR-187.E2 (limite) — Étant donné aucun niveau déclaré pour « m1 », quand l'agent arbitre juge acceptable un constat `MEDIUM`, alors rien n'est levé, et c'est un problème majeur.
  - BR-187.E3 (échec) — Étant donné le niveau `MEDIUM` déclaré, quand l'agent arbitre juge acceptable un constat `HIGH`, alors rien n'est levé, et c'est un problème majeur.
  - BR-187.E4 (limite) — Étant donné un constat dont la sévérité ne se lit pas, quand l'agent arbitre le juge acceptable, alors rien n'est levé, et c'est un problème majeur.
  - BR-187.E5 (échec) — Étant donné le niveau `MEDIUM` déclaré, et un `HIGH` de « L1 » corrigé par un commit qui ne touche que des tests, quand l'agent arbitre le juge corrigé, alors rien n'est levé, et c'est un problème majeur.
- **Source** : décideur, 2026-12-22, Q2.35 a (« jusqu'au niveau de gravité que tu fixes au départ. Au-dessus, c'est un problème majeur »). C-10 (sans politique, rien au-dessus de `LOW`) ; BR-151. SRC-1 § 4.5 disait qu'un constat au-dessus de `LOW` n'est « accepté comme risque » que « par l'humain » ; décideur, 2026-12-22, Q2.35 a. OD-27, tranchée (Q2.72 a). *Révisée le 2026-12-22* (décideur, Q2.49 b, Q2.69 a) : le niveau borne aussi la levée comme corrigé et comme faux positif.
- **Justification** : le niveau est la part du risque que le décideur délègue. Au-dessus, la décision lui revient.
- **Priorité** : Must — relâchée, nunki accepterait sur l'avis d'un agent un risque que le décideur n'a jamais délégué.
- **Cas d'utilisation** : UC-19

### BR-188 — Un rapport que le niveau d'exigence dit bloquant repart seul au codeur

- **Statut** : Validé
- **Règle** : Si le niveau d'exigence dit bloquant un rapport de sécurité que nunki ne lève pas seul, alors le système doit le renvoyer lui-même au codeur.
- **Critère de conformité** : BR-153 dit quand un rapport bloque, et BR-151 ce que nunki lève seul. Le renvoi ne demande aucun avis, et a le rapport pour cause (BR-156). Dans un lot, il ouvre un volet (BR-108) ; sur le contrôle complet de la fonctionnalité, un lot de correction (BR-332). L'agent security contrôle ensuite la correction (BR-204, BR-335) ; s'il trouve encore un constat bloquant, le rapport repart de même. Une seule exception : si le codeur, pour un rapport déjà renvoyé, n'a rien commité et dit pourquoi (BR-91), ou, dans le lot, n'a commité que des tests, aucun contrôle n'est dû de nouveau, et le rapport va à l'agent arbitre (BR-189). S'il ne reste ni volet au lot, ni lot de correction à la mission, c'est un problème majeur (BR-109, BR-333, BR-180).
- **Exemples** :
  - BR-188.E1 (nominal) — Étant donné « L1 » au niveau critique, à son premier contrôle de sécurité, un volet restant, quand l'agent security rapporte un `MEDIUM`, alors nunki renvoie « L1 » au codeur en volet, avec le rapport pour cause.
  - BR-188.E2 (limite) — Étant donné un `HIGH` de « L1 », renvoyé, puis corrigé dans le code de production, et un volet restant, quand le contrôle suivant rapporte un `HIGH`, alors nunki renvoie de nouveau « L1 » au codeur, sans demander d'avis.
  - BR-188.E3 (échec) — Étant donné « L1 » au niveau critique, à son premier contrôle de sécurité, sans volet restant, quand l'agent security rapporte un `MEDIUM`, alors aucun volet ne s'ouvre, et c'est un problème majeur.
  - BR-188.E4 (limite) — Étant donné un `HIGH` de « L1 », renvoyé une fois, et le codeur qui n'a rien commité pour lui et dit pourquoi, quand la vérification revient à la sécurité, alors le rapport n'est pas renvoyé de nouveau, et il est soumis à l'agent arbitre.
  - BR-188.E5 (limite) — Étant donné « L1 » au niveau critique, à son premier contrôle de sécurité, quand l'agent security rapporte un seul `LOW`, avec sa raison, alors nunki lève le rapport (BR-151), et aucun volet ne s'ouvre.
  - BR-188.E6 (nominal) — Étant donné tous les lots de « m1 » terminés, au niveau standard, quand le contrôle complet de la fonctionnalité rapporte un `HIGH`, alors un lot de correction s'ouvre, avec le rapport pour cause.
- **Source** : OD-3 (« b) renvoyer seul quand le niveau dit que le rapport bloque, s'arrêter sinon », recommandée) ; décideur, 2026-12-21, Q2.34 ; 2026-12-22, Q2.35 a, qui remplace « s'arrêter sinon » par l'avis de l'agent arbitre (BR-189). SRC-1 § 4.5 disait que le HQ renvoie (`mission iterate`), et que « Le niveau d'exigence lie aussi le HQ ». *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique : un rapport que nunki lève seul ne bloque pas. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.88, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : plus de tour ajouté ; un constat bloquant retrouvé repart au codeur, là où Q2.41 c l'envoyait à l'agent arbitre. *Révisée le 2026-12-27* : *Proposition IA* de l'analyste métier, lot R (2026-12-27), d'après la relecture critique (S5) : le run sans commit dit pourquoi.
- **Justification** : un rapport que le niveau dit bloquant n'a qu'une suite raisonnable : la correction. Demander un avis pour l'ordonner coûterait un run pour rien.
- **Priorité** : Must — relâchée, un rapport bloquant attendrait un humain, ou partirait sans correction.
- **Cas d'utilisation** : UC-19

### BR-189 — Ce que le codeur n'a pas corrigé va à l'agent arbitre

- **Statut** : Validé
- **Règle** : Quand un rapport de sécurité que nunki ne lève pas seul ne repart pas seul au codeur, le système doit soumettre chacun de ses constats à l'agent arbitre.
- **Critère de conformité** : le système soumet chaque constat avec sa sévérité, le commit contrôlé, ce que le codeur en a dit, et les avis possibles : « acceptable », « faux positif » ou « à corriger ». « Faux positif » dit, en une phrase, pourquoi le constat n'en est pas un. Un quatrième avis, « corrigé », n'est possible que dans un lot, quand le codeur a commité, après le dernier commit contrôlé, une correction que des tests seuls portent (BR-155). Il nomme le commit qui corrige, par son identifiant complet, et dit comment la correction a été vérifiée. Sans l'un des deux, ou avec un commit qui n'est pas sur la branche du lot ou ne vient pas après le dernier commit contrôlé, l'avis manque (BR-176). Un constat déjà tranché suit BR-347 ; refusé par un humain, BR-304. Le système applique l'avis au rapport entier. Si un constat est à corriger, le système renvoie le rapport au codeur, comme en BR-188, avec la raison de l'agent arbitre, et ne lève rien ; ce renvoi passe avant un problème majeur sur un autre constat. Si le niveau d'exigence dit que le rapport ne bloque pas, ce renvoi est forcé, et enregistré comme un écart au niveau d'exigence (BR-154). Sinon, si un constat jugé acceptable, faux positif ou corrigé dépasse le niveau déclaré, ou si sa sévérité ne se lit pas, c'est un problème majeur (BR-187). Sinon, le système lève le rapport, chaque constat comme risque accepté, comme faux positif ou comme corrigé, selon son avis, avec la raison de l'agent arbitre (BR-155, BR-177). Le commit qui corrige est nommé « non attaqué par l'agent security » (BR-167).
- **Exemples** :
  - BR-189.E1 (nominal) — Étant donné le niveau `MEDIUM` déclaré, et « L1 » au niveau standard, arrêté sur un rapport d'un `MEDIUM`, quand l'agent arbitre le juge acceptable avec sa raison, alors nunki lève le rapport, et la vérification reprend.
  - BR-189.E2 (limite) — Étant donné « L1 » au niveau standard, arrêté sur deux `MEDIUM`, quand l'agent arbitre juge l'un d'eux à corriger, alors nunki force le renvoi, en volet, et l'écart est enregistré avec la raison de l'agent arbitre.
  - BR-189.E3 (limite) — Étant donné « m1 » au niveau standard, et le contrôle complet de la fonctionnalité qui rapporte un `MEDIUM`, quand l'agent arbitre le juge à corriger, alors un lot de correction s'ouvre, avec cette raison, et rien n'est levé.
  - BR-189.E4 (échec) — Étant donné ce même rapport, quand l'agent arbitre juge le constat corrigé, alors rien n'est appliqué au rapport, et c'est une tentative échouée de l'agent arbitre.
  - BR-189.E5 (nominal) — Étant donné le niveau `MEDIUM` déclaré, et le `MEDIUM` de « L1 » corrigé par le codeur au commit « c6 », qui ne touche que des tests, quand l'agent arbitre le juge corrigé par « c6 », en disant comment il l'a vérifié, alors nunki le lève comme corrigé, et la vérification reprend.
  - BR-189.E6 (échec) — Étant donné ce même cas, quand l'agent arbitre juge le constat corrigé sans nommer de commit, alors rien n'est levé, et c'est une tentative échouée de l'agent arbitre.
  - BR-189.E7 (nominal) — Étant donné le niveau `MEDIUM` déclaré, et un `MEDIUM` de « m1 », quand l'agent arbitre le juge faux positif, avec la phrase « cette entrée ne vient jamais de l'extérieur », alors nunki lève le constat comme faux positif, avec cette raison.
  - BR-189.E8 (échec) — Étant donné le niveau `MEDIUM` déclaré, et un `HIGH` de « m1 », quand l'agent arbitre le juge faux positif, alors rien n'est levé, et c'est un problème majeur.
- **Source** : décideur, 2026-12-22, Q2.35 a (« Le cas : un constat de sécurité que le codeur n'a pas corrigé ») ; décideur, 2026-12-21, Q2.34. SRC-1 § 4.5 (« Deux formes, et deux verbes » ; « Le niveau d'exigence lie aussi le HQ » ; `--override`) disait que l'humain lève, renvoie ou force. *Proposition IA* pour le renvoi forcé et pour l'ordre entre les avis. OD-3, tranchée. *Révisée le 2026-12-22* (décideur, Q2.49 b, Q2.65 a, Q2.69 a) : « corrigé », pour une correction que des tests seuls portent, et « faux positif », jusqu'au niveau déclaré. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-20 : la levée retirée. *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après BR-334 : plus de tours. *Révisée le 2026-12-27* (décideur, Q2.97 a) : le constat déjà tranché.
- **Justification** : un rapport que le niveau ne dit pas bloquant demande un jugement : le risque vaut-il un retour au codeur ? C'est ce jugement que l'agent arbitre donne, et que nunki borne par le niveau du décideur.
- **Priorité** : Must — relâchée, un constat non corrigé attendrait un humain, ou serait levé sans jugement.
- **Cas d'utilisation** : UC-19

### BR-227 — Une levée ou un survivant accepté tel quel se retire jusqu'à la fusion

- **Statut** : Validé
- **Règle** : Tant que la mission n'est pas fusionnée, le système doit rendre à trancher un constat levé, ou un survivant accepté tel quel, quand un humain nommé retire cette décision.
- **Critère de conformité** : le retrait vaut pour toute levée, comme risque, comme faux positif ou comme corrigé, et pour tout survivant accepté tel quel, qu'un humain ou nunki en ait décidé. C'est une décision d'un humain : elle s'écrit sur l'état présent, en tenant le slot (BR-17, BR-140), et garde son auteur et sa date (BR-139). La raison est facultative ; donnée, elle est écrite au fichier de suivi. La décision retirée reste lisible, dite retirée. Elle ne compte plus : ni pour conclure le rapport, ni comme issue, ni dans la limite déclarée (BR-182). Les autres décisions tiennent. L'agent arbitre juge de nouveau le point, si plusieurs avis restent possibles, ou un humain le tranche ; aucun humain n'est attendu (BR-179). Voir aussi : l'issue retirée (BR-304), la mission et sa livraison (BR-305), et le retrait venu trop tard (BR-306).
- **Exemples** :
  - BR-227.E1 (nominal) — Étant donné « m1 » vérifiée et pas encore poussée, dont nunki a levé un constat `MEDIUM`, quand « Alice » retire cette levée, alors « m1 » n'est plus vérifiée, le constat est de nouveau à trancher, et un push est refusé.
  - BR-227.E2 (nominal) — Étant donné « m-8 » de « m1 », accepté tel quel par nunki, quand « Alice » retire cette décision, alors « m-8 » n'a plus d'issue, il ne compte plus dans la limite, et l'agent arbitre le juge équivalent ou à traiter.
  - BR-227.E7 (limite) — Étant donné le rapport de « m1 », dont deux constats ont été levés, quand « Alice » retire la levée de l'un, alors l'autre levée tient, et le rapport n'est plus conclu.
- **Source** : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-16 et IR-20, par analogie avec BR-145 (le retrait d'un avis d'équivalence) et BR-141 (un refus rouvre le survivant). Décideur, 2026-12-21, Q2.30 a (tout humain nommé peut trancher) et Q2.34 (nunki n'attend personne). SRC-1 § 4.5 ne prévoit pas de retirer une levée. *Révisée le 2026-12-22* : décideur, Q2.54 a ; *Proposition IA* de l'analyste métier, lots L (le texte publié après un retrait) et M (la règle est coupée : le reste va à BR-304 à BR-306).
- **Justification** : le décideur relit après coup ce que nunki a accepté en son nom. S'il ne peut pas revenir dessus quand rien n'est encore fusionné, il voit le risque entrer sans pouvoir l'arrêter. Et si nunki redonnait aussitôt la même issue, le retrait ne servirait à rien.
- **Priorité** : Must — relâchée, un risque qu'un humain a refusé après coup serait fusionné quand même.
- **Cas d'utilisation** : UC-18, UC-19, UC-23

### BR-304 — nunki n'accepte pas de lui-même ce qu'un humain a refusé

- **Statut** : Validé
- **Règle** : Tant qu'un point qu'un humain a refusé reste le même, le système ne doit pas l'accepter de lui-même.
- **Critère de conformité** : un humain refuse en retirant une issue, ou en renvoyant un rapport au codeur : le refus vaut alors pour les constats que nunki ne lèverait pas seul (BR-151), et pour tous si le renvoi est forcé (BR-154). Les autres se jugent comme tout constat. L'issue refusée n'est plus parmi les avis possibles, et un avis gardé ne la rend pas. Pour un constat, ni « acceptable » ni « faux positif » ne le sont plus : l'humain le tient pour réel. Seul un humain nommé peut l'accepter ensuite. Ce refus tient tant que le constat est rapporté, même dans un autre rapport et sur un code changé. Quand un seul avis reste possible, nunki l'applique sans interroger l'agent arbitre : tant que « corrigé » n'est pas possible (BR-189), un constat refusé repart donc au codeur (BR-305) ; la borne atteinte, c'est un problème majeur (BR-109, BR-333). Ce renvoi porte la raison du refus, s'il y en a une ; si le niveau d'exigence le refuserait, il est enregistré comme un écart (BR-154). Si nunki ne sait pas dire qu'un constat est celui qu'un humain a refusé, il dit ce refus à l'agent arbitre, et ne lève pas le constat seul : jugé acceptable ou faux positif, c'est un problème majeur (BR-180). Un survivant garde ce refus à la campagne suivante, comme un refus (BR-141).
- **Exemples** :
  - BR-304.E1 (nominal) — Étant donné un rapport de deux `LOW` du lot en cours, que nunki a levé seul, quand « Alice » retire la levée de l'un, alors nunki ne la redonne pas : ce constat repart au codeur, en volet, et l'autre levée tient.
  - BR-304.E2 (limite) — Étant donné « m-8 », dont « Alice » a retiré l'acceptation, et une nouvelle campagne qui le retrouve, quand il est soumis à l'agent arbitre, alors « accepté tel quel » n'est pas parmi les avis possibles.
  - BR-304.E3 (échec) — Étant donné la levée d'un constat du lot en cours retirée, « corrigé » n'étant pas possible, et aucun volet restant, quand nunki en vient à ce constat, alors rien n'est levé, et c'est un problème majeur.
  - BR-304.E4 (échec) — Étant donné la levée d'un `MEDIUM` retirée par « Alice », et le lot de correction qui ne l'a pas corrigé, quand le contrôle complet le rapporte de nouveau, alors nunki ne le lève pas : il repart au codeur, et la borne atteinte, c'est un problème majeur.
  - BR-304.E5 (limite) — Étant donné le même refus, et un constat dont nunki ne sait pas dire si c'est le même, quand l'agent arbitre le juge acceptable, alors rien n'est levé, et c'est un problème majeur.
  - BR-304.E6 (limite) — Étant donné un rapport d'un `HIGH` et d'un `LOW` que « Alice » renvoie au codeur, le `HIGH` corrigé, quand le rapport suivant ne porte plus que le `LOW`, avec sa raison, alors nunki le lève seul.
- **Source** : reprise de BR-227, coupée. *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique. *Proposition IA* de l'analyste métier, lot N (2026-12-22), d'après Q2.65 a et Q2.69 a : « faux positif » n'est pas non plus redonné. *Révisée le 2026-12-27* (décideur, Q2.97 a, élargie : « ce qu'un humain a refusé, seul un humain peut l'accepter ensuite ») ; *Proposition IA* de l'analyste métier, lot R (2026-12-27) : ce que refuse un renvoi, le refus qui tient même sur un code changé, et le constat que nunki ne reconnaît pas (H-26). *Acceptée le 2026-12-27* (décideur, Q2.102) : le refus d'un humain tient même si le code change, tant que le constat est rapporté.
- **Justification** : si nunki redonnait la même issue, aussitôt ou au rapport suivant, le refus ne servirait à rien.
- **Priorité** : Must — relâchée, nunki passerait outre le refus d'un humain, sans que rien ne le montre.
- **Cas d'utilisation** : UC-18, UC-19, UC-23

### BR-305 — Un retrait arrête tout envoi, sans rouvrir un lot terminé ni défaire ce qui est poussé

- **Statut** : Validé
- **Règle** : Quand une levée, une équivalence ou l'acceptation d'un survivant est retirée avant la fusion, le système ne doit plus rien pousser ni fusionner de la mission tant que le point n'est pas tranché de nouveau, ou corrigé (BR-338).
- **Critère de conformité** : Une mission vérifiée ne l'est plus, et la vérification reprend à ce point ; une mission rendue sur un problème majeur le reste jusqu'à sa reprise (BR-181). Si le point doit retourner au codeur, c'est un volet dans le lot en cours (BR-108). Un lot terminé ne se rouvre pas : le point ouvre un lot de correction, une fois les lots prévus terminés (BR-332). Un push déjà fait reste fait, et les pull requests ouvertes le restent (BR-165) ; leur texte suit BR-292. Une livraison par nunki s'arrête, et reprend ensuite (BR-158, BR-195, BR-196). La réponse dit ce qui est déjà publié, et que nunki n'empêche pas quelqu'un de le fusionner sur la forge.
- **Exemples** :
  - BR-305.E1 (nominal) — Étant donné « m1 » vérifiée et pas encore poussée, quand « Alice » retire une levée, alors « m1 » n'est plus vérifiée, et un push est refusé.
  - BR-305.E2 (limite) — Étant donné « m1 » poussée, sa pull request ouverte et non fusionnée, quand « Alice » retire une levée, alors la pull request reste ouverte, nunki ne la fusionne pas, et la réponse dit que la branche est déjà publiée.
  - BR-305.E3 (limite) — Étant donné « m1 » rendue sur un problème majeur, quand « Alice » retire une levée, alors « m1 » reste rendue sur ce problème.
  - BR-305.E4 (limite) — Étant donné « L1 » terminé et « L2 », le dernier lot prévu, en cours, quand « Alice » retire la levée d'un constat de « L1 », alors « L1 » n'est pas rouvert, « L2 » continue sans partir, puis un lot de correction s'ouvre au-dessus, avec ce constat pour cause.
- **Source** : reprise de BR-227, coupée. *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique. *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 : le lot terminé.
- **Justification** : une mission vérifiée sur une décision retirée ne l'est plus. Mais ce qui est publié ne se reprend pas en silence.
- **Priorité** : Must — relâchée, un risque qu'un humain a refusé après coup serait fusionné quand même.
- **Cas d'utilisation** : UC-18, UC-19, UC-23

### BR-347 — Une décision sur un constat tient tant que le code qu'il vise n'a pas changé

- **Statut** : Validé
- **Règle** : Tant que le code que vise un constat n'a pas changé, le système doit garder la décision déjà prise sur lui, dans tout rapport qui le porte de nouveau.
- **Critère de conformité** : la décision est une levée, comme risque ou comme faux positif, ou un refus, par un humain ou par nunki. Un refus par nunki est un avis « à corriger » qu'il a appliqué ; un renvoi automatique (BR-188) n'en est pas un, et le constat se juge de nouveau au rapport suivant. La décision tient d'un contrôle à l'autre et d'un lot au contrôle complet. Un constat dont la levée tient ne fait pas bloquer un rapport (BR-153), n'est ni renvoyé ni soumis de nouveau, et un rapport où tous les constats sont levés est levé. Un constat dont le refus tient repart au codeur, dans les bornes (BR-188). nunki ne rejuge son propre refus que sur la réponse du codeur (BR-188, BR-189) ; celui d'un humain suit BR-304. Une levée comme corrigé ne tient pas contre un rapport qui retrouve le constat : il n'était pas corrigé. Quand le code visé a changé, ou quand nunki ne sait pas dire si c'est le même constat, c'est un point neuf, sauf ce qu'un humain a refusé (BR-304). Un recadrage qui réduit la politique rouvre les levées de nunki (BR-249). Le fichier de suivi dit la décision gardée, et le rapport où elle a été prise.
- **Exemples** :
  - BR-347.E1 (nominal) — Étant donné un `HIGH` de « L1 » levé par « Alice », et son code inchangé, quand le contrôle complet le rapporte de nouveau, alors la levée tient, et aucun lot de correction ne s'ouvre pour lui.
  - BR-347.E2 (nominal) — Étant donné « m1 » au niveau critique, et un `MEDIUM` de « L1 » levé par nunki au second contrôle de ce lot, quand le premier contrôle complet le rapporte seul, son code inchangé, alors le rapport ne bloque pas.
  - BR-347.E3 (limite) — Étant donné la même levée, et « L2 » qui a changé le code visé, quand le contrôle complet rapporte le constat, alors il se juge comme un constat neuf.
  - BR-347.E4 (échec) — Étant donné un `MEDIUM` que l'agent arbitre a jugé à corriger, son code inchangé et le codeur qui n'a rien répondu, quand un autre rapport le porte, alors il repart au codeur, sans nouvel avis.
- **Source** : décideur, 2026-12-27, Q2.97 a, élargie (« l'option a vaut pour toute décision sur un constat, acceptation ou refus, prise par un humain ou par nunki »). SRC-1 § 4.5 disait qu'« une acceptation vaut pour un `HEAD` ». *Proposition IA* de l'analyste métier, lot R (2026-12-27) : la réponse du codeur, la levée comme corrigé, et le constat que nunki ne reconnaît pas. H-26 (reconnaître le même constat dans deux rapports) reste à vérifier. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la relecture critique (point 6) : ce qu'est un refus par nunki.
- **Justification** : le contrôle complet se rejoue après chaque lot de correction. Sans cette règle, chaque risque déjà tranché reviendrait à chaque fois.
- **Priorité** : Must — relâchée, un nouveau rapport effacerait en silence le refus ou l'accord d'un humain.
- **Cas d'utilisation** : UC-14, UC-19

### BR-306 — Une fois la mission fusionnée ou archivée, un retrait est refusé

- **Statut** : Validé
- **Règle** : Si la mission est fusionnée ou archivée, alors le système doit refuser le retrait d'une levée ou d'un survivant accepté tel quel, et ne rien changer.
- **Critère de conformité** : le refus dit qu'il est trop tard, et nomme le commit fusionné quand il y en a un. Pour une mission poussée, le système lit d'abord sur la forge si elle est fusionnée. Si la forge ne répond pas, le retrait s'écrit, et la réponse dit que la fusion est inconnue. Si la forge dit ensuite que la mission était déjà fusionnée, le suivi dit que le retrait est venu trop tard, et la mission est tenue pour fusionnée (BR-197).
- **Exemples** :
  - BR-306.E1 (échec) — Étant donné « m1 » fusionnée, quand « Alice » retire une levée, alors le retrait est refusé : il est trop tard, et le refus nomme le commit fusionné.
  - BR-306.E2 (limite) — Étant donné « m1 » poussée, et la forge qui ne répond pas, quand « Alice » retire une levée, alors le retrait est écrit, et la réponse dit que la fusion de « m1 » est inconnue.
  - BR-306.E3 (nominal) — Étant donné « m1 » poussée, que la forge dit ouverte, quand « Alice » retire une levée, alors le retrait est écrit.
- **Source** : reprise de BR-227, coupée. *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique.
- **Justification** : ce qui est fusionné l'est. Un retrait accepté après coup ferait croire que le risque n'est pas entré.
- **Priorité** : Must — relâchée, l'état dirait refusé un risque qui est déjà dans la base.
- **Cas d'utilisation** : UC-18, UC-19

### BR-256 — Une reprise dit ce qui a changé, et qui le dit

- **Statut** : Validé
- **Règle** : Quand un humain reprend une mission rendue, le système doit exiger la raison de la reprise, et l'écrire avec son auteur et sa date.
- **Critère de conformité** : la raison dit ce qui a changé depuis l'arrêt. Vide ou faite d'espaces, elle est refusée. L'auteur est un humain nommé, comme pour toute décision (BR-139, BR-171). La reprise est écrite dans l'état de la mission et au fichier de suivi, que chaque rôle lit avant de travailler. Quand la mission était rendue sur un constat tu, seuls les runs qui doivent le corriger lisent la raison ; les autres lisent son auteur et sa date (BR-346). Elle dit aussi ce qu'elle a rendu (BR-258). La pull request la porte avec le problème majeur qu'elle suit (BR-202). Quand la cause est un secret, la pull request dit le genre de la décision, son auteur et sa date, et que sa raison est tue : elle est au fichier de suivi (BR-279). Une reprise refusée n'écrit rien. Elle compte pour une intervention, sauf quand la cause est un incident technique (BR-181).
- **Exemples** :
  - BR-256.E1 (nominal) — Étant donné « m1 » rendue sur les tentatives épuisées du lot « L3 », quand Alice la reprend avec la raison « le module de test manquait, il est sur la branche », alors « m1 » repart, et le codeur lit cette raison dans le fichier de suivi avant de travailler.
  - BR-256.E2 (échec) — Étant donné la même mission, quand Alice la reprend sans raison, alors la reprise est refusée, « m1 » reste rendue, et aucun run n'est lancé.
- **Source** : SRC-1 § 4.5 (« Et la main rendue se reprend »). *Proposition IA* : l'auteur nommé, d'après BR-139. *Révisée le 2026-12-27* (décideur, Q2.99 a) : qui lit la raison d'une reprise sur un constat tu.
- **Justification** : relancer sans rien changer rejoue le même échec. La raison force à nommer le changement, et l'agent suivant en a besoin.
- **Priorité** : Must — relâchée, une mission repart sans que personne sache ensuite pourquoi, ni qui l'a voulu : l'erreur est silencieuse.
- **Cas d'utilisation** : UC-20

### BR-257 — Une mission ne reprend qu'une fois sa cause levée

- **Statut** : Validé
- **Règle** : Si ce qui a rendu la mission reste à trancher ou à relever, alors le système doit refuser sa reprise, et nommer ce qui manque.
- **Critère de conformité** : ce qui est exigé dépend du cas (BR-180). Cas 1, non couvert par les règles : le survivant ou le constat est tranché par un humain ; les services sont approuvés, ou leurs données déclarées partagées, par le décideur (BR-77, BR-117) ; le délai de campagne est relevé par un recadrage (UC-11) ; un secret nouveau est déclaré faux positif, le risque d'un avis sans correctif est accepté par le décideur, ou la dépendance n'est plus à conserver (BR-280, BR-296) ; le chemin d'un commit interdit déjà parti est permis par un recadrage (BR-298) ; une mission jugée impossible telle que cadrée, jugement confirmé, est recadrée, ou la raison de la reprise dit pourquoi le cadre tient (BR-319). Cas 2, une borne : une limite de budget ou de temps est d'abord relevée par un recadrage ; des tentatives, des volets, des lots de correction ou des mises à jour par la forge (BR-205) épuisés ne demandent que la reprise. Cas 3, un désaccord qui dure : un humain a tranché ce survivant. S'il le juge à traiter et que le codeur le redemande, c'est de nouveau un problème majeur, car le compte ne revient pas à zéro (BR-186). Cas 4, une panne, une fusion que la forge refuse (BR-201), un check rouge pour le seul risque accepté (BR-311) ou que le code ne cause pas (BR-348), ou une tête de pull request inattendue (BR-194) : rien n'est exigé d'avance, car nunki ne sait pas juger la réparation, sauf pour un état de mission illisible : il doit se lire de nouveau (BR-260, BR-294). Il rejoue ; si la panne dure, la mission est rendue de nouveau. Le refus nomme chaque point qui manque et le geste qui le lève (IR-1, IR-20).
- **Exemples** :
  - BR-257.E1 (nominal) — Étant donné « m1 » rendue pour un constat au-dessus du niveau déclaré, et ce constat levé par Alice, quand elle reprend « m1 », alors « m1 » repart.
  - BR-257.E2 (échec) — Étant donné « m1 » rendue à 10 heures de travail sur 10, et aucun recadrage, quand Alice la reprend, alors la reprise est refusée : la limite de temps est toujours atteinte, et un recadrage la relève.
  - BR-257.E3 (limite) — Étant donné « m1 » rendue sur une authentification refusée, et rien de réparé, quand Alice la reprend, alors la reprise est faite. Le run suivant est refusé de même, et « m1 » est rendue de nouveau, sans tentative consommée.
- **Source** : BR-99, BR-152, BR-181, BR-186 et BR-248, réunies. *Proposition IA* : le refus tant que la cause tient, et le rejeu sans preuve après une panne. *Révisée le 2026-12-22* : décideur, Q2.60 a, Q2.61 a, Q2.70, Q2.75 ; *Proposition IA* de l'analyste métier, lots K (qui approuve les services), L (qui accepte le risque d'un avis, l'état qui doit se lire de nouveau), M (le commit interdit déjà parti) et O (la limite à relever, la mission impossible). *Révisée le 2026-12-27* (décideur, Q2.103 b) : le check exigé que le code ne cause pas.
- **Justification** : une reprise qui ne lève rien rend la mission une seconde fois, pour la même cause, et coûte une notification de plus.
- **Priorité** : Should — relâchée, la mission repart puis s'arrête aussitôt sur la même cause : coûteux, mais visible.
- **Cas d'utilisation** : UC-20

### BR-258 — Une reprise rend les essais épuisés, et un seul volet ou lot de correction

- **Statut** : Validé
- **Règle** : Quand une mission est reprise, le système ne doit rendre que les essais dont l'épuisement l'avait arrêtée, et jamais plus d'un volet ou d'un lot de correction.
- **Critère de conformité** : les tentatives épuisées, d'un lot, d'un agent qui juge ou de l'agent arbitre, sont rendues entières (BR-95, BR-176), comme les mises à jour de la branche par la forge (BR-205). Des volets ou des lots de correction épuisés, la reprise n'en accorde qu'un, écrit comme accordé par cet humain au-delà de la borne, avec sa raison (BR-109, BR-333). Les essais d'une panne repartent de zéro : l'attente d'un harnais (BR-97), d'un moteur de conteneurs (BR-283), d'une forge (BR-199), les reconstructions et les relances du moniteur (BR-225). Toute autre cause ne rend rien. Restent toujours tels quels : les volets de chaque lot et les lots de correction déjà comptés, avec leurs causes, les tokens, les heures, et le compte d'un désaccord. La réponse dit ce qui est rendu, et ce qui reste.
- **Exemples** :
  - BR-258.E1 (nominal) — Étant donné une borne de trois volets par lot, et « m1 » rendue sur les trois tentatives épuisées de « L3 », qui a dépensé un volet, quand Alice la reprend, alors « L3 » a de nouveau trois tentatives, et toujours deux volets.
  - BR-258.E2 (limite) — Étant donné « m1 » rendue sur les volets épuisés de « L2 », quand Alice la reprend, alors « L2 » a un volet de plus, écrit comme accordé par Alice. S'il finit rouge, « m1 » est rendue de nouveau.
  - BR-258.E3 (limite) — Étant donné « m1 » rendue sur une panne du harnais, les volets de « L2 » dépensés, quand Alice la reprend, alors aucun volet n'est accordé.
  - BR-258.E4 (limite) — Étant donné « m1 » rendue sur ses trois lots de correction épuisés, quand Alice la reprend, alors un quatrième s'ouvre, écrit comme accordé par Alice, et aucun autre.
- **Source** : SRC-1 § 4.5 (« Et la main rendue se reprend »), « La boucle est bornée » ; BR-95, BR-97, BR-109. *Proposition IA* : les mises à jour par la forge, les essais d'une panne autre que celle du harnais, et ceux de l'agent arbitre. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : l'attente du moteur de conteneurs. *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 et Q2.92 : par lot, et les lots de correction un par un.
- **Justification** : une tentative est un essai du même travail, une borne de volets est ce qui empêche une mission de tourner sans fin. Rendre les volets ou les lots de correction entiers effacerait la borne.
- **Priorité** : Must — relâchée, chaque reprise rouvre toute la borne, et la mission dépense sans limite et sans que rien le montre.
- **Cas d'utilisation** : UC-20

### BR-259 — Une reprise repart où la mission s'était arrêtée, une seule fois

- **Statut** : Validé
- **Règle** : Quand une mission est reprise, le système doit la relancer au lot, au rôle ou à l'étape où elle s'était arrêtée, sans refaire ce qui est acquis.
- **Critère de conformité** : les commits de la branche sont gardés. Les lots terminés, la base intégrée, les verdicts encore valides (BR-107) et les décisions prises le restent. Le run suivant part d'une session neuve du harnais (BR-95). Une panne ou des services non approuvés repartent à la même tentative. Une porte qui n'avait pas pu se jouer est rejouée sur le même run (BR-93). Une livraison repart de son étape enregistrée (BR-196). La reprise s'écrit en une fois, en tenant le slot (BR-17) : interrompue, elle est faite en entier ou pas du tout. De deux reprises simultanées, une seule est faite. La reprise relance le moniteur, sauf si le décideur l'a coupé (BR-118).
- **Exemples** :
  - BR-259.E1 (nominal) — Étant donné « m1 » rendue pendant le lot « L3 », avec « L1 » et « L2 » terminés, quand Alice la reprend, alors le codeur repart sur « L3 », et ni « L1 » ni « L2 » ne sont rejoués.
  - BR-259.E2 (limite) — Étant donné « m1 » rendue sur les volets épuisés de « L2 », quand deux reprises arrivent ensemble, alors un seul volet est accordé, et l'autre reprise est refusée.
  - BR-259.E3 (échec) — Étant donné une reprise interrompue avant d'être écrite, quand Alice relit « m1 », alors « m1 » est toujours rendue, rien n'a été rendu, et la même reprise peut être rejouée.
- **Source** : SRC-1 § 4.5 ; BR-17, BR-89, BR-93, BR-95, BR-196. *Proposition IA* : le tout ou rien, et les reprises simultanées.
- **Justification** : refaire ce qui est acquis coûte des runs, et accorder deux fois passerait la borne sans que personne l'ait voulu.
- **Priorité** : Must — relâchée, une reprise doublée accorde plus que ce que l'humain a décidé, sans le dire.
- **Cas d'utilisation** : UC-20

### BR-260 — Seule une mission rendue se reprend ainsi

- **Statut** : Validé
- **Règle** : Si une mission n'est pas rendue sur un problème majeur, alors le système doit refuser sa reprise, et dire son état.
- **Critère de conformité** : sont refusées : une mission qui avance, une mission vérifiée ou en livraison, une mission fusionnée, abandonnée ou archivée, et une mission dont l'état ne se lit pas, ou a été mis de côté. Pour un état illisible, le refus dit les deux suites : le réparer, puis reprendre, ou le mettre de côté (BR-294, BR-295). Un abandon est définitif (BR-266). Une mission seulement retenue ou gelée se reprend par UC-17, et le refus le dit. Une mission à la fois rendue et retenue n'est plus rendue après cette reprise, et reste retenue : la réponse dit que rien ne sera lancé tant que la retenue tient. L'inverse vaut aussi : lever la retenue ne la reprend pas (BR-136).
- **Exemples** :
  - BR-260.E1 (nominal) — Étant donné « m1 » rendue et retenue, quand Alice la reprend, alors « m1 » n'est plus rendue, aucun run n'est lancé, et la réponse nomme la retenue et le geste qui la lève.
  - BR-260.E2 (échec) — Étant donné « m1 » abandonnée, quand Alice la reprend, alors la reprise est refusée : l'abandon est définitif, et une nouvelle mission est la suite.
- **Source** : SRC-1 § 4.5 (« Et la main rendue se reprend ») ; BR-136. *Proposition IA* : la mission à la fois rendue et retenue. *Révisée le 2026-12-22* (décideur, Q2.60 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la suite que dit le refus.
- **Justification** : deux gestes lèvent deux arrêts différents. Les confondre relancerait une mission que le décideur a voulu tenir.
- **Priorité** : Must — relâchée, une mission que le décideur retient repart sans qu'il l'ait voulu.
- **Cas d'utilisation** : UC-20

### BR-261 — Relire ne retient pas la livraison

- **Statut** : Validé
- **Règle** : Pendant que le décideur relit une mission vérifiée, le système doit poursuivre sa livraison déclarée, sauf si le décideur a retenu la mission.
- **Critère de conformité** : nunki ne demande pas de relecture, n'en attend aucune, et ne devine pas qu'elle a lieu. Le décideur qui veut du temps retient la mission (UC-17) : rien n'est alors poussé ni fusionné par nunki jusqu'à ce qu'il lève la retenue. Il peut la pousser lui-même pendant ce temps ; la fusion est alors à lui (BR-203, BR-285). Une retenue posée après la demande de fusion peut venir trop tard, et la réponse le dit. Relire avant la fusion compte pour une intervention (BO-9 ; Q1.27 a). nunki n'en voit que la retenue, le rejeu d'une preuve ou le renvoi : ce sont eux qu'il compte.
- **Exemples** :
  - BR-261.E1 (nominal) — Étant donné « m1 » vérifiée, livrée jusqu'à la fusion, quand le décideur la lit sans la retenir, alors nunki la livre comme si personne ne lisait.
  - BR-261.E2 (limite) — Étant donné « m1 » vérifiée et retenue par le décideur, quand ses checks passent au vert, alors rien n'est fusionné, et la livraison reprend quand il lève la retenue.
- **Source** : décideur, 2026-12-22, Q2.36 a ; décideur, 2026-11-29, Q1.27 a ; BR-179. *Proposition IA* : la retenue comme moyen d'avoir du temps, et ce que nunki en compte. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : le push du décideur pendant la retenue.
- **Justification** : une relecture attendue remettrait un humain sur le chemin de chaque mission.
- **Priorité** : Must — relâchée, chaque mission attend une relecture que personne n'a promise, sans que rien le signale.
- **Cas d'utilisation** : UC-21

### BR-262 — Une preuve rejouée porte sur le commit jugé, et ne change rien

- **Statut** : Validé
- **Règle** : Quand le décideur rejoue une preuve, le système doit la jouer sur une copie propre du commit jugé, dans le slot de la mission, sans changer l'état de la mission.
- **Critère de conformité** : la copie vient du commit, jamais de l'arbre où l'agent a travaillé. Elle se joue sous le périmètre de la mission. La réponse nomme le commit, et rend la sortie et l'issue telles quelles, échappées (BR-126). Ce n'est ni une porte, ni un verdict : une preuve rouge ne renvoie rien d'elle-même, et une verte n'efface aucun rouge. Le rejeu est refusé pendant un run ou une campagne de la mission. Une fois la mission archivée, son slot n'existe plus, et le rejeu est refusé (UC-24).
- **Exemples** :
  - BR-262.E1 (nominal) — Étant donné « m1 » vérifiée au commit « c9 », quand le décideur rejoue la suite de tests, alors elle se joue sur une copie propre de « c9 », et « m1 » reste vérifiée quelle que soit l'issue.
  - BR-262.E2 (échec) — Étant donné un run de « m1 » en cours, quand le décideur rejoue une preuve, alors le rejeu est refusé et dit quel run est en cours.
- **Source** : SRC-1 § 4.2 (ligne `nunki exec`). *Proposition IA* : la preuve rejouée n'est pas un verdict.
- **Justification** : une preuve jouée sur l'arbre de l'agent prouve cet arbre, pas ce qui part.
- **Priorité** : Should — relâchée, le décideur relit sans pouvoir vérifier lui-même : coûteux, mais visible.
- **Cas d'utilisation** : UC-21

### BR-263 — Un renvoi après relecture porte sa raison, et ouvre un lot de correction

- **Statut** : Validé
- **Règle** : Quand un humain nommé renvoie au codeur une mission vérifiée, ou l'un de ses lots terminés, le système doit exiger sa raison, et ouvrir un lot de correction.
- **Critère de conformité** : la raison est obligatoire : aucun rapport ne la dit à sa place, à la différence d'un renvoi sur des constats (BR-156). Elle est écrite, datée et signée, au fichier de suivi, et elle est la cause du lot de correction (BR-332). Le renvoi vaut à tout niveau d'exigence. Un lot terminé ne se rouvre pas, et une mission vérifiée ne l'est plus. Le lot de correction s'ouvre une fois les lots prévus terminés. Il compte dans la borne, mais s'ouvre même quand elle est atteinte : un humain vient de le décider (BR-333). La pull request dit ce renvoi parmi les décisions (BR-202).
- **Exemples** :
  - BR-263.E1 (nominal) — Étant donné « m1 » vérifiée, quand le décideur la renvoie parce que « le commit c7 est hors du sujet », alors un lot de correction s'ouvre avec cette raison, et « m1 » n'est plus vérifiée.
  - BR-263.E2 (échec) — Étant donné « m1 » vérifiée, quand le décideur la renvoie sans raison, alors le renvoi est refusé, et « m1 » reste vérifiée.
  - BR-263.E3 (limite) — Étant donné « m1 » vérifiée après trois lots de correction, sa borne, quand le décideur la renvoie avec une raison, alors un quatrième s'ouvre, écrit comme accordé par lui.
  - BR-263.E4 (nominal) — Étant donné « m1 » vérifiée, quand « Lea », que le système sait nommer, la renvoie avec sa raison, alors le lot de correction s'ouvre, et le renvoi est signé « Lea ».
- **Source** : SRC-1 § 4.5 (« Et une mission vérifiée se relit avant de se pousser ») ; BR-109. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : tout humain nommé, comme en BR-171 (Q2.30 a). *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 : un lot de correction, au-delà de la borne s'il le faut.
- **Justification** : sans raison, le codeur ne sait pas quoi corriger, et dépense le lot de correction à deviner.
- **Priorité** : Must — relâchée, un refus d'un humain se perd, ou passe la borne sans être compté.
- **Cas d'utilisation** : UC-21

### BR-264 — Un renvoi vaut jusqu'à la fusion, et garde les pull requests ouvertes

- **Statut** : Validé
- **Règle** : Tant que la mission n'est pas fusionnée, le système doit accepter le renvoi d'un humain nommé, même après le push, sans rien fusionner avant une nouvelle vérification.
- **Critère de conformité** : un push déjà fait reste fait, et une pull request ouverte le reste (BR-165). Rien n'est fusionné avant que la mission soit de nouveau vérifiée (BR-195, BR-196). Le lot de correction part une fois terminé, avec sa propre pull request, posée au-dessus (BR-90) ; rien n'est réécrit, et le texte de la pull request de la fonctionnalité est mis à jour (BR-292). Si c'est le décideur qui avait poussé, ou si la pull request a été fermée sans fusion, le renvoi est accepté de même, mais nunki ne pousse plus seul : une fois la mission de nouveau vérifiée, le décideur ordonne le push (BR-285, BR-157). Quand la raison du renvoi est un conflit avec la base, le lot de correction commence par intégrer cette base, et le codeur résout le conflit (BR-330). La réponse dit que la branche est publiée, et que nunki n'empêche pas quelqu'un de la fusionner sur la forge. Le système lit d'abord sur la forge si la mission est fusionnée. Fusionnée ou archivée, le renvoi est refusé et ne change rien ; il nomme le commit fusionné quand il y en a un, et une nouvelle mission est la suite. Pendant une demande de fusion, il est refusé jusqu'à la réponse de la forge (BR-17). Si la forge ne répond pas, le renvoi s'écrit, et la réponse dit que la fusion est inconnue. S'il apparaît ensuite que la mission était fusionnée, elle est tenue pour fusionnée, et le suivi dit que le renvoi est venu trop tard, comme en BR-306.
- **Exemples** :
  - BR-264.E1 (nominal) — Étant donné « m1 », dont la pull request 12, celle de la fonctionnalité, est ouverte, quand le décideur la renvoie avec sa raison, alors la pull request 12 reste ouverte, rien n'est fusionné, et la correction y arrive une fois « m1 » de nouveau vérifiée.
  - BR-264.E2 (échec) — Étant donné « m1 » fusionnée au commit « f1 », quand le décideur la renvoie, alors le renvoi est refusé, nomme « f1 », et dit qu'une nouvelle mission est la suite.
  - BR-264.E3 (limite) — Étant donné « m1 » dont la pull request 12 a été fermée sans fusion, quand « Alice » la renvoie avec sa raison, alors le lot de correction s'ouvre, et la réponse dit que le décideur devra ordonner le push de la correction.
- **Source** : par analogie avec BR-227 ; BR-165, BR-196, BR-197. *Proposition IA* de l'analyste métier, lot H2 (2026-12-22). Le retour après un push a la forme que Q2.54 a donnée au retrait d'une décision. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lots K (tout humain nommé, la pull request fermée, le conflit avec la base) et L (le texte de la pull request). *Révisée le 2026-12-23* : *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après Q2.91 et BR-330 : la correction se pose au-dessus.
- **Justification** : la relecture a lieu quand la pull request est déjà ouverte, puisque nunki livre seul. Un renvoi refusé dès le push ne servirait presque jamais.
- **Priorité** : Must — relâchée, nunki fusionne ce que le décideur vient de refuser : l'erreur est irrattrapable.
- **Cas d'utilisation** : UC-21

### Exigences d'interaction

### IR-20 — Savoir ce qui reste à faire avant que la mission reparte

- **Statut** : Validé
- **Exigence** : Quand il tranche plusieurs points, l'arbitre humain doit pouvoir savoir, après chaque décision, ce qui reste à trancher et ce qui fera repartir la mission.
- **Critère de conformité** : après chaque décision, la réponse dit ce qui vient d'être tranché, les points qui restent, et si la mission peut repartir. Quand tout est tranché sur une mission rendue, elle dit que la mission ne repart pas d'elle-même, et quel geste la reprend. L'arbitre humain peut s'arrêter au milieu et revenir : ce qui est tranché l'est resté. S'il s'est trompé, il sait si la décision se reprend, comment, et jusqu'à quand.
- **Exemples** :
  - IR-20.E1 (nominal) — Étant donné un rapport de trois constats au-dessus du niveau déclaré, quand l'arbitre humain en lève un, alors il lit que deux restent, et que « m1 » attend toujours.
  - IR-20.E2 (limite) — Étant donné le dernier constat levé, quand l'arbitre humain lit la réponse, alors il sait que tout est tranché, et que « m1 » attend encore qu'il la reprenne.
  - IR-20.E3 (échec) — Étant donné douze propositions ratifiées d'un coup, et un arrêt à la cinquième, quand l'arbitre humain revient, alors il retrouve celles qui sont tranchées et celles qui restent, sans en refaire une.
- **Source** : UC-18 (3h, 3i, 7b), UC-19 (3e, 7c). S'appuie sur BR-145, BR-146, BR-152, BR-181, BR-227 et BR-306. *Proposition IA* : le compte de ce qui reste, et la fin de la suite de gestes. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après BR-227 : jusqu'à quand une décision se reprend.
- **Justification** : lever un constat ne conclut rien (BR-152), et trancher ne reprend pas la mission (BR-181). Qui ne le sait pas s'en va en croyant la mission repartie, et nunki ne le rappelle pas (BR-219).
- **Priorité** : Must — relâchée, la mission attend alors que l'arbitre humain la croit en route : une attente silencieuse.
- **Cas d'utilisation** : UC-18, UC-19, UC-20, UC-27

### Critères d'acceptation

### AC-192 — L'arbitre humain déclare équivalent un survivant nommé

- **Statut** : Validé
- **Vérifie** : UC-18, BR-173, BR-144

```gherkin
@AC-192
Scenario: The human arbiter rules a named survivor equivalent, and the ruling enters the project registry
  Given the survivor "m-7" of "m1" without an outcome
    And "m-7" is the only survivor on its file and description, and its replaced code appears once
  When the human arbiter rules "m-7" equivalent because "the buffer is rewritten before it is read"
  Then "m-7" holds a ruling of equivalence signed with the name of the human arbiter, with that reason and its date
    And the ruling is in the project registry of equivalences
```

### AC-193 — Un avis d'équivalence écrit par le codeur rend la porte rouge

- **Statut** : Validé
- **Vérifie** : UC-18, BR-173

```gherkin
@AC-193
Scenario: A ruling of equivalence written by the coder makes the mutation gate red
  Given the coder of "m1" that writes the survivor "m-7" as equivalent itself
  When the mutation gate plays
  Then the mutation gate is red
    And it names "m-7"
```

### AC-194 — Ratifier une proposition en fait un avis

- **Statut** : Validé
- **Vérifie** : UC-18, BR-173, BR-138

```gherkin
@AC-194
Scenario: Ratifying a proposal makes it a ruling with the sentence of the proposal
  Given the survivor "m-7" of "m1" that carries a proposal of the registry with its sentence
  When the human arbiter ratifies the proposal without giving a sentence
  Then "m-7" holds a ruling of equivalence with the sentence of the proposal
    And the ruling keeps the origin of the registry entry
```

### AC-195 — Une décision sans raison est refusée

- **Statut** : Validé
- **Vérifie** : UC-18, BR-138

```gherkin
@AC-195
Scenario: A refusal without a reason is refused
  Given the survivor "m-7" of "m1" that carries a proposal of the coder
  When the human arbiter refuses the proposal without a reason
  Then nothing is written
    And the proposal still awaits a decision
```

### AC-196 — Une décision que le système ne sait pas attribuer est refusée

- **Statut** : Validé
- **Vérifie** : UC-18, UC-19, BR-139

```gherkin
@AC-196
Scenario: A decision nunki cannot attribute to a named human is refused
  Given a machine where nothing names the human
    And the survivor "m-7" of "m1" that carries a proposal
  When the human ratifies the proposal
  Then the ratification is refused
    And nunki says it does not know who decides
    And nothing is signed "the human"
```

### AC-197 — Une décision pendant une vérification est refusée

- **Statut** : Validé
- **Vérifie** : UC-18, BR-140

```gherkin
@AC-197
Scenario: A ruling while a verification holds the mission is refused
  Given a verification of "m1" in progress
  When the human arbiter ratifies the proposal on "m-7"
  Then the ratification is refused
    And the refusal names the verification in progress
```

### AC-198 — Une décision sur un état illisible est refusée

- **Statut** : Validé
- **Vérifie** : UC-18, BR-140

```gherkin
@AC-198
Scenario: A ruling on a mission state that cannot be read is refused
  Given the state of "m1" that cannot be read
  When the human arbiter refuses the proposal on "m-7" because "the branch is reached by the empty input"
  Then nothing is written
    And nunki says it cannot read the state of "m1"
    And nunki never says that "m1" has not started
```

### AC-199 — Un refus rouvre le survivant, et le codeur en lit la raison

- **Statut** : Validé
- **Vérifie** : UC-18, BR-141

```gherkin
@AC-199
Scenario: A refusal reopens the survivor, and the next run of the coder reads its reason
  Given the survivor "m-7" of "m1" that carries a proposal of the coder
  When the human arbiter refuses the proposal because "the branch is reached by the empty input"
  Then the proposal is withdrawn and "m-7" is reopened
    And the refusal is written on "m-7" with its reason and its author
    And the next run of the coder reads that reason in the follow-up file
```

### AC-200 — Une nouvelle proposition sur un survivant refusé n'est pas une issue

- **Statut** : Validé
- **Vérifie** : UC-18, BR-141

```gherkin
@AC-200
Scenario: A new proposal on a refused survivor is no outcome
  Given the survivor "m-7" of "m1" whose proposal the human arbiter refused
  When the coder proposes "m-7" equivalent again
    And the mutation gate plays
  Then the gate counts "m-7" as a survivor without an outcome
```

### AC-201 — Refuser une proposition d'un lot fini par le codeur le lui renvoie

- **Statut** : Validé
- **Vérifie** : UC-18, BR-141

```gherkin
@AC-201
Scenario: Refusing a proposal on a lot the coder has finished sends the lot back to the coder
  Given the lot "L1" of "m1" finished by the coder, whose survivor "m-7" carries a proposal
  When the human arbiter refuses the proposal because "the branch is reached by the empty input"
  Then "L1" goes back to the coder in a volet
    And the cause of the volet is the refusal
```

### AC-202 — Un refus passe à la campagne suivante sous un autre identifiant

- **Statut** : Validé
- **Vérifie** : UC-18, BR-141

```gherkin
@AC-202
Scenario: A refusal is carried to the next campaign under another identifier
  Given the survivor "m-7" of "m1", refused
    And a next campaign where the same mutation, same file and same description, is the survivor "m-9"
  When that campaign is recorded
  Then "m-9" carries the refusal
```

### AC-203 — Un avis revient comme proposition à la campagne suivante

- **Statut** : Validé
- **Vérifie** : UC-18, BR-142

```gherkin
@AC-203
Scenario: A ruling comes back as a proposal of nunki at the next campaign
  Given the ruling on "m-7" given on the campaign of the commit "c1" of "m1"
  When the campaign of the commit "c2" finds the same mutation again
  Then "m-7" carries a proposal of nunki marked as carried, with the sentence of the ruling and "c1"
    And "m-7" holds no ruling on the campaign of "c2"
```

### AC-204 — Un avis ambigu ne passe pas à la campagne suivante

- **Statut** : Validé
- **Vérifie** : UC-18, BR-142

```gherkin
@AC-204
Scenario: No proposal is made when two survivors share the file and description of a ruled one
  Given the survivor "m-7" ruled equivalent on the campaign of "c1"
    And a campaign of "c2" with two survivors under other identifiers on the file and description of "m-7"
  When the campaign of "c2" is recorded
  Then neither survivor receives a proposal
```

### AC-205 — Le registre propose un avis donné sur une autre mission

- **Statut** : Validé
- **Vérifie** : UC-18, BR-142

```gherkin
@AC-205
Scenario: The registry proposes a ruling given on another mission
  Given a registry entry ruled on "m1" for a mutation of the file "reader"
  When a campaign of "m2" finds that mutation again with the same fingerprint
  Then the survivor carries a proposal from the registry
    And the proposal names "m1", its commit and its date
    And the survivor holds no ruling
```

### AC-206 — Un registre illisible ne propose rien

- **Statut** : Validé
- **Vérifie** : UC-18, BR-143

```gherkin
@AC-206
Scenario: A registry that cannot be read proposes nothing, and the follow-up file says so
  Given a project registry of equivalences that cannot be read
  When the campaign of "m2" is recorded
  Then no survivor receives a proposal from the registry
    And the follow-up file says the registry cannot be read
```

### AC-207 — Un avis sur un mutant ambigu vaut pour sa mission seulement

- **Statut** : Validé
- **Vérifie** : UC-18, BR-144

```gherkin
@AC-207
Scenario: A ruling on a mutant not identified without doubt stays in its mission
  Given the survivor "m-7" of "m1" whose replaced code appears twice in its file
  When the human arbiter rules "m-7" equivalent because "both copies are dead code"
  Then "m-7" holds the ruling in "m1"
    And the ruling does not enter the project registry
    And nunki says why it did not enter
```

### AC-208 — Retirer un avis ne change rien quand le registre ne peut être écrit

- **Statut** : Validé
- **Vérifie** : UC-18, BR-145

```gherkin
@AC-208
Scenario: Withdrawing a ruling changes nothing when the registry cannot be written
  Given the ruling on "m-7" of "m1", entered in the project registry
    And a project registry that cannot be written
  When the human arbiter withdraws the ruling on "m-7"
  Then the registry is unchanged
    And "m1" still holds the ruling on "m-7"
    And nunki says why
```

### AC-209 — Tout ratifier tranche exactement la liste montrée

- **Statut** : Validé
- **Vérifie** : UC-18, BR-146

```gherkin
@AC-209
Scenario: Ratifying every proposal rules exactly the list shown
  Given three proposals awaiting a decision on "m1"
  When the human arbiter ratifies every proposal at once
  Then nunki shows each proposal with its source and its sentence first
    And the three proposals become rulings, each with the sentence shown
```

### AC-210 — Tout ratifier ne tranche rien quand une proposition a changé

- **Statut** : Validé
- **Vérifie** : UC-18, BR-146

```gherkin
@AC-210
Scenario: Ratifying every proposal rules nothing when one changed after it was shown
  Given three proposals shown to the human arbiter on "m1"
    And one of them refused after it was shown
  When the ratification of the list is applied
  Then no proposal is ratified
    And nunki asks to list them again
```

### AC-211 — Tout ratifier, arrêté en route, dit ce qu'il a tranché

- **Statut** : Validé
- **Vérifie** : UC-18, BR-146

```gherkin
@AC-211
Scenario: A ratification of the list that stops midway says what it ruled
  Given three proposals shown to the human arbiter on "m1"
  When the ratification of the list stops at the second proposal
  Then nunki says the first proposal is ruled
    And nunki says whether the second one is written
    And nunki says the third one was not touched
```

### AC-212 — Une demande de décision sur un survivant qui a une proposition est une tentative échouée

- **Statut** : Validé
- **Vérifie** : UC-18, BR-147

```gherkin
@AC-212
Scenario: A request for a decision naming a survivor that carries a valid proposal is a failed attempt
  Given the survivor "m-7" of "m1" that carries a valid proposal
  When the coder finishes the lot "L3" asking for a decision on "m-7"
    And the verification reads that run back
  Then it is a failed attempt of the lot "L3"
    And no survivor is submitted to the arbiter agent
    And the follow-up file says why
```

### AC-213 — Sur une campagne incomplète, le renvoi au codeur ouvre un volet avec sa raison

- **Statut** : Validé
- **Vérifie** : UC-18, BR-148

```gherkin
@AC-213
Scenario: On an incomplete campaign, sending the reported survivors back opens a volet with its reason
  Given the campaign of the lot "L1" stopped at its deadline, with reported survivors
  When the human arbiter sends them back to the coder because "kill the reader's survivors first"
  Then a volet opens
    And the coder reads that reason in the follow-up file
```

### AC-214 — Sur une campagne incomplète, un renvoi sans raison est refusé

- **Statut** : Validé
- **Vérifie** : UC-18, BR-148

```gherkin
@AC-214
Scenario: On an incomplete campaign, sending back without a reason is refused
  Given the campaign of the lot "L1" stopped at its deadline
  When the human arbiter sends the survivors back to the coder without a reason
  Then the send-back is refused
    And the mutation gate is still not green
```

### AC-215 — Une proposition en attente laisse la mission continuer

- **Statut** : Validé
- **Vérifie** : UC-18, BR-149

```gherkin
@AC-215
Scenario: A proposal awaiting a decision does not stop the mission
  Given the lot "L1" of "m1", at the critical rigor, whose coder proposes "m-7" equivalent
  When the mutation gate plays
  Then the gate counts the proposal as an outcome
    And "L1" goes on with its verification
```

### AC-216 — Une fois l'avis de l'agent arbitre appliqué, le lot reprend à la même tentative

- **Statut** : Validé
- **Vérifie** : UC-18, BR-95, BR-184

```gherkin
@AC-216
Scenario: Once nunki applied the opinion of the arbiter agent, the lot is launched again at the attempt that asked
  Given the coder of "m1" that finished the lot "L3" at its attempt 1, asking for a ruling on the survivor "m-7"
    And the opinion of the arbiter agent on "m-7"
  When nunki has applied that opinion
  Then the lot "L3" is launched again on the work where it stopped, at the attempt 1
    And the follow-up file says so
```

### AC-217 — Une décision demandée par la dernière tentative ne rend pas la mission épuisée

- **Statut** : Validé
- **Vérifie** : UC-18, BR-95, BR-184

```gherkin
@AC-217
Scenario: A ruling asked by the last attempt launches the lot again at that attempt
  Given the lot "L3" of "m1" with three attempts
    And the coder of "m1" that finished "L3" at its attempt 3, asking for a ruling on the survivor "m-7"
  When nunki has applied the opinion of the arbiter agent on "m-7"
  Then the lot "L3" is launched again at the attempt 3
    And "m1" is not handed back as a lot whose attempts are exhausted
    And the follow-up file says so
```

### AC-218 — L'arbitre humain lève le rapport, et la vérification reprend

- **Statut** : Validé
- **Vérifie** : UC-19, BR-150, BR-138

```gherkin
@AC-218
Scenario: The human arbiter lifts the report with a reason, and the verification resumes
  Given the lot "L1" of "m1" stopped on a security report with a "MEDIUM" finding
  When the human arbiter lifts what the report still carries, because "the service is reachable only from the internal network"
  Then the state of "m1" keeps the lift with its reason, its author and its date
    And the follow-up file records it, dated
    And the verdict of the security agent stays as the agent rendered it
    And the verification of "m1" resumes where the report stopped it
```

### AC-219 — Sans niveau déclaré, un constat MEDIUM jugé acceptable est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-19, BR-150, BR-187

```gherkin
@AC-219
Scenario: Without a declared level, a MEDIUM finding the arbiter agent finds acceptable is a major problem
  Given the mission "m1" at the standard rigor, stopped on a report with a "MEDIUM" finding
    And no severity level declared in advance
  When the arbiter agent finds the "MEDIUM" finding acceptable
  Then nothing is lifted
    And "m1" is handed back to the human arbiter on a major problem that names the finding
```

### AC-220 — Une levée sans raison est refusée

- **Statut** : Validé
- **Vérifie** : UC-19, BR-138

```gherkin
@AC-220
Scenario: A lift without a reason is refused
  Given the mission "m1" stopped on a security report
  When the human arbiter lifts the report with a reason made of blanks
  Then nothing is lifted
    And "m1" stays stopped on the report
```

### AC-221 — nunki lève seul un rapport dont tous les constats sont LOW ou INFO

- **Statut** : Validé
- **Vérifie** : UC-19, BR-151

```gherkin
@AC-221
Scenario: nunki lifts a report whose findings are all LOW or INFO, each with its reason
  Given the security report of "m1" with a "LOW" and an "INFO" finding, each with its reason
  When the verification reads the verdict
  Then nunki lifts the whole report
    And the lift is marked as nunki's, not a person's
    And "m1" does not stop on the report
```

### AC-222 — Un seul MEDIUM empêche la levée par nunki

- **Statut** : Validé
- **Vérifie** : UC-19, BR-151

```gherkin
@AC-222
Scenario: A single MEDIUM finding keeps nunki from lifting the report
  Given the security report of "m1" with two "LOW" findings and one "MEDIUM" finding
  When the verification reads the verdict
  Then nothing is lifted
    And "m1" stops on the report
```

### AC-223 — Un LOW sans raison empêche la levée par nunki

- **Statut** : Validé
- **Vérifie** : UC-19, BR-151

```gherkin
@AC-223
Scenario: A LOW finding without a reason keeps nunki from lifting the report
  Given the security report of "m1" whose only "LOW" finding has no reason
  When the verification reads the verdict
  Then nothing is lifted
    And "m1" stops on the report
```

### AC-224 — Lever un seul constat ne conclut rien

- **Statut** : Validé
- **Vérifie** : UC-19, BR-152

```gherkin
@AC-224
Scenario: Lifting one finding of a report concludes nothing
  Given the security report of "m1" with two findings
  When the human arbiter lifts the first finding because "covered by the gateway"
  Then the lift is inventoried with its reason and its author
    And "m1" stays stopped on the report
```

### AC-225 — Au niveau standard, renvoyer un rapport sans HIGH est refusé

- **Statut** : Validé
- **Vérifie** : UC-19, BR-153

```gherkin
@AC-225
Scenario: At the standard rigor, sending back a report without HIGH is refused
  Given the lot "L1" of "m1", at the standard rigor, stopped on a report with two "MEDIUM" findings
  When the human arbiter sends the report back to the coder without forcing
  Then the send-back is refused
    And nunki names the two ways, lifting with a reason or forcing the send-back with a reason
```

### AC-226 — Un rapport sans sévérité lisible se renvoie

- **Statut** : Validé
- **Vérifie** : UC-19, BR-153

```gherkin
@AC-226
Scenario: A report with a finding of unreadable severity blocks, and can be sent back
  Given the lot "L1" of "m1", at the standard rigor, stopped on a report with a finding whose severity cannot be read
  When the human arbiter sends the report back to the coder
  Then a volet opens
```

### AC-227 — Un renvoi forcé est enregistré comme un écart avec sa raison

- **Statut** : Validé
- **Vérifie** : UC-19, BR-154

```gherkin
@AC-227
Scenario: A forced send-back is recorded as a departure from the rigor with its reason
  Given the lot "L1" of "m1", at the standard rigor, stopped on a report with two "MEDIUM" findings
  When the human arbiter forces the send-back because "both findings touch the authentication"
  Then a volet opens
    And a departure from the rigor is recorded with that reason, dated, in the follow-up file
    And the follow-up of "m1" lists that departure
```

### AC-228 — Forcer un renvoi que rien ne refuse est refusé

- **Statut** : Validé
- **Vérifie** : UC-19, BR-154

```gherkin
@AC-228
Scenario: Forcing a send-back that nothing refuses is refused
  Given the lot "L1" of "m1", at the standard rigor, stopped on a report with a "HIGH" finding
  When the human arbiter forces the send-back because "to be sure"
  Then the forcing is refused, for there is nothing to force
    And no departure is recorded
```

### AC-229 — Lever comme corrigé tant qu'un tour reste est refusé

- **Statut** : Remplacé par AC-346 (2026-12-23, *Proposition IA* de l'analyste métier, lot Q : plus de tours)
- **Vérifie** : UC-19, BR-155

```gherkin
@AC-229
Scenario: Lifting a report as fixed while a security round is left is refused
  Given the mission "m1" at the critical rigor, stopped on its first security round
  When the human arbiter lifts the report as fixed by the commit "c5"
  Then the lift is refused
    And nunki names the send-back, for the next round attacks the fix
```

### AC-230 — L'arbitre humain lève comme corrigé ce que des tests seuls corrigent

- **Statut** : Validé
- **Vérifie** : UC-19, BR-155, BR-204

```gherkin
@AC-230
Scenario: The human arbiter lifts a report as fixed when only tests carry the fix
  Given the security control of the lot "L1" played on "c5", with a "MEDIUM" finding
    And the coder fixed it in the commit "c6", which touches only tests, on the branch of "L1"
  When the human arbiter lifts the report as fixed by "c6", saying how it checked the fix
  Then the lift is kept as fixed, not as an accepted risk
    And "c6" is named as not attacked by the security agent
```

### AC-231 — La raison d'un renvoi va au codeur

- **Statut** : Validé
- **Vérifie** : UC-19, BR-156

```gherkin
@AC-231
Scenario: The reason of a send-back on findings reaches the coder
  Given the lot "L1" of "m1" stopped on a report with a "HIGH" finding
  When the human arbiter sends the report back because "fix the neighbouring function as well"
  Then the next run of the coder reads that reason, dated, in the follow-up file
    And the cause of the volet carries that reason
```

### AC-232 — Une levée devient caduque quand le codeur change le code que vise le constat

- **Statut** : Validé
- **Vérifie** : UC-19, BR-347, BR-204

```gherkin
@AC-232
Scenario: A lift lapses when the coder changes the code the finding targets, in the same lot
  Given the lot "L1" of "m1", whose security report on "c3" the human arbiter lifted
  When the coder changes the code that the finding targets, in the commit "c4"
  Then the lift does not hold for "c4"
    And the security agent controls "c4"
```

### AC-233 — Une levée pendant une vérification est refusée

- **Statut** : Validé
- **Vérifie** : UC-19, BR-140

```gherkin
@AC-233
Scenario: A lift while a verification holds the mission is refused
  Given the mission "m1" stopped on a security report
    And a verification of "m1" in progress
  When the human arbiter lifts the report because "covered by the gateway"
  Then the lift is refused
    And the refusal names the verification in progress
```

### AC-234 — Une levée interrompue avant d'être gardée ne compte pas

- **Statut** : Validé
- **Vérifie** : UC-19, BR-89

```gherkin
@AC-234
Scenario: A lift interrupted before the mission state keeps it does not count
  Given the mission "m1" stopped on a security report
  When the lift of the human arbiter is interrupted before the state of "m1" keeps it
  Then the report is not lifted
    And "m1" stays stopped on the report
```

### AC-268 — Un humain nommé autre que l'arbitre humain tranche, et la décision porte son nom

- **Statut** : Validé
- **Vérifie** : UC-18, UC-19, BR-171

```gherkin
@AC-268
Scenario: A named human who is not the human arbiter rules, and the ruling carries that name
  Given the mission "m1" whose human arbiter is "Arnaud"
    And "Lea", whom nunki can name, is not the human arbiter of "m1"
  When "Lea" declares the survivor "m-7" equivalent with the reason "dead branch"
  Then the ruling is written, signed "Lea", with its source and its date
    And the follow-up file shows that "Lea" ruled
```

### AC-270 — Une demande de décision va à l'agent arbitre, et la mission n'est pas rendue

- **Statut** : Validé
- **Vérifie** : UC-18, BR-184, BR-179

```gherkin
@AC-270
Scenario: A request for a ruling goes to the arbiter agent, and the mission is not handed back
  Given the survivor "m-7" of "m1" without an outcome
  When the coder finishes the lot "L3" at its attempt 1, asking for a ruling on "m-7"
    And the verification reads that run back
  Then "m-7" is submitted to the arbiter agent
    And "m1" is not handed back to a human
    And no attempt of "L3" is consumed
```

### AC-271 — nunki écrit l'équivalence que l'agent arbitre juge

- **Statut** : Validé
- **Vérifie** : UC-18, BR-173, BR-174, BR-177

```gherkin
@AC-271
Scenario: nunki rules a survivor equivalent on the opinion of the arbiter agent
  Given the survivor "m-7" of "m1" submitted to the arbiter agent
  When the arbiter agent finds "m-7" equivalent because "the buffer is rewritten before it is read"
  Then "m-7" holds an equivalence signed "nunki, on the opinion of the arbiter agent"
    And the equivalence carries the reason of the arbiter agent and its date
    And the follow-up file records it
```

### AC-272 — Sans politique déclarée, une équivalence jugée s'écrit quand même

- **Statut** : Validé
- **Vérifie** : UC-18, BR-173, BR-174, BR-179

```gherkin
@AC-272
Scenario: Without a declared policy, an equivalence the arbiter agent finds is written, and no human is awaited
  Given no risk policy declared in advance for "m1"
    And the survivor "m-7" of "m1" submitted to the arbiter agent
  When the arbiter agent finds "m-7" equivalent because "dead branch"
  Then "m-7" holds an equivalence signed "nunki, on the opinion of the arbiter agent"
    And "m1" is not handed back to a human
```

### AC-273 — Un survivant jugé à traiter est rouvert, sans politique déclarée

- **Statut** : Validé
- **Vérifie** : UC-18, BR-141, BR-174

```gherkin
@AC-273
Scenario: A survivor the arbiter agent finds to be handled is reopened, even without a declared policy
  Given no risk policy declared in advance for "m1"
    And the survivor "m-7" of "m1" that carries a proposal of the coder, submitted to the arbiter agent
  When the arbiter agent finds "m-7" to be handled because "the empty input reaches the branch"
  Then the proposal is withdrawn and "m-7" is reopened
    And the refusal on "m-7" is signed "nunki, on the opinion of the arbiter agent"
    And the next run of the coder reads that reason in the follow-up file
```

### AC-274 — Redemander un survivant jugé à traiter est une tentative échouée

- **Statut** : Validé
- **Vérifie** : UC-18, BR-183

```gherkin
@AC-274
Scenario: Asking again for a survivor found to be handled is a failed attempt
  Given the survivor "m-7" of "m1" that nunki reopened on the opinion "to be handled" of the arbiter agent
  When the coder finishes the lot "L3" at its attempt 1, asking for a ruling on "m-7"
    And the verification reads that run back
  Then it is a failed attempt of the lot "L3"
    And "m-7" is not submitted to the arbiter agent again
    And the follow-up file says why
```

### AC-275 — Un désaccord qui dure est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-18, BR-186, BR-180

```gherkin
@AC-275
Scenario: A survivor asked again up to the threshold of a lasting disagreement is a major problem
  Given the survivor "m-7" of "m1", found to be handled
    And the coder asked again for "m-7" one time fewer than the threshold of a lasting disagreement
  When the coder asks again for "m-7"
  Then "m1" is handed back to the human arbiter on a major problem
    And the handover names "m-7", each opinion of the arbiter agent on it and each reason of the coder
```

### AC-276 — Sans limite déclarée, un survivant accepté tel quel est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-18, BR-182, BR-180

```gherkin
@AC-276
Scenario: A survivor the arbiter agent accepts as is, with no limit declared at framing, is a major problem
  Given a framing of "m1" that declares no limit for survivors accepted as is
    And the survivor "m-8" of "m1" submitted to the arbiter agent
  When the arbiter agent finds "m-8" accepted as is
  Then nothing is written on "m-8"
    And "m1" is handed back to the human arbiter on a major problem that names "m-8"
```

### AC-277 — Un survivant accepté tel quel dans la limite n'entre pas au registre

- **Statut** : Validé
- **Vérifie** : UC-18, BR-182, BR-177

```gherkin
@AC-277
Scenario: A survivor accepted as is within the declared limit is written, and never enters the registry
  Given a limit for survivors accepted as is declared at the framing of "m1", not reached yet
    And the survivor "m-8" of "m1" submitted to the arbiter agent
  When the arbiter agent finds "m-8" accepted as is because "it only changes a log line"
  Then "m-8" is accepted as is, signed "nunki, on the opinion of the arbiter agent", with that reason
    And nothing about "m-8" enters the project registry of equivalences
```

### AC-278 — Une proposition en attente est ratifiée par nunki avant que le lot soit terminé

- **Statut** : Validé
- **Vérifie** : UC-18, BR-185, BR-149

```gherkin
@AC-278
Scenario: A pending proposal goes to the arbiter agent before the lot is completed, and nunki ratifies it
  Given the lot "L1" of "m1" with its other controls green, whose survivor "m-7" carries a proposal of the coder
  When the arbiter agent finds "m-7" equivalent
  Then nunki ratifies the proposal, signed "nunki, on the opinion of the arbiter agent"
    And "L1" is a completed lot
    And no proposal refuses its push
```

### AC-279 — Une proposition jugée à traiter renvoie le lot au codeur

- **Statut** : Validé
- **Vérifie** : UC-18, BR-185, BR-141

```gherkin
@AC-279
Scenario: A proposal the arbiter agent finds to be handled sends the lot back to the coder
  Given the lot "L1" of "m1" with its other controls green, whose survivor "m-7" carries a proposal submitted to the arbiter agent
  When the arbiter agent finds "m-7" to be handled because "the empty input reaches the branch"
  Then "L1" goes back to the coder in a volet
    And the cause of the volet is that refusal
```

### AC-280 — Un run de l'agent arbitre sans avis n'applique rien et ne coûte rien au codeur

- **Statut** : Validé
- **Vérifie** : UC-18, UC-19, BR-176

```gherkin
@AC-280
Scenario: A run of the arbiter agent that renders no opinion applies nothing and costs the coder nothing
  Given the survivor "m-7" of "m1" submitted to the arbiter agent
  When the run of the arbiter agent ends without an opinion
  Then nothing is applied to "m-7"
    And it is a failed attempt of the arbiter agent
    And no attempt of the coder is consumed
    And the arbiter agent is launched again
```

### AC-281 — Un avis sans raison n'applique rien à son survivant

- **Statut** : Validé
- **Vérifie** : UC-18, BR-176

```gherkin
@AC-281
Scenario: An opinion without a reason applies nothing to its survivor, and the readable ones apply
  Given the survivors "m-7" and "m-8" of "m1" submitted to the arbiter agent
  When the arbiter agent finds "m-7" to be handled without a reason, and "m-8" to be handled because "the empty input reaches the branch"
  Then nothing is applied to "m-7"
    And "m-8" is reopened
```

### AC-282 — Les tentatives de l'agent arbitre épuisées font un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-18, UC-19, BR-176, BR-180, BR-181

```gherkin
@AC-282
Scenario: When the attempts of the arbiter agent are spent, the mission is handed back on a major problem
  Given the arbiter agent of "m1" with three attempts, two of them failed
  When its third run renders an opinion that cannot be read
  Then nothing is applied
    And "m1" is handed back to the human arbiter on a major problem that names the spent attempts of the arbiter agent
```

### AC-283 — Un run de l'agent arbitre tombé pour une cause du harnais est rejoué sans rien consommer

- **Statut** : Validé
- **Vérifie** : UC-18, UC-19, BR-96, BR-176

```gherkin
@AC-283
Scenario: A run of the arbiter agent that falls for a cause of the harness is replayed at the same attempt
  Given the run of the arbiter agent of "m1" at its attempt 1
  When the run falls on a quota reached
  Then the arbiter agent is replayed at its attempt 1
    And nothing is applied before its opinion is read
```

### AC-284 — Un avis écrit par le codeur ne compte pas

- **Statut** : Validé
- **Vérifie** : UC-18, BR-175

```gherkin
@AC-284
Scenario: An opinion the coder writes is no opinion of the arbiter agent
  Given the survivor "m-7" of "m1" submitted to the arbiter agent
    And an opinion "equivalent" on "m-7" written by the coder of "m1"
  When the verification reads the opinions on "m-7"
  Then the opinion written by the coder does not count
    And nothing is applied to "m-7" on it
```

Ce critère ne s'exécute qu'une fois OD-17 tranchée : elle dira comment un verdict ou un avis se garantit. D'ici là, nunki ne fusionne rien (BR-106, BR-175).

### AC-285 — La décision d'un humain donnée pendant le jugement de l'agent arbitre tient

- **Statut** : Validé
- **Vérifie** : UC-18, BR-178, BR-171

```gherkin
@AC-285
Scenario: A human ruling given while the arbiter agent judges the same survivor stands
  Given the survivor "m-7" of "m1" submitted to the arbiter agent
    And the human arbiter rules "m-7" equivalent because "dead code" before the opinion is read
  When the arbiter agent finds "m-7" to be handled
  Then "m-7" keeps the equivalence signed with the name of the human arbiter
    And the opinion of the arbiter agent is not applied to "m-7"
    And the follow-up file says so
```

### AC-286 — Une application interrompue reprend sur l'avis gardé

- **Statut** : Validé
- **Vérifie** : UC-18, UC-19, BR-178

```gherkin
@AC-286
Scenario: An application of an opinion interrupted midway resumes on the kept opinion without launching the arbiter agent again
  Given the opinion of the arbiter agent on "m-7" and "m-8" of "m1", kept in the state of "m1"
    And the machine went to sleep after nunki wrote the decision on "m-7"
  When the next verification of "m1" runs
  Then nunki applies the opinion on "m-8"
    And the arbiter agent is not launched again
    And the decision on "m-7" is written once
```

### AC-287 — Sur une campagne incomplète, l'avis « renvoyer » ouvre un volet avec sa raison

- **Statut** : Validé
- **Vérifie** : UC-18, BR-148

```gherkin
@AC-287
Scenario: On an incomplete campaign, the opinion "send back" of the arbiter agent opens a volet with its reason
  Given the campaign of the lot "L1" stopped at its deadline, with reported survivors
  When the arbiter agent says to send them back because "kill the reader's survivors first"
  Then a volet of "L1" opens
    And the coder reads that reason in the follow-up file
```

### AC-288 — Sur une campagne incomplète, l'avis « relever le délai » est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-18, BR-148, BR-180

```gherkin
@AC-288
Scenario: On an incomplete campaign, the opinion "raise the deadline" is a major problem
  Given the campaign of the lot "L1" of "m1" stopped at its deadline
  When the arbiter agent says the deadline of the campaigns must be raised
  Then no campaign is launched
    And "m1" is handed back to the human arbiter on a major problem that names the deadline
```

### AC-608 — Après la reprise, les survivants d'une campagne arrêtée à une limite sont soumis

- **Statut** : Validé
- **Vérifie** : UC-18, UC-20, BR-148, BR-99

```gherkin
@AC-608
Scenario: The survivors of a campaign stopped by a limit go to the arbiter agent once the mission is resumed
  Given the campaign of the lot "L1" of "m1" stopped at the limit on work hours, with reported survivors
    And this limit raised since by a reframe
  When the human arbiter resumes "m1"
  Then the reported survivors are submitted to the arbiter agent, with the opinions "send back" and "measure again"
    And no new campaign is launched before its opinion
```

### AC-609 — L'avis « mesurer de nouveau » lance une campagne, sans problème majeur

- **Statut** : Validé
- **Vérifie** : UC-18, BR-148, BR-174

```gherkin
@AC-609
Scenario: The opinion measure again launches a new campaign and hands nothing back
  Given the reported survivors of the campaign of the lot "L1" of "m1", stopped at a limit since raised, submitted to the arbiter agent
  When the arbiter agent says to measure again, with a reason
  Then a new campaign of "L1" is launched
    And no volet opens
    And "m1" is not handed back to a human
```

### AC-610 — Sans survivant rapporté, une campagne arrêtée à une limite est refaite

- **Statut** : Validé
- **Vérifie** : UC-18, UC-20, BR-148

```gherkin
@AC-610
Scenario: A campaign stopped by a limit with nothing reported is played again without an opinion
  Given the campaign of the lot "L1" of "m1" stopped at the limit on work hours, with no reported survivor
    And this limit raised since by a reframe
  When the human arbiter resumes "m1"
  Then a new campaign of "L1" is launched
    And nothing is submitted to the arbiter agent for the stopped one
```

### AC-641 — Une proposition en attente à une limite est soumise après la reprise

- **Statut** : Validé
- **Vérifie** : UC-18, UC-20, BR-185, BR-99

```gherkin
@AC-641
Scenario: A proposal still pending when the mission reaches a limit is submitted once the mission is resumed
  Given the lot "L1" of "m1" with its other controls green, whose survivor "m-7" carries a proposal
    And "m1" stopped at the limit on work hours before the opinion, this limit raised since by a reframe
  When the human arbiter resumes "m1"
  Then "m-7" is submitted to the arbiter agent
    And "L1" is not a completed lot before its opinion is applied
```

### AC-289 — Un rapport que le niveau d'exigence dit bloquant repart seul au codeur

- **Statut** : Validé
- **Vérifie** : UC-19, BR-188

```gherkin
@AC-289
Scenario: A security report the rigor says blocks goes back to the coder without anyone deciding
  Given the lot "L1" of "m1", at the critical rigor, at its first security control, with a volet left
  When the security agent reports a "MEDIUM" finding
  Then nunki sends "L1" back to the coder in a volet, with the report as cause
    And no opinion is asked of the arbiter agent
    And no human is awaited
```

### AC-554 — Au niveau critique, un rapport de LOW ne repart pas au codeur

- **Statut** : Validé
- **Vérifie** : UC-19, BR-188, BR-151

```gherkin
@AC-554
Scenario: A report of LOW findings only is lifted by nunki even at the critical rigor
  Given the lot "L1" of "m1", at the critical rigor, at its first security control, with a volet left
  When the security agent reports a single "LOW" finding, with its reason
  Then nunki lifts the report
    And no volet opens
```

### AC-290 — Le rapport d'un tour qui attaque une correction va à l'agent arbitre, même s'il porte un HIGH

- **Statut** : Remplacé par AC-640 (2026-12-23, *Proposition IA* de l'analyste métier, lot Q : un constat bloquant repart au codeur)
- **Vérifie** : UC-19, BR-188, BR-189, BR-204

```gherkin
@AC-290
Scenario: The report of the round that attacks a fix goes to the arbiter agent, even when it blocks
  Given the mission "m1" at the standard rigor, whose only round reported a "HIGH" finding on "c4"
    And the coder fixed it in production code, in the commit "c5"
  When the added security round reports a "HIGH" finding on "c5"
  Then the report on "c5" is submitted to the arbiter agent
    And nunki does not send it back by itself
```

### AC-640 — Un `HIGH` retrouvé sur une correction repart au codeur

- **Statut** : Validé
- **Vérifie** : UC-19, BR-188, BR-204, BR-153

```gherkin
@AC-640
Scenario: A HIGH finding reported again on a fix goes back to the coder in another volet
  Given the lot "L1" of "m1", at the critical rigor, whose first security control reported a "HIGH" finding
    And the coder fixed it in production code, in the commit "c5"
    And a volet left
  When the security agent reports a "HIGH" finding on "c5"
  Then nunki sends "L1" back to the coder in another volet, with that report as cause
    And no opinion is asked of the arbiter agent
```

### AC-291 — nunki lève un constat au niveau déclaré, sur l'avis de l'agent arbitre

- **Statut** : Validé
- **Vérifie** : UC-19, BR-187, BR-189, BR-177

```gherkin
@AC-291
Scenario: nunki lifts a finding at the declared level on the opinion of the arbiter agent
  Given the severity level "MEDIUM" declared in advance for "m1"
    And "m1" stopped on a report with a "MEDIUM" finding, submitted to the arbiter agent
  When the arbiter agent finds it acceptable because "the service is reachable only from the internal network"
  Then nunki lifts the report as an accepted risk, signed "nunki, on the opinion of the arbiter agent"
    And the lift carries the reason of the arbiter agent
    And the verdict of the security agent stays as the agent rendered it
    And the verification of "m1" resumes
```

### AC-292 — Un constat au-dessus du niveau déclaré est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-19, BR-187, BR-180, BR-181

```gherkin
@AC-292
Scenario: A finding above the declared level that the arbiter agent finds acceptable is a major problem
  Given the severity level "MEDIUM" declared in advance for "m1"
    And a "HIGH" finding of "m1", already sent back once, for which the coder committed nothing, submitted to the arbiter agent
  When the arbiter agent finds it acceptable
  Then nothing is lifted
    And "m1" is handed back to the human arbiter on a major problem that names the finding and its severity
```

### AC-293 — « À corriger » sur un rapport qui ne bloque pas force le renvoi, enregistré comme un écart

- **Statut** : Validé
- **Vérifie** : UC-19, BR-189, BR-154

```gherkin
@AC-293
Scenario: A finding the arbiter agent wants fixed, on a report that does not block, forces a send-back recorded as a departure
  Given the lot "L1" of "m1", at the standard rigor, stopped on a report with two "MEDIUM" findings, submitted to the arbiter agent
  When the arbiter agent finds one of them to be fixed because "both findings touch the authentication"
  Then nunki sends "L1" back to the coder in a volet, and lifts nothing
    And a departure from the rigor is recorded with that reason, signed "nunki, on the opinion of the arbiter agent"
```

### AC-294 — Une correction que des tests seuls portent se lève comme corrigée sur l'avis de l'agent arbitre

- **Statut** : Validé
- **Vérifie** : UC-19, BR-189, BR-155, BR-204

```gherkin
@AC-294
Scenario: A fix that only tests carry is lifted as fixed on the opinion of the arbiter agent, up to the declared level
  Given the severity level "MEDIUM" declared in advance for "m1"
    And the security control of the lot "L1" played on "c5", with a "MEDIUM" finding
    And the coder fixed it in the commit "c6", which touches only tests, on the branch of "L1"
  When the arbiter agent finds the finding fixed by "c6", saying how it checked the fix
  Then nunki lifts the finding as fixed, not as an accepted risk, signed "nunki, on the opinion of the arbiter agent"
    And no other security control of "L1" is played
    And "c6" is named as not attacked by the security agent
```

### AC-295 — Sur le contrôle complet de la fonctionnalité, l'avis « corrigé » n'applique rien

- **Statut** : Validé
- **Vérifie** : UC-19, BR-155, BR-176, BR-189

```gherkin
@AC-295
Scenario: On the full control of the feature, the opinion "fixed" is not one the arbiter agent may give, and applies nothing
  Given the report of the full security control of "m1", with a "MEDIUM" finding, submitted to the arbiter agent
  When the arbiter agent finds the finding fixed by "c5"
  Then nothing is lifted
    And it is a failed attempt of the arbiter agent
```

### AC-560 — Un faux positif au plus au niveau déclaré est levé sur l'avis de l'agent arbitre

- **Statut** : Validé
- **Vérifie** : UC-19, BR-189, BR-187, BR-150

```gherkin
@AC-560
Scenario: A finding the arbiter agent finds a false positive, within the declared level, is lifted as such
  Given the severity level "MEDIUM" declared in advance for "m1"
    And "m1" stopped on a report with a "MEDIUM" finding, submitted to the arbiter agent
  When the arbiter agent finds it a false positive, with its reason
  Then nunki lifts the finding as a false positive, with that reason, signed "nunki, on the opinion of the arbiter agent"
    And no human is awaited
```

### AC-561 — Un faux positif au-dessus du niveau déclaré est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-19, BR-189, BR-187, BR-180

```gherkin
@AC-561
Scenario: A finding above the declared level that the arbiter agent finds a false positive is a major problem
  Given the severity level "MEDIUM" declared in advance for "m1"
    And "m1" stopped on a report with a "HIGH" finding, submitted to the arbiter agent
  When the arbiter agent finds it a false positive, with its reason
  Then nothing is lifted
    And "m1" is handed back to the human arbiter on a major problem that names the finding and its severity
```

### AC-296 — Un rapport bloquant sans volet restant est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-19, BR-188, BR-180

```gherkin
@AC-296
Scenario: A blocking report with no volet left is a major problem
  Given the lot "L1" of "m1", at the critical rigor, at its first security control, with no volet left
  When the security agent reports a "MEDIUM" finding
  Then no volet opens
    And "m1" is handed back to the human arbiter on a major problem that names the spent volets
```

### AC-297 — Une mission rendue sur un problème majeur n'est jamais livrée

- **Statut** : Validé
- **Vérifie** : UC-18, UC-19, BR-181

```gherkin
@AC-297
Scenario: A mission handed back on a major problem is never delivered
  Given the mission "m1" handed back to the human arbiter on a major problem
  When the push of "m1" is ordered
  Then nothing of "m1" is sent to the forge
    And the refusal names the major problem
```

### AC-298 — Un problème majeur survit à la mise en veille de la machine

- **Statut** : Validé
- **Vérifie** : UC-18, UC-19, BR-181

```gherkin
@AC-298
Scenario: A major problem survives the machine going to sleep
  Given the mission "m1" handed back to the human arbiter on a major problem
  When the machine wakes up and the verification of "m1" runs again
  Then "m1" is still handed back on the same major problem
    And no run of "m1" is launched
```

### AC-299 — Un problème majeur causé par un incident technique ne compte pas comme une intervention

- **Statut** : Validé
- **Vérifie** : UC-18, UC-19, BR-181, BR-180

```gherkin
@AC-299
Scenario: A major problem caused by a technical incident calls the human arbiter without counting an intervention
  Given the harness of the arbiter agent of "m1" that refuses the authentication
  When the verification reads that run back
  Then "m1" is handed back to the human arbiter on a major problem caused by a technical incident
    And the gesture that resumes "m1" is not counted as an intervention
```

### AC-515 — Un humain nommé autre que l'arbitre humain retire une équivalence

- **Statut** : Validé
- **Vérifie** : UC-18, BR-145, BR-171

```gherkin
@AC-515
Scenario: A named human who is not the human arbiter withdraws an equivalence
  Given the ruling on "m-7" of "m1", entered in the project registry
    And "m1" not merged, whose human arbiter is "Arnaud"
  When "Lea", whom nunki can name, withdraws the ruling on "m-7"
  Then the ruling is no longer in the registry nor in "m1"
    And the withdrawal is signed "Lea"
```

### AC-341 — Une correction du code de production venue après le dernier tour est attaquée

- **Statut** : Remplacé par AC-343 (2026-12-23, *Proposition IA* de l'analyste métier, lot Q : plus de tour ajouté)
- **Vérifie** : UC-19, UC-14, BR-204

```gherkin
@AC-341
Scenario: A fix made after the last security round is attacked by one added round
  Given the mission "m1" at the standard rigor, whose only security round reported a "HIGH" finding on "c4"
    And the coder that fixed it in production code, in a volet, in the commit "c5"
  When the verification reaches the security step
  Then the security agent is launched once more, on "c5"
    And the state of "m1" records that the added round is played
```

### AC-342 — Un nouveau contrôle qui ne rapporte rien ne laisse rien à lever

- **Statut** : Validé
- **Vérifie** : UC-19, UC-14, BR-204

```gherkin
@AC-342
Scenario: A new control that reports nothing holds for the fix, and nothing is left to lift
  Given the security agent launched again on the fix "c5" of the lot "L1"
  When it reports nothing on "c5"
  Then its verdict holds for "c5"
    And no finding is submitted to the arbiter agent
    And the verification of "L1" goes on
```

### AC-344 — Au niveau critique, un survivant accepté tel quel dans la limite rend la porte verte

- **Statut** : Validé
- **Vérifie** : UC-18, UC-14, BR-182, BR-112

```gherkin
@AC-344
Scenario: At the critical rigor a survivor accepted as is within the declared limit counts as an outcome
  Given the mission "m1" at the critical rigor, whose only survivor "m-8" is accepted as is within the declared limit
  When the mutation gate plays
  Then the mutation gate is green
    And its note counts "m-8" apart from the killed mutants
```

### AC-345 — Au-delà de la limite déclarée, un survivant accepté tel quel est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-18, BR-182, BR-180

```gherkin
@AC-345
Scenario: A survivor accepted as is beyond the declared limit is a major problem
  Given a limit for survivors accepted as is of 2 declared at the framing of "m1", and 2 survivors already accepted by nunki
    And the survivor "m-9" of "m1" submitted to the arbiter agent
  When the arbiter agent finds "m-9" accepted as is
  Then nothing is written on "m-9"
    And "m1" is handed back to the human arbiter on a major problem that names "m-9" and the limit
```

### AC-346 — Lever comme corrigé une correction du code de production est refusé

- **Statut** : Validé
- **Vérifie** : UC-19, BR-155, BR-204

```gherkin
@AC-346
Scenario: Lifting a report as fixed is refused when the fix changes production code
  Given the lot "L1" of "m1", whose coder fixed the finding of its security control in production code, in the commit "c5"
  When the human arbiter lifts the report as fixed by the commit "c5"
  Then the lift is refused
    And nunki says that the security agent controls "c5"
```

### AC-400 — Au-dessus du niveau déclaré, une correction que rien n'attaque est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-19, BR-189, BR-187, BR-180

```gherkin
@AC-400
Scenario: An unattacked fix of a finding above the declared level is a major problem
  Given the severity level "MEDIUM" declared in advance for "m1"
    And a "HIGH" finding of the lot "L1", fixed by the coder in the commit "c6", which touches only tests
  When the arbiter agent finds it fixed by "c6"
  Then nothing is lifted
    And "m1" is handed back to the human arbiter on a major problem that names the finding and its severity
```

### AC-401 — Sans niveau déclaré, l'agent arbitre ne dit corrigé qu'un constat LOW au plus

- **Statut** : Validé
- **Vérifie** : UC-19, BR-187, BR-189

```gherkin
@AC-401
Scenario: Without a declared level, an unattacked fix of a MEDIUM finding is a major problem
  Given no severity level declared in advance for "m1"
    And a "MEDIUM" finding of the lot "L1", fixed by the coder in the commit "c6", which touches only tests
  When the arbiter agent finds it fixed by "c6"
  Then nothing is lifted
    And "m1" is handed back to the human arbiter on a major problem that names the finding
```

### AC-402 — Un avis « corrigé » qui nomme un commit déjà contrôlé n'applique rien

- **Statut** : Validé
- **Vérifie** : UC-19, BR-189, BR-176

```gherkin
@AC-402
Scenario: The opinion "fixed" applies nothing when its commit came before the last controlled one
  Given the security control of the lot "L1" played on "c5", and its finding fixed since in the commit "c6", which touches only tests
  When the arbiter agent finds the finding fixed by "c4", which came before "c5"
  Then nothing is lifted
    And it is a failed attempt of the arbiter agent
```

### AC-403 — Sans commit venu après le dernier contrôle, « corrigé » n'est pas proposé

- **Statut** : Validé
- **Vérifie** : UC-19, BR-189, BR-204

```gherkin
@AC-403
Scenario: The opinion "fixed" is not offered while the coder has committed nothing after the last control
  Given the security control of the lot "L1" played on its head commit "c5", with a "MEDIUM" finding
  When nunki submits the report to the arbiter agent
  Then the opinions offered are "acceptable", "false positive" and "to be fixed" only
```

### AC-416 — Un avis « corrigé » sans commit n'applique rien

- **Statut** : Validé
- **Vérifie** : UC-19, BR-189, BR-176

```gherkin
@AC-416
Scenario: The opinion "fixed" applies nothing when it names no commit
  Given the security control of the lot "L1" played on "c5", and its finding fixed since in the commit "c6", which touches only tests
  When the arbiter agent finds the finding fixed, without naming a commit
  Then nothing is lifted
    And it is a failed attempt of the arbiter agent
```

### AC-417 — Un avis « corrigé » qui ne dit pas la vérification n'applique rien

- **Statut** : Validé
- **Vérifie** : UC-19, BR-189, BR-176

```gherkin
@AC-417
Scenario: The opinion "fixed" applies nothing when it does not say how the fix was checked
  Given the security control of the lot "L1" played on "c5", and its finding fixed since in the commit "c6", which touches only tests
  When the arbiter agent finds the finding fixed by "c6", without saying how it checked the fix
  Then nothing is lifted
    And it is a failed attempt of the arbiter agent
```

### AC-427 — Une décision de nunki garde le niveau en vigueur ce jour-là

- **Statut** : Validé
- **Vérifie** : UC-19, BR-177

```gherkin
@AC-427
Scenario: A decision by nunki keeps the declared level that was in force when it was taken
  Given a "MEDIUM" finding of "m1" lifted by nunki under the declared level "MEDIUM"
  When the decider lowers the declared level to "LOW"
  Then the lift still says that the level in force was "MEDIUM"
```

### AC-428 — Une levée retirée avant le push rend le constat à trancher

- **Statut** : Validé
- **Vérifie** : UC-19, BR-227, BR-305

```gherkin
@AC-428
Scenario: Withdrawing a lift before the push puts the finding back to be ruled
  Given the mission "m1" verified and not pushed, with a "MEDIUM" finding lifted by nunki
  When "Alice", whom nunki can name, withdraws that lift
  Then the finding is to be ruled again
    And "m1" is no longer verified
    And the withdrawal is signed "Alice" and dated
    And no human is awaited
```

### AC-429 — Un survivant dont l'acceptation est retirée ne la reçoit plus de nunki

- **Statut** : Validé
- **Vérifie** : UC-18, BR-304, BR-227, BR-182

```gherkin
@AC-429
Scenario: A survivor whose acceptance was withdrawn is not accepted again by nunki
  Given the survivor "m-8" of "m1", accepted as is by nunki within the declared limit
    And "Alice", whom nunki can name, who withdrew that acceptance before the merge
  When nunki submits "m-8" to the arbiter agent again
  Then "accepted as is" is not among the opinions offered
    And "m-8" no longer counts in the declared limit
```

### AC-430 — Une levée retirée après le push arrête la livraison, sans défaire le push

- **Statut** : Validé
- **Vérifie** : UC-19, UC-23, BR-305, BR-195

```gherkin
@AC-430
Scenario: Withdrawing a lift on a pushed and unmerged mission stops the delivery and keeps the push
  Given the pull request of "m1" open in a delivery by nunki, its required checks not yet concluded
  When "Alice", whom nunki can name, withdraws the lift of a finding of "m1"
  Then the pull request of "m1" stays open
    And nunki does not merge "m1" until it is verified again
    And the answer says that the branch is already published
```

### AC-644 — Une levée retirée sur un lot terminé ouvre un lot de correction

- **Statut** : Validé
- **Vérifie** : UC-19, BR-305, BR-332, BR-338

```gherkin
@AC-644
Scenario: Withdrawing a lift on a completed lot does not reopen it, and opens a correction lot
  Given the completed lot "L1" of "m1", with a "MEDIUM" finding lifted by nunki
    And "L2", the last planned lot, in progress
  When "Alice", whom nunki can name, withdraws that lift
  Then "L1" is not reopened, and "L2" goes on
    And nothing more of "m1" is pushed until the finding is ruled again or fixed
    And once "L2" is completed, a correction lot opens with that finding as cause
    And the finding is fixed once neither the control of that correction lot nor the full control after it reports it
    And "L2", then that correction lot, are sent only then
```

### AC-673 — Une levée tient quand un autre rapport porte le même constat

- **Statut** : Validé
- **Vérifie** : UC-19, UC-14, BR-347, BR-335

```gherkin
@AC-673
Scenario: A finding lifted in a lot stays lifted when the full control reports it on unchanged code
  Given a "HIGH" finding of the completed lot "L1" of "m1", lifted by "Alice" with her reason
    And the code it targets unchanged since
  When the full security control of "m1" reports the same finding, and nothing else
  Then the lift of "Alice" holds, and the report does not block
    And no correction lot opens, and nobody is asked
```

### AC-674 — Un constat refusé par un humain n'est plus levé par nunki, même dans un autre rapport

- **Statut** : Validé
- **Vérifie** : UC-19, BR-304, BR-347

```gherkin
@AC-674
Scenario: nunki does not lift a finding that a human refused when the next report carries it again
  Given the severity level "MEDIUM" declared in advance for "m1"
    And a "MEDIUM" finding of "L1" lifted by nunki, whose lift "Alice" withdrew
    And the correction lot "C1", completed, that did not fix it
  When the full security control of "m1" reports the same finding
  Then neither "acceptable" nor "false positive" is an opinion nunki may apply to it
    And the finding goes back to the coder in another correction lot
```

### AC-431 — Après la fusion, le retrait d'une levée est refusé

- **Statut** : Validé
- **Vérifie** : UC-19, BR-306

```gherkin
@AC-431
Scenario: Withdrawing a lift after the merge is refused as too late
  Given the mission "m1" merged in the commit "f1", with a finding lifted before the merge
  When "Alice", whom nunki can name, withdraws that lift
  Then the withdrawal is refused because it is too late, naming "f1"
    And the lift is unchanged
```

### AC-478 — Une mission rendue sur ses tentatives repart au même lot

- **Statut** : Validé
- **Vérifie** : UC-20, BR-256, BR-258, BR-259

```gherkin
@AC-478
Scenario: A mission handed over on spent attempts starts again on the same lot
  Given "m1" handed over because the lot "L3" spent its 3 attempts
    And a bound of 3 volets per lot, 1 of them spent by "L3"
    And no hold on "m1"
  When "Alice", a named human, resumes "m1" with the reason "the missing test module is on the branch"
  Then the coder is launched on the lot "L3" with 3 attempts
    And the commits of "m1" are kept
    And 2 volets are left to "L3"
    And the follow-up file gives the reason, "Alice" and the date
```

### AC-479 — Des volets épuisés n'en regagnent qu'un, même pour deux reprises

- **Statut** : Validé
- **Vérifie** : UC-20, BR-258, BR-259

```gherkin
@AC-479
Scenario: Spent volets get only one back, even when two resumes arrive together
  Given a bound of 3 volets per lot
    And "m1" handed over because the lot "L2" spent its 3 volets
  When two resumes of "m1", each with a reason, arrive at the same time
  Then exactly one volet of "L2" is granted, recorded as granted beyond the bound by its author
    And the other resume is refused because "m1" is no longer handed over
```

### AC-642 — Des lots de correction épuisés n'en regagnent qu'un

- **Statut** : Validé
- **Vérifie** : UC-20, BR-258, BR-333

```gherkin
@AC-642
Scenario: Spent correction lots get only one back when the mission is resumed
  Given "m1" handed over with its 3 correction lots spent, on a new "HIGH" finding of the full control
  When "Alice", a named human, resumes "m1" with a reason
  Then a fourth correction lot is opened for that finding, recorded as granted beyond the bound by "Alice"
    And no other correction lot is granted
```

### AC-480 — Une reprise sans raison est refusée

- **Statut** : Validé
- **Vérifie** : UC-20, BR-256

```gherkin
@AC-480
Scenario: A resume without a reason is refused
  Given "m1" handed over on a major problem
  When "Alice" resumes "m1" without a reason
  Then the resume is refused, asking what has changed
    And "m1" is still handed over
    And no run is launched
```

### AC-481 — Une reprise est refusée tant que la limite atteinte n'est pas relevée

- **Statut** : Validé
- **Vérifie** : UC-20, BR-257

```gherkin
@AC-481
Scenario: A resume is refused until the reached limit is raised
  Given "m1" handed over with 10 work hours spent out of 10
    And no reframe since
  When "Alice" resumes "m1" with a reason
  Then the resume is refused, naming the limit on work hours and the gesture that raises it
    And "m1" is still handed over
```

### AC-482 — Reprendre une mission rendue ne lève pas sa retenue

- **Statut** : Validé
- **Vérifie** : UC-20, BR-260

```gherkin
@AC-482
Scenario: Resuming a mission that was handed over does not lift its hold
  Given "m1" handed over on a harness outage
    And "m1" held by the decider
  When "Alice" resumes "m1" with a reason
  Then "m1" is no longer handed over
    And "m1" is still held and no run is launched
    And the answer names the hold and the gesture that lifts it
```

### AC-483 — Relire sans retenir n'arrête pas la livraison

- **Statut** : Validé
- **Vérifie** : UC-21, BR-261

```gherkin
@AC-483
Scenario: Reading without a hold does not stop the delivery
  Given "m1" verified, whose declared delivery goes up to the merge
    And no hold on "m1"
  When the decider reads the branch of "m1" while its checks turn green
  Then nunki merges "m1" without asking for a review
```

### AC-484 — Une preuve rejouée se joue sur le commit jugé

- **Statut** : Validé
- **Vérifie** : UC-21, BR-262

```gherkin
@AC-484
Scenario: A replayed proof runs on the judged commit
  Given "m1" verified at the commit "c9"
    And an uncommitted file left in the tree of the agent
  When the decider replays the test suite on "m1"
  Then it runs on a clean copy of "c9", without that file
    And the answer names "c9" and gives the outcome
    And "m1" is still verified
```

### AC-485 — Un renvoi après le push ouvre un lot de correction, et garde les pull requests ouvertes

- **Statut** : Validé
- **Vérifie** : UC-21, BR-263, BR-264

```gherkin
@AC-485
Scenario: A send-back after the push opens a correction lot and keeps the pull requests open
  Given "m1" verified, with its pull requests open and not merged
    And 1 correction lot spent out of 3
  When the decider sends "m1" back with the reason "the commit c7 is off the subject"
  Then a correction lot is opened with that reason and 1 is left
    And "m1" is no longer verified
    And the pull requests stay open and nunki does not merge them
```

### AC-643 — Un renvoi au-delà de la borne ouvre quand même son lot de correction

- **Statut** : Validé
- **Vérifie** : UC-21, BR-263, BR-333

```gherkin
@AC-643
Scenario: A send-back opens its correction lot even when the bound is reached
  Given "m1" verified after 3 correction lots, its bound
  When the decider sends "m1" back with the reason "the commit c7 is off the subject"
  Then a correction lot is opened, recorded as granted beyond the bound by the decider
    And "m1" is not handed over
```

### AC-486 — Un renvoi après la fusion est refusé

- **Statut** : Validé
- **Vérifie** : UC-21, BR-264

```gherkin
@AC-486
Scenario: A send-back after the merge is refused
  Given "m1" merged at the commit "f1"
  When the decider sends "m1" back with a reason
  Then the send-back is refused because it is too late, naming "f1"
    And nothing about "m1" changes
```

### AC-511 — Après une fermeture sans fusion, la correction attend l'ordre du décideur

- **Statut** : Validé
- **Vérifie** : UC-21, BR-264, BR-285

```gherkin
@AC-511
Scenario: After a pull request closed without a merge, the corrected mission waits for the order of the decider
  Given "m1" whose pull request 12 was closed without a merge
    And "m1" sent back to the coder with a reason, then verified again
  When the verification ends
  Then nunki sends nothing to the forge and does not reopen the pull request 12
    And the decider is told that "m1" waits for the order to push
```

### AC-525 — Un renvoi pour un conflit ouvre un lot de correction qui commence par la base

- **Statut** : Validé
- **Vérifie** : UC-21, BR-264, BR-330, BR-332

```gherkin
@AC-525
Scenario: A send-back for a conflict opens a correction lot that starts with the base
  Given "m1" whose declared delivery stopped on a pull request in conflict with its base
    And a correction lot left
  When "Alice" sends "m1" back with the reason "conflict with the base"
  Then a correction lot opens, and the coder first integrates the base in it, without a rebase
    And the pull requests already open stay open
    And nunki merges nothing before "m1" is verified again
```
