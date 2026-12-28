## Livrer et clore

### Cas d'utilisation

### UC-22 — Pousser une mission vérifiée et ouvrir ses pull requests

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Faire partir vers la forge toute la stack d'une mission vérifiée, chaque lot et la fonctionnalité avec sa pull request, sur un seul ordre explicite du décideur, et seulement si ses verdicts tiennent.
- **Objectifs métier** : BO-4
- **Préconditions** : La mission est vérifiée (UC-14). Aucun problème majeur ne la tient (BR-181). Le décideur a pu lire tout ce qui sera publié, les parts que nunki ajoute comprises (BR-229). Le jeton du projet est en place, et seul son propriétaire peut le lire (BR-36). Le dépôt du projet nomme son dépôt distant sur la forge du projet.
- **Garanties en cas de succès** : Les commits jugés de chaque lot, puis de la fonctionnalité, sont sur la forge, chacun sous sa branche, envoyés avec le seul jeton du projet. Chacun a sa pull request, ouverte ou retrouvée, avec ses quatre parties, puis les notes de nunki (BR-338, BR-340, BR-202). L'état de la mission garde chaque commit poussé et sa date. Rien n'est fusionné : la fusion d'une mission que le décideur pousse lui-même reste à lui.
- **Garanties minimales** : Rien ne part sans l'ordre explicite du décideur, ou la livraison qu'il a déclarée d'avance (UC-23). Rien ne part en rouge. Rien d'autre que des commits jugés ne part. Si le décideur a lu ce qui partirait, rien d'autre que ce qu'il a lu n'est publié (BR-229). Aucun credential personnel ne sert. Un refus avant l'envoi ne laisse rien sur la forge. Un push fait reste fait : l'échec d'une pull request ne le dit jamais rouge. Un push interrompu se rejoue sans rien envoyer deux fois. Dans le dépôt du projet, le push n'écrit que les branches de la mission (C-11 ; décideur, 2026-12-27, Q2.98 a). Aucun agent ne pousse, n'ouvre de pull request ni ne fusionne.
- **Priorité** : Must (décideur, 2026-12-15, Q2.6) — c'est le push que le décideur ordonne, et ses contrôles sont ceux que nunki fait aussi quand il livre seul (UC-23) ; relâché, une branche partirait sans l'ordre du décideur ni ses verdicts : irrattrapable une fois publiée. *Révisée le 2026-12-22* (décideur, Q2.36 a).
- **Scénario nominal** :
  1. Le décideur ordonne de pousser la mission, par un argument explicite, sans dialogue. Un seul ordre vaut pour toute la stack (BR-157).
  2. Le système prend le slot de la mission le temps du push (BR-17). Il vérifie que la mission est vérifiée, et que chaque verdict dû tient sur le commit qu'il a jugé (BR-158).
  3. Le système vérifie que la mesure de mutation porte sur chaque commit qu'il pousse (BR-159).
  4. Le système vérifie le jeton du projet, et que le dépôt distant est sur la forge du projet (BR-161, BR-163).
  5. Le système rapatrie du slot les seuls commits jugés, par leur identifiant. Il vérifie de nouveau que chaque branche, côté dépôt du projet, est au commit jugé (BR-162).
  6. Le système envoie les lots de bas en haut, avec le jeton du projet et rien d'autre. Il ouvre la pull request de chacun vers la branche du lot précédent (BR-157, BR-160, BR-338). Si le projet déclare la stack de la forge, il les y lie (BR-344).
  7. Le système ouvre la pull request de la fonctionnalité vers la base : elle porte toute la stack, jusqu'au commit vérifié (BR-340).
  8. Le système garde chaque commit poussé et sa date dans l'état de la mission. Il dit au décideur ce qu'il a tu, et sur combien de constats (BR-168).
- **Extensions** :
  - 1a. Si l'ordre n'est pas explicite, ou n'est pas celui du décideur, alors le système refuse, et n'envoie rien (BR-157, BR-289).
  - 1b. Si l'état de la mission ne se lit pas, alors le système refuse, et dit qu'il ne le lit pas. Seul un état absent veut dire « pas démarrée » (BR-123).
  - 1c. Si la livraison déclarée envoie déjà la mission, alors nunki la livre seul, et le décideur n'a rien à ordonner : c'est UC-23. Pendant cette livraison, son push est refusé (BR-203). S'il retient d'abord la mission vérifiée, son push passe, et met fin à la livraison par nunki : la fusion est alors à lui (BR-285).
  - 1d. Si le décideur demande d'abord ce qui partira, alors le système le montre en entier, sans rien envoyer : la destination, puis chaque branche, son commit et sa pull request, avec les parts que nunki ajoute. Il dit aussi si le push serait refusé (BR-229).
  - 1e. Si ce qui partirait a changé depuis cette lecture, alors le système refuse avant tout rapatriement, dit ce qui a changé, et le montre de nouveau (BR-229).
  - 2a. Si une vérification, une décision ou un autre push tient la mission, alors le push est refusé, et nomme ce geste (BR-17, BR-140).
  - 2b. Si la mission n'est pas vérifiée, alors le système refuse, même si des lots sont terminés. Il nomme l'étape de la mission, ou le verdict qui manque ou vaut pour un autre commit. Aucun forçage ne passe outre (BR-158).
  - 2c. Si des commits d'un lot ne touchent que des tests et suivent son contrôle de sécurité, alors ils partent, et la pull request du lot les nomme « non attaqués par l'agent security » (BR-107, BR-158, BR-167).
  - 2d. Si la mission est un prototype, alors aucun verdict d'agent ni aucune mesure de mutation ne sont demandés, et ses pull requests n'ont pas de section de sécurité (BR-66, BR-323, BR-167). Le décideur peut fusionner lui-même un prototype ; nunki ne le fusionne jamais (BR-190 ; décideur, 2026-12-22, Q2.47 a).
  - 2e. Si le cadre figé note que la mission n'a pas de spécification, alors le push et les pull requests se font, et la fusion reste au décideur (BR-85 ; décideur, 2026-12-19, Q2.22 a).
  - 3a. Si la mesure de mutation ne porte pas sur le commit poussé, alors le système refuse, et nomme le geste qui en lance une (BR-159).
  - 3b. Si une proposition d'équivalence attend encore, alors le lot qui la porte n'est pas terminé, et le push est refusé. Il nomme la proposition, sa source et ses deux réponses (BR-149, BR-185 ; UC-18).
  - 3c. Si un test qu'une issue nomme n'est pas dans le commit poussé, alors le système refuse (BR-159).
  - 4a. Si le jeton du projet manque, si d'autres que son propriétaire peuvent le lire, ou si son droit d'accès ne se lit pas, alors le système refuse avant de rapatrier quoi que ce soit, et dit le chemin et comment le corriger (BR-161).
  - 4b. Si le dépôt distant n'est pas sur la forge du projet, alors le système refuse avant tout rapatriement, et dit où il est, sans le deviner (BR-163).
  - 4c. Si le texte gardé d'un lot ne se lit plus, alors le système refuse avant tout rapatriement, et dit pourquoi (BR-172 ; décideur, 2026-12-21, Q2.32 a).
  - 5a. Si une branche, dans le slot, n'est pas au commit jugé, alors le système refuse, et rien n'est rapatrié (BR-162).
  - 5b. Si, après le rapatriement, une branche côté dépôt du projet n'est pas au commit jugé, alors rien n'est envoyé (BR-162).
  - 6a. Si la forge refuse un commit, alors c'est un échec qui le dit : aucune pull request n'est ouverte pour lui, et rien de ce qui se pose dessus ne part (BR-165).
  - 6b. Si une pull request est déjà ouverte pour une branche, alors elle est retrouvée, et ce n'est pas un échec (BR-165). Son texte est mis à jour (BR-292). Un texte qu'un humain a modifié sur la forge est d'abord gardé, et le remplacement est dit (BR-293). Si la précédente a été fermée sans fusion, une nouvelle est ouverte (BR-285).
  - 6c. Si la forge refuse une pull request, ou ne répond pas, alors le push reste fait. Le système rend l'adresse exacte où l'ouvrir, avec la raison (BR-165).
  - 6d. Si la forge n'offre pas la stack, la refuse ou ne répond pas, alors les pull requests restent telles quelles, et le suivi le dit (BR-344).
  - 6e. Si un check est rouge sur la pull request d'un lot, alors le suivi le montre, et rien n'attend : tous les lots sont déjà terminés (BR-308).
  - 7a. Si la base a avancé depuis son intégration, alors la stack part telle qu'elle a été jugée, sans rebase. La pull request de la fonctionnalité porte un conflit s'il y en a un, et le décideur le résout ou renvoie la mission (BR-169 ; UC-21).
  - 8a. Si le push s'interrompt, alors le décideur le relance : ce qui est déjà sur la forge n'est pas envoyé de nouveau, et l'envoi reprend à ce qui manque (BR-165).
  - 8b. Si un autre geste a changé l'état de la mission pendant le push, alors l'écriture du commit poussé n'efface pas ce qu'il a écrit (BR-140).

Source : SRC-1 § 3.1, § 4.2 (ligne `nunki push` du tableau des verbes, « Qui pousse, en une phrase »), § 4.5 ; périmètre 7. Aussi : SRC-1 § 3.1 (« Le push n'a lieu qu'après validation humaine, et le merge est humain »), § 3.3, point 5 (« ne pousse que par `nunki push`, sur l'ordre explicite de l'humain »), § 4.2 (« Ce qui sort du slot est ce qui a été jugé » ; le verrou couvre `push`), § 4.4, porte 2 (la branche n'est « jamais rebasée par un agent »), § 4.5 (« `nunki push` rejoue la porte 7 sur ce qu'il pousse », « Rien ne se pousse en rouge », « `push`, tours épuisés », « Un constat accepté n'est pas un constat corrigé, et la pull request est publiée », « La limite, écrite ») ; le geste `nunki push --yes`. C-10, C-18, C-19 ; hors périmètre 4. Décideur, 2026-12-15, Q2.5 a ; décideur, 2026-12-19, Q2.22 a. *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : la porte 9 et le relecteur bloquant, et une mission sans critères qui ne va pas plus loin que la pull request (SRC-2 « En bref » 4, « Nouveau dans ce brouillon » 1, § 4.1, § 4.2) ; OD-7 a, OD-9 a (décideur, 2026-12-22, Q2.73 a) ; OD-22. Décideur, 2026-12-22, Q2.41 c, Q2.49 b, Q2.50 a, Q2.65 a (les commits non attaqués) ; décideur, 2026-12-21, Q2.31 a, Q2.32 a, Q2.33 b. Décideur, 2026-12-22, Q2.36 a : nunki pousse, ouvre la pull request et fusionne seul (UC-23) ; UC-22 reste le push que le décideur ordonne, et ses contrôles sont ceux de la livraison par nunki (BR-191). La fusion par nunki s'écarte de SRC-1 § 3.1 (« le merge est humain »). *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-21 : la lecture entière avant le push, et ce qui part est ce qui a été lu. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : le push qui met fin à la livraison par nunki, et celui qui suit une fermeture. *Révisé le 2026-12-22* (décideur, Q2.54 a, Q2.62 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : le texte d'une pull request déjà ouverte, et le décideur reconnu à son nom. *Révisé le 2026-12-22* (décideur, Q2.66, Q2.75, Q2.76) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : ce que nunki tait, l'évaluation due, et le câblage attaqué. *Révisé le 2026-12-23* (décideur, 2026-12-22, Q2.85 a, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : un ordre pour toute la stack. *Révisé le 2026-12-27* (décideur, OD-58 b, Q2.98 a, Q2.100) : les branches au pluriel, la stack de la forge, et les checks d'un lot montrés.

### UC-23 — Livrer une mission lot par lot, jusqu'à la fusion, sans geste du décideur

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Voir chaque lot terminé proposé sur la forge, puis la fonctionnalité vérifiée fusionnée dans sa branche cible, sans y intervenir, quand les règles posées d'avance le permettent.
- **Objectifs métier** : BO-1, BO-4
- **Préconditions** : Le décideur agit par la livraison qu'il a déclarée d'avance pour le projet (C-10 ; UC-6) : elle va jusqu'à la fusion dans la base de la mission, avec sa méthode de fusion (BR-190), et la forge laisse nunki y fusionner seul (BR-208). Un lot de la mission est terminé (UC-14). Aucun problème majeur ni aucune retenue ne tient la mission (BR-181 ; UC-17). Le jeton du projet est en place, et seul son propriétaire peut le lire (BR-36). Avant toute fusion, OD-15 et OD-17 sont tranchées, et la garantie de BR-106 et de BR-175 est prouvée par exécution (périmètre 20).
- **Garanties en cas de succès** : La base a reçu toute la fonctionnalité en une fois (BR-342), par la méthode que le projet a déclarée, une fois verts les checks exigés. Chaque lot a sa pull request, qui dit ce qu'il livre et chaque décision prise sur lui (BR-338, BR-340, BR-202). L'état de la mission garde chaque commit poussé, chaque pull request, le commit fusionné, la branche cible et la date de la fusion (BR-197). Le ticket que nomme le cadre est fermé (BR-343). nunki archive ensuite la mission seul (UC-24). Le décideur n'a fait aucun geste.
- **Garanties minimales** : Rien ne part au-delà de ce que la livraison déclarée permet (BR-190). Les contrôles sont ceux d'un push que le décideur ordonne : rien ne part en rouge, et rien ne part que des commits jugés (BR-191). Aucune pull request ne s'ouvre sur un constat de sécurité connu qui n'est ni corrigé ni levé (BR-338). La base reçoit toute la fonctionnalité, ou rien, même après une interruption (BR-342). La fusion n'est demandée que sur l'état présent de la mission, une fois verts les checks exigés sur la tête de la pull request de la fonctionnalité (BR-193, BR-194, BR-195, BR-205). Rien n'est fusionné sur un verdict ou un avis que le système ne peut pas garantir comme celui de son agent (BR-106, BR-175 ; OD-17). Une mission arrêtée sur un problème majeur n'est jamais fusionnée ; ce qui est poussé le reste, et ses pull requests restent ouvertes (BR-165, BR-181). Une livraison interrompue reprend de son état enregistré, sans rien envoyer ni fusionner deux fois (BR-196). Un silence de la forge n'est jamais lu comme un check vert ni comme une fusion (BR-199). Deux missions ne fusionnent jamais ensemble dans la même branche cible (BR-198). Aucun agent ne pousse, n'ouvre de pull request ni ne fusionne. Aucun mot d'un constat tu ne paraît dans ce que nunki écrit (BR-167, BR-168, BR-202). Aucun mot qu'un agent a écrit après avoir reçu le détail d'un constat tu n'est publié (BR-341, BR-346).
- **Priorité** : Must (décideur, 2026-12-22, Q2.34, précisée le 2026-12-22 ; Q2.36 a) — la fusion écrit dans la branche cible du projet, et ce qui y entre est publié : irrattrapable. Relâché, une fusion se ferait sans les verdicts, sur un autre commit que le jugé, ou deux fois ; ou une mission resterait non livrée sans que rien ne le dise. Aucune fusion par nunki tant que OD-15 et OD-17 ne sont pas tranchées (périmètre 20) ; OD-5 et OD-8 le sont (décideur, 2026-12-22, Q2.43 a, Q2.47 a).
- **Scénario nominal** :
  1. Un lot est terminé, et la livraison déclarée permet de l'envoyer. Le système le prend en livraison, et l'écrit dans l'état de la mission (BR-190, BR-203).
  2. Le système prend le slot, et fait tous les contrôles d'un push que le décideur ordonne. Il rapatrie le commit jugé du lot, puis rend le slot (BR-17, BR-162, BR-191).
  3. Le système envoie ce commit sous la branche du lot, avec le seul jeton du projet (BR-160, BR-338).
  4. Le système ouvre la pull request du lot, vers la branche du lot précédent, ou vers celle de la fonctionnalité pour le premier. Il la garde dans l'état de la mission (BR-338, BR-340). Si le projet déclare la stack de la forge, il l'y lie (BR-344). Le lot suivant n'attend que les checks déclarés pour les lots (BR-339). Les étapes 1 à 4 se jouent pour chaque lot, de correction compris.
  5. Une fois la mission vérifiée, le système refait ces contrôles, et ouvre vers la base la pull request de la fonctionnalité, qui porte toute la stack (BR-191, BR-340).
  6. La forge joue ses checks sur la tête de cette pull request. Le système attend qu'ils concluent, sans tenir le slot (BR-193, BR-199).
  7. Les checks exigés sont verts. Le système attend son tour de fusion dans la branche cible, puis vérifie que la base n'a pas avancé (BR-198, BR-205).
  8. Le système reprend le slot. Il relit l'état de la mission et chaque pull request de la stack : la mission est toujours vérifiée, rien ne la tient, tous les lots sont partis, et chaque tête est celle que nunki y a mise, ou que la forge a mise à jour (BR-194, BR-195, BR-205, BR-342).
  9. Le système demande à la forge de fusionner la fonctionnalité dans la branche cible, sur ce seul commit, par la méthode que le projet a déclarée (BR-190, BR-194, BR-342).
  10. La forge fusionne. Le système garde dans l'état de la mission le commit fusionné, la branche cible et la date, puis rend le slot (BR-197).
  11. Le système ferme le ticket que nomme le cadre, et les pull requests de lot restées ouvertes (BR-343). Il archive ensuite la mission (UC-24).
- **Extensions** :
  - 1a. Si le projet n'a déclaré aucune livraison, alors rien ne part seul : une fois la mission vérifiée, le décideur ordonne le push (BR-190 ; UC-22).
  - 1b. Si la livraison déclarée s'arrête à la pull request, alors nunki fait les étapes 1 à 5, puis s'arrête. Il n'attend aucun autre check que ceux déclarés pour les lots, et ne renvoie rien : le suivi montre un check rouge ou un conflit, et celui qui fusionne peut renvoyer la mission (BR-190, BR-308 ; UC-21).
  - 1c. Si la mission n'a pas de spécification ou est un prototype, si nunki ne peut pas fusionner dans sa base, ou si la livraison ne nomme pas de méthode de fusion, alors elle s'arrête de même à la pull request de la fonctionnalité (BR-85, BR-190, BR-208 ; décideur, 2026-12-19, Q2.22 a ; 2026-12-22, Q2.45 a, Q2.46 a, Q2.47 a).
  - 1d. Si l'état de la mission ne se lit pas, alors rien ne part, et le système dit qu'il ne le lit pas, jamais « pas démarrée » (BR-123, BR-192).
  - 1e. Si un problème majeur arrête la mission, à quelque étape que ce soit, alors rien n'est poussé ni fusionné tant qu'il dure. Ce qui est poussé le reste (BR-165, BR-181).
  - 1f. Si un constat de sécurité de la mission n'est ni corrigé ni levé, alors aucun lot resté à envoyer ne part avant qu'il le soit. Le lot de correction qu'il a ouvert attend que les contrôles joués ensuite ne le rapportent plus (BR-338).
  - 2a. Si un contrôle refuse l'envoi, et que nunki sait lever ce refus, alors il le lève seul, puis envoie (BR-192).
  - 2b. Si un contrôle refuse l'envoi, et que nunki ne sait pas lever ce refus, alors c'est un problème majeur tout de suite, sans attendre la fin des lots : la mission est rendue à l'arbitre humain, et rien ne part (BR-181, BR-192, BR-339).
  - 2c. Si un verdict ou un avis sur lequel repose la mission ne peut pas être garanti comme celui que son agent a rendu, alors il ne compte pas, et rien n'est fusionné (BR-106, BR-175 ; OD-17).
  - 3a. Si la forge ne répond pas à l'envoi, alors rien n'est lu comme envoyé. Le système redemande, et un envoi déjà fait n'envoie rien de plus. Le lot suivant avance, sauf si le projet déclare des checks pour les lots (BR-165, BR-199, BR-339).
  - 3b. Si la forge refuse le commit, alors aucune pull request n'est ouverte, et c'est un problème majeur (BR-165, BR-192).
  - 3c. Si le lot suivant est terminé avant que celui-ci soit parti, alors il attend : la stack part de bas en haut (BR-338).
  - 4a. Si la livraison s'interrompt entre l'envoi et la pull request, parce que la machine s'endort, que le système s'arrête ou que la forge ne répond plus, alors elle reprend de son état enregistré : rien de plus ne part, et la pull request est ouverte, ou retrouvée (BR-165, BR-196).
  - 4b. Si la forge refuse la pull request, ou ne répond pas, alors le push reste fait. Le système redemande ; un refus qu'il ne sait pas lever est un problème majeur (BR-165, BR-192, BR-199).
  - 4c. Si quelqu'un ferme sans la fusionner une pull request de la stack, à quelque étape que ce soit, alors nunki ne la rouvre pas, et ne livre plus seul cette mission. Les lots continuent ; la mission vérifiée attend l'ordre du décideur, qui est prévenu (BR-196, BR-285 ; UC-16).
  - 4d. Si quelqu'un pousse un commit sur une branche de la stack, ou y fusionne la pull request d'un lot, sans que ce soit le geste de nunki, alors nunki n'écrase rien et ne fusionne rien : c'est un problème majeur (BR-194, BR-307).
  - 4e. Si un check déclaré pour les lots est rouge, alors un lot de correction s'ouvre au-dessus, avant le lot suivant (BR-345). Le codeur peut répondre que la cause n'est pas dans le code : si l'agent arbitre le suit, le check ne retient plus aucun lot (BR-321, BR-348).
  - 4f. Si un check déclaré pour les lots ne démarre pas ou ne conclut pas, ou si la forge se tait pendant qu'un lot attend, alors le système attend jusqu'au plafond ; au-delà, c'est un problème majeur qui nomme le check (BR-199, BR-339).
  - 4g. Si la forge n'offre pas la stack, la refuse ou ne répond pas, alors les pull requests restent telles quelles, la mission continue, et le suivi le dit (BR-344).
  - 5a. Si la pull request de la fonctionnalité est déjà ouverte, parce qu'un lot de correction est venu après elle, alors elle est retrouvée, et son texte est mis à jour (BR-292, BR-293).
  - 6a. Si un check exigé n'a pas encore conclu, alors le système attend, et ne fusionne rien (BR-193).
  - 6b. Si la forge n'exige aucun check sur la branche cible, et que le projet n'en nomme aucun, alors rien n'est fusionné (BR-193).
  - 6c. Si un check exigé est rouge, sur le commit jugé ou sur celui que la forge en a fait avec la base, alors un lot de correction s'ouvre, avec ce check pour cause. La livraison reprend une fois la mission de nouveau vérifiée. La borne des lots de correction atteinte, c'est un problème majeur (BR-200, BR-332, BR-333). Si le check n'est rouge que pour un risque que le décideur a accepté, c'est un problème majeur tout de suite (BR-311 ; décideur, 2026-12-22, Q2.64 a). Si l'agent arbitre suit le codeur, qui dit que la cause n'est pas dans le code, c'en est un aussi, et rien n'est fusionné (BR-348 ; décideur, 2026-12-27, Q2.103 b).
  - 6d. Si la forge ne répond pas, ou qu'un check ne conclut pas, au-delà du plafond d'attente, alors c'est une panne que nunki ne sait pas lever seul : un problème majeur (BR-181, BR-199).
  - 6e. Si la machine s'endort, ou que le moteur de conteneurs s'arrête, pendant l'attente, alors la livraison reprend de son état enregistré au retour, sans rien envoyer deux fois (BR-89, BR-196).
  - 6f. Si un humain tranche, retire une décision (BR-227), retient ou recadre la mission pendant l'attente, alors sa décision s'écrit, et le système n'en efface rien. Il ne fusionne pas une mission qui n'est plus vérifiée, ou qu'une retenue tient (BR-140, BR-195). La retenue levée, la livraison reprend à son étape enregistrée (BR-196).
  - 6g. Si le décideur ordonne de pousser la mission pendant sa livraison, alors son push est refusé, et nomme la livraison en cours. Pour reprendre la main, il retient la mission ; s'il la pousse alors lui-même, la livraison par nunki est finie, et la fusion est à lui (BR-203, BR-285 ; UC-17).
  - 7a. Si une autre mission du projet fusionne dans la même branche cible, alors celle-ci attend son tour (BR-198).
  - 7b. Si la base a avancé sans conflit, alors le système demande à la forge de mettre la branche à jour, sans rebase. Il garde son tour, attend les checks exigés sur ce nouveau commit, puis reprend à l'étape 8 (BR-198, BR-205 ; décideur, 2026-12-22, Q2.43 a).
  - 7c. Si la base a avancé avec un conflit, alors la mission quitte son tour, et un lot de correction s'ouvre, qui commence par intégrer cette base. Tout est vérifié de nouveau, puis la livraison reprend (BR-206, BR-332).
  - 7d. Si la base avance encore à chaque mise à jour, au-delà de la borne, alors c'est un problème majeur (BR-205, BR-180).
  - 8a. Si la tête de la pull request de la fonctionnalité n'est ni le commit jugé, ni ce commit plus la base et rien d'autre, alors rien n'est fusionné : c'est un problème majeur (BR-180, BR-194, BR-205).
  - 8b. Si la mission n'est plus vérifiée, si une retenue ou un problème majeur la tient, ou si un lot n'est pas parti, alors rien n'est fusionné (BR-195, BR-342).
  - 8c. Si la fonctionnalité a déjà été fusionnée par quelqu'un d'autre, alors le système garde le commit fusionné, et ne fusionne rien (BR-196, BR-197).
  - 9a. Si la forge refuse la fusion pour une raison qu'aucun lot de correction ne lève, comme une protection qui exige l'accord d'un humain, alors c'est un problème majeur. Les pull requests restent ouvertes, et rien n'est fusionné (BR-201).
  - 9b. Si la demande de fusion s'interrompt, ou que la forge n'y répond pas, alors le système demande d'abord à la forge où elle en est : fusionnée, il le garde ; sinon, il reprend à l'étape 8. La base porte toute la fonctionnalité, ou rien d'elle (BR-196, BR-342).
  - 10a. Si l'écriture du commit fusionné s'interrompt, alors la reprise le relit sur la forge, puis l'écrit (BR-196, BR-197).
  - 11a. Si le ticket ou une pull request de lot ne se ferme pas, alors la fusion reste faite, et le suivi dit ce qui reste ouvert. Ce n'est pas un problème majeur (BR-343).

Source : périmètre 20 (décideur, 2026-11-29, Q1.28 a, Q1.31 a, Q1.34 a) ; C-10, C-11, C-18, C-19. Décideur, 2026-12-21, Q2.34, précisée le 2026-12-22 (le décideur n'intervient qu'au cadrage et sur un problème majeur ; chaque décision est écrite dans la pull request ; UC-23 passe *Must*) ; décideur, 2026-12-22, Q2.36 a (« nunki pousse, ouvre la pull request et fusionne seul. Il ne t'appelle que sur un problème majeur ») et Q2.37 a (les quatre cas d'un problème majeur). La fusion par nunki s'écarte de SRC-1 § 3.1 (« le merge est humain ») et § 3.3, point 5, par Q2.36 a. SRC-1 § 4.2 (« Qui pousse, en une phrase »), § 4.4, porte 2 (la branche n'est « jamais rebasée par un agent »). *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : les niveaux de livraison, les branches où nunki fusionne, la méthode de fusion, les checks requis quand le projet tient ses protections à la main, la file de fusion et la mise à jour de la branche par la forge (SRC-2 « En bref » 5, 6 et 9, « Nouveau dans ce brouillon » 1, 2 et 5, § 4.1, § 4.3, § 4.5, § 4.7) ; liste C du périmètre (la manière de livrer). OD-15, OD-17. Décideur, 2026-12-22, Q2.41 c, Q2.49 b, Q2.50 a et Q2.65 a (OD-14, tranchée), Q2.43 a (OD-5), Q2.44 a (OD-1), Q2.45 a, Q2.46 a, Q2.47 a (OD-8). *Proposition IA* : la reprise par l'état enregistré, l'attente des checks sans tenir le slot, le check rouge renvoyé au codeur en volet, et la fusion que la forge refuse tenue pour un problème majeur. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-20 : le retrait d'une décision pendant la livraison. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après UC-24 : l'archivage que nunki fait seul. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : la livraison qui ne reprend pas, et l'arrêt à la pull request. *Révisé le 2026-12-22* (décideur, Q2.54 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : le texte d'une pull request déjà ouverte. *Révisé le 2026-12-22* (décideur, Q2.66, Q2.75, Q2.76) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : ce que nunki tait, et le câblage attaqué. *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot P (2026-12-22), d’après la seconde relecture critique : la lecture au-delà d'une limite, son plafond, et la suite d'un détail trouvé alors. *Révisé le 2026-12-23* (décideur, 2026-12-22, Q2.85 a, Q2.90 a, Q2.91, Q2.93 c, et 2026-12-23, Q2.95) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la livraison lot par lot, puis la fonctionnalité ; OD-57. *Révisé le 2026-12-27* (décideur, OD-58 b, Q2.99 a, Q2.100) ; *Proposition IA* de l'analyste métier, lot R (2026-12-27) : les checks des lots, les mots publiés, et la stack de la forge.

### UC-24 — Clore une mission

- **Statut** : Validé
- **Acteur principal** : Décideur (SH-1)
- **Objectif** : Clore une mission finie, ou abandonnée avec sa raison, en gardant le compte rendu de ce qui a été fait et en libérant son slot.
- **Objectifs métier** : BO-1, BO-4
- **Préconditions** : La mission est finie : fusionnée, abandonnée, ou livrée jusqu'où sa livraison déclarée allait. Pour une mission abandonnée, l'humain qui l'abandonne est nommé et donne sa raison. Une mission jamais démarrée s'archive aussi (BR-265).
- **Garanties en cas de succès** : La mission est archivée. Son dossier est rangé, et reste lisible. Son slot est détruit (BR-49). Son identifiant est libre (BR-63). Rien n'a été perdu sans avoir été montré.
- **Garanties minimales** : Une clôture refusée ne change rien : ni le dossier, ni le slot. Une clôture interrompue se rejoue (BR-269). Un abandon n'efface rien de ce qui est publié (BR-267).
- **Priorité** : Should (décideur, 2026-12-15, Q2.6) — relâché, une mission que personne ne peut clore garde son slot : coûteux, mais visible.
- **Scénario nominal** :
  1. La fonctionnalité est fusionnée, par nunki ou par un humain sur la forge.
  2. Le système lit la fusion sur la forge, et garde le commit fusionné (BR-197).
  3. Le système ferme le ticket que nomme le cadre, et les pull requests de lot restées ouvertes (BR-343).
  4. Le système vérifie que le slot ne porte plus rien à perdre (BR-13, BR-55).
  5. Le système range le dossier de la mission, avec tout son compte rendu (BR-270).
  6. Le système détruit le slot, et rend ce qu'il occupait sur la machine (UC-2).
  7. Le système écrit la clôture au journal du projet. Le décideur n'a fait aucun geste (BR-268).
- **Extensions** :
  - 1a. Si le décideur abandonne la mission avant sa fusion, alors il donne sa raison. Le système arrête ce qui tourne, et tient la mission pour abandonnée (BR-266). Le décideur l'archive ensuite.
  - 1b. Si des lots de la mission abandonnée sont partis, alors leurs branches et leurs pull requests restent, et le système les nomme. Les fermer se fait sur la forge, le ticket aussi (BR-267).
  - 1c. Si la mission n'a jamais démarré, alors l'archiver suffit, sans raison : elle n'a ni slot, ni branche, et son dossier est rangé (BR-265).
  - 1d. Si la livraison déclarée s'arrête avant la fusion, alors la mission attend. Le système demande à la forge où elle en est, qui que ce soit qui ait ouvert la pull request (BR-287), et l'archive quand il lit la fusion ; le décideur peut l'archiver plus tôt (BR-265).
  - 1e. Si la mission avance, est rendue sur un problème majeur, ou est retenue, alors l'archiver est refusé. Il faut d'abord la finir ou l'abandonner (BR-265).
  - 1f. Si l'état de la mission ne se lit pas, alors l'abandonner et l'archiver sont refusés. Le système montre au décideur ce qui serait perdu. Le décideur met cet état de côté, puis la mission s'abandonne et s'archive ; l'état abîmé reste dans son compte rendu (BR-295, BR-270 ; décideur, 2026-12-22, Q2.60 a).
  - 2a. Si la forge ne répond pas, alors le système redemande, et n'archive rien (BR-199, BR-309).
  - 3a. Si la forge refuse de fermer le ticket ou une pull request, alors la clôture continue, et le compte rendu dit ce qui reste ouvert (BR-343).
  - 4a. Si le slot porte des commits non rapatriés ou du travail non commité, alors le système n'archive pas seul. Il montre la perte, et le décideur l'archive en forçant (BR-228, BR-268).
  - 6a. Si la destruction du slot est refusée, alors l'archivage l'est aussi, et rien ne bouge (BR-269).
  - 6b. Si le système est interrompu, alors rejouer la clôture finit ce qui reste (BR-269).

Source : SRC-1 § 4.2 (« Le verbe s'appelle `verify`, pas `close` », « `end` », « Ce que les listes disent ») ; périmètre 7. *Rédigé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22). Q2.7 a pour le slot détruit à l'archivage. Que nunki archive seul une mission fusionnée n'a pas de source : accepté le 2026-12-27 (décideur, Q2.102). *Révisé le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : la mission jamais démarrée, et la fusion lue pour toute mission poussée. *Révisé le 2026-12-22* (décideur, Q2.60 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la mission dont l'état ne se lit pas. *Révisé le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : le ticket, et les pull requests des lots.

### Règles métier

Les règles de UC-22, de UC-23 et de UC-24. BR-265 à BR-270 sont propres à UC-24, qui applique aussi BR-13, BR-17, BR-49, BR-50, BR-55, BR-63, BR-124, BR-139, BR-197, BR-199 et BR-228. UC-22 applique aussi BR-17, BR-36, BR-66, BR-85, BR-107, BR-114, BR-115, BR-123, BR-323 et BR-328, et BR-140, BR-149 et BR-185, écrites avec UC-18. UC-23 applique aussi BR-17, BR-36, BR-66, BR-85, BR-89, BR-106, BR-123, BR-140, BR-149, BR-175, BR-180, BR-181, BR-187, BR-189, BR-227, BR-304, BR-305, BR-328, BR-332 et BR-333, écrites avec d'autres cas. BR-208 sert aussi UC-6 et UC-25. BR-285 sert UC-21, UC-22 et UC-23 ; BR-287 et BR-307 servent UC-24, et aussi UC-15 et UC-22 ; BR-308 sert UC-15, UC-21, UC-22 et UC-23 ; BR-309 sert UC-15 et UC-24. BR-338, BR-340, BR-341, BR-344 et BR-346 servent UC-22 et UC-23 ; BR-339, BR-340, BR-341, BR-345 et BR-346 servent aussi UC-14 ; BR-344 sert aussi UC-6 ; BR-343 sert UC-23 et UC-24.

### BR-157 — Une mission ne part vers la forge que sur un ordre du décideur, donné sur le moment ou d'avance

- **Statut** : Validé
- **Règle** : Le système ne doit envoyer une mission à la forge que sur l'ordre explicite du décideur, ou par la livraison qu'il a déclarée d'avance (UC-23).
- **Critère de conformité** : l'ordre explicite est un argument donné avec le geste, jamais un dialogue. Un seul ordre vaut pour toute la stack d'une mission vérifiée : chaque lot, la fonctionnalité, et leurs pull requests. La session HQ pousse sur l'ordre du décideur, et ce geste compte comme une intervention (Q2.5 a). La livraison déclarée d'avance est un ordre que le décideur donne une fois, pour le projet : nunki livre seul jusqu'où elle le permet, chaque lot dès qu'il est terminé (C-10 ; BR-190, BR-338). Aucun agent ne pousse, n'ouvre de pull request ni ne fusionne, jamais. Rien n'est envoyé vers la base avant la fusion de la fonctionnalité (BR-342). Un push que le décideur ordonne ne fusionne rien : la fusion de cette mission reste à lui, même si nunki avait commencé à la livrer (BR-285). Mettre à jour les parts de nunki dans une pull request ouverte, après le retrait d'une décision, n'est pas un envoi (BR-292). Seul le décideur ordonne un push, et le système le reconnaît à son nom déclaré (BR-289) ; l'arbitre humain, quand c'est un autre, ne le peut pas.
- **Exemples** :
  - BR-157.E1 (nominal) — Étant donné « m1 » vérifiée, de deux lots, quand le décideur ordonne de la pousser par l'argument explicite, alors les deux lots et la fonctionnalité partent, chacun avec sa pull request.
  - BR-157.E2 (échec) — Étant donné « m1 » vérifiée, quand le push est demandé sans l'argument explicite, alors le système refuse, et rien n'est envoyé.
  - BR-157.E3 (limite) — Étant donné « m1 » poussée sur l'ordre du décideur, ses pull requests ouvertes, quand le push se termine, alors rien n'est fusionné : la fusion reste au décideur.
  - BR-157.E4 (nominal) — Étant donné un projet dont la livraison déclarée va jusqu'à la fusion, quand « L1 » de « m1 » est terminé, alors nunki l'envoie seul, sans ordre du décideur sur le moment (UC-23).
- **Source** : SRC-1 § 3.1 (« Le push n'a lieu qu'après validation humaine, et le merge est humain »), § 3.3, point 5 (« ne pousse que par `nunki push`, sur l'ordre explicite de l'humain »), § 4.2 (ligne `nunki push` : « après validation humaine explicite (un argument, pas un dialogue) » ; « Le même `--yes` couvre le push et l'ouverture » ; « Qui pousse, en une phrase » : « aucun agent ne pousse jamais. Il n'y a pas de push intermédiaire vers `dev` »). C-10 ; BO-4. Décideur, 2026-12-15, Q2.5 a. *Révisée le 2026-12-22* (décideur, Q2.36 a) : la livraison déclarée d'avance est un ordre du décideur, et nunki pousse, ouvre la pull request et fusionne seul (UC-23) ; la règle s'écarte ainsi de SRC-1 § 3.1 (« le merge est humain ») et § 3.3, point 5. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : la mission que nunki livrait, et qui ordonne le push. *Révisée le 2026-12-22* (décideur, Q2.54 a, Q2.62 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la mise à jour du texte publié, et le nom déclaré du décideur. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : un ordre pour toute la stack.
- **Justification** : c'est le geste qui publie le code de la mission sur la forge. Il part toujours d'un ordre du décideur, donné sur le moment ou réglé d'avance (C-10).
- **Priorité** : Must — relâchée, une branche partirait sans que le décideur l'ait ordonné, sur le moment ou d'avance : irrattrapable une fois publiée.
- **Cas d'utilisation** : UC-22, UC-23

### BR-158 — Rien ne se pousse en rouge

- **Statut** : Validé
- **Règle** : Si un verdict dû manque, ou ne tient pas sur le commit poussé, alors le système doit refuser de le pousser.
- **Critère de conformité** : un lot ne part que terminé (BR-328), et la fonctionnalité que vérifiée (BR-90) ; sinon, le refus nomme l'étape ou le verdict qui manque. Pour un lot, les portes, la code review et la sécurité ont conclu sur son commit de tête. Le verdict de l'agent security tient encore si seuls des tests l'ont suivi, et ces commits sont nommés non attaqués (BR-107) ; si du code à attaquer a changé, un contrôle est dû (BR-204). Pour la fonctionnalité, l'agent QA et le contrôle complet ont conclu sur le commit vérifié (BR-331, BR-335). Des constats ne passent que levés, et leur levée tient sur ce commit (BR-347). Un verdict sur un commit que la branche ne contient pas est refusé. Une étape que la forme n'appelle pas n'est pas due (BR-111, BR-323). Aucun forçage ne passe outre.
- **Exemples** :
  - BR-158.E1 (nominal) — Étant donné « m1 » vérifiée sur « f1 », ses lots terminés, chaque verdict sur le commit qu'il a jugé, quand le décideur ordonne de la pousser, alors les verdicts tiennent, et le push continue.
  - BR-158.E2 (échec) — Étant donné « m1 » dont le contrôle complet a conclu sur « f1 », avec le haut de la stack sur « f2 », quand le décideur ordonne de la pousser, alors le push est refusé, et nomme le verdict de l'agent security.
  - BR-158.E3 (échec) — Étant donné « m1 » arrêtée sur des constats, quand le décideur ordonne de la pousser, alors le push est refusé, et nomme l'étape de « m1 ».
  - BR-158.E4 (limite) — Étant donné « L1 », dont le contrôle de sécurité ne rapporte rien sur « c2 », avec le commit de tête « c3 », qui ne touche que des tests, quand « L1 » part, alors le verdict tient, et « c3 » est nommé non attaqué.
  - BR-158.E5 (échec) — Étant donné « L1 », dont le contrôle de sécurité a conclu sur « c2 », avec le commit de tête « c3 », qui change du code de production, quand nunki en vient à l'envoyer, alors rien ne part, et le refus nomme le contrôle dû.
- **Source** : SRC-1 § 4.2 (ligne `nunki push` : il « refuse sans `INTEGRATED` et `CLEAR` sur le dernier commit et le verdict du codeur sur son ancêtre »), § 4.5 (« Un verdict vaut pour un `HEAD` » ; « Rien ne se pousse en rouge. Il n'existe pas de drapeau pour passer outre » ; « `push`, tours épuisés » ; « Un `prototype` ne joue aucun tour, et `push` ne lui demande aucun verdict de sécurité »). *Révisée le 2026-12-22* (décideur, Q2.36 a) : la règle vaut aussi pour la livraison par nunki (UC-23, BR-191). *Révisée aussi* par Q2.41 c (décideur, 2026-12-22) : le tour de plus ; par Q2.50 a : le tour d'une fusion de la base. *Révisée aussi* par Q2.65 a (décideur, 2026-12-22) : aucun code de production non attaqué ne part. *Révisée le 2026-12-22* (décideur, Q2.76) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : le câblage qui n'est pas un test. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : un lot terminé, puis la fonctionnalité vérifiée ; plus de tours. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la relecture critique (point 5) : la levée suit BR-347.
- **Justification** : ce qui part est ce qui a été vérifié (BR-90). Un verdict sur un autre code ne dit rien du code livré.
- **Priorité** : Must — relâchée, une branche partirait sur un verdict rouge, ou sur un verdict qui porte sur un autre code.
- **Cas d'utilisation** : UC-22, UC-23

### BR-159 — Le push rejoue la mesure de mutation sur ce qu'il pousse

- **Statut** : Validé
- **Règle** : Si la mesure de mutation ne porte pas sur le commit poussé, alors le système doit refuser de pousser la mission.
- **Critère de conformité** : la mesure d'un lot est sa contre-épreuve, et celle de la fonctionnalité la contre-épreuve du haut de la stack ; la campagne y répond quand rien n'a bougé depuis. Une campagne incomplète n'y répond jamais (BR-112). Le refus nomme le geste qui lance une mesure. Chaque test qu'une issue nomme est cherché dans le commit poussé : un test absent refuse le push. Un prototype ne doit aucune mesure, et nunki ne le fusionne pas (BR-190). Quand la forge a mis la branche à jour avec sa base, la mesure reste celle du commit jugé (BR-205).
- **Exemples** :
  - BR-159.E1 (nominal) — Étant donné « m1 » dont la contre-épreuve a mesuré le commit de tête « c3 », quand le décideur ordonne de la pousser, alors la mesure tient.
  - BR-159.E2 (échec) — Étant donné « m1 » dont la dernière mesure porte sur « c2 », avec le commit de tête « c3 », quand le décideur ordonne de la pousser, alors le push est refusé, et nomme le geste qui lance une mesure.
  - BR-159.E3 (échec) — Étant donné « m1 » dont une issue nomme le test « reads_an_empty_entry », absent du commit poussé, quand le décideur ordonne de la pousser, alors le push est refusé.
  - BR-159.E4 (limite) — Étant donné « m1 » dont la seule campagne sur « c3 » est incomplète, quand le décideur ordonne de la pousser, alors le push est refusé.
- **Source** : SRC-1 § 4.5 (« `nunki push` rejoue la porte 7 sur ce qu'il pousse. Il refuse sans mesure sur le `HEAD` — la contre-épreuve, ou la campagne quand rien n'a bougé depuis » ; « Il cherche chaque test nommé dans l'arbre du commit qu'il pousse »), § 4.4 (une campagne incomplète « ne répond jamais à `nunki push` »). *Révisée le 2026-12-22* (décideur, Q2.36 a) : la règle vaut aussi pour la livraison par nunki (UC-23, BR-191). *Révisée aussi* par Q2.43 a et Q2.47 a (décideur, 2026-12-22). *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : une mesure par lot, puis une pour la fonctionnalité.
- **Justification** : une mesure faite sur un autre commit ne dit rien des tests du code livré.
- **Priorité** : Must — relâchée, une branche partirait avec des tests que personne n'a mesurés.
- **Cas d'utilisation** : UC-22, UC-23

### BR-160 — Le jeton du projet est le seul credential du push

- **Statut** : Validé
- **Règle** : Le système ne doit parler à la forge qu'avec le jeton du projet.
- **Critère de conformité** : un jeton par projet, limité à son dépôt (C-19). Les credentials personnels de l'humain ne servent jamais, pas même pour envoyer le commit ; une clé personnelle d'accès au dépôt distant en est un. Le push ne lit rien de la configuration de l'humain. Le jeton ne paraît jamais sur une ligne de commande, dans une adresse, un fichier ou une configuration. Aucune redirection n'est suivie. L'ancien jeton commun à tous les projets n'est plus lu, même en repli. Aucun conteneur ne monte le home du projet ni le jeton.
- **Exemples** :
  - BR-160.E1 (nominal) — Étant donné le jeton du projet en place, et un humain dont la machine porte ses propres accès à la forge, quand le décideur pousse « m1 », alors seul le jeton du projet sert.
  - BR-160.E2 (échec) — Étant donné un projet sans jeton, et un humain dont la machine porte ses propres accès à la forge, quand le décideur pousse « m1 », alors le push est refusé, et les accès de l'humain ne servent pas en repli.
  - BR-160.E3 (limite) — Étant donné un dépôt distant que le projet nomme par une adresse qui passe par une clé personnelle, quand le décideur pousse « m1 », alors le commit part avec le jeton du projet, jamais avec la clé.
- **Source** : SRC-1 § 4.2 (ligne `nunki push` : « le jeton du projet, et lui seul » ; « Les credentials personnels de l'humain ne servent jamais, pas même au `git push` » ; la remote, « quelle que soit sa forme (une remote SSH aussi : une clé SSH est un credential personnel) » ; le jeton, « jamais sur une ligne de commande, dans une URL, un fichier ou une configuration » ; « L'ancien fichier `~/.nunki/forge-token`, commun à tous les projets, n'est plus lu, même en repli » ; « Aucun conteneur ne monte le home du projet ni ce fichier »). C-19. *Révisée le 2026-12-22* (décideur, Q2.36 a) : la règle vaut aussi pour la livraison par nunki (UC-23, BR-191).
- **Justification** : un jeton limité au dépôt du projet borne ce qu'un push peut toucher. Un credential personnel ouvre tous les dépôts de l'humain.
- **Priorité** : Must — relâchée, un push pourrait atteindre d'autres dépôts de l'humain que celui du projet : irrattrapable.
- **Cas d'utilisation** : UC-22, UC-23

### BR-161 — Sans jeton du projet valide, rien ne part

- **Statut** : Validé
- **Règle** : Si le jeton du projet manque, ou que d'autres que son propriétaire peuvent le lire, alors le système doit refuser de pousser avant de rapatrier quoi que ce soit.
- **Critère de conformité** : rien n'est rapatrié, rien n'est envoyé, aucune pull request n'est ouverte. Le droit d'accès est lu sur le fichier que la lecture lirait, avant d'en lire un octet. Un droit d'accès qu'on ne peut lire est refusé pour sa propre raison, jamais lu comme permis. Le refus dit le chemin du jeton et comment le corriger. Le contrôle rend la même ligne rouge, avec le même message (BR-36).
- **Exemples** :
  - BR-161.E1 (nominal) — Étant donné le jeton du projet que seul son propriétaire peut lire, quand le décideur pousse « m1 », alors le jeton est accepté.
  - BR-161.E2 (échec) — Étant donné un projet sans jeton, quand le décideur pousse « m1 », alors le push est refusé, rien n'est rapatrié du slot, et le refus dit le chemin attendu.
  - BR-161.E3 (échec) — Étant donné un jeton que le groupe peut lire, quand le décideur pousse « m1 », alors le push est refusé avant tout rapatriement, et le refus dit comment corriger le droit d'accès.
  - BR-161.E4 (limite) — Étant donné un jeton dont le droit d'accès ne se lit pas, quand le décideur pousse « m1 », alors le push est refusé pour cette raison-là.
- **Source** : SRC-1 § 4.2 (ligne `nunki push` : « Ce jeton est un prérequis : sans lui, `nunki push` refuse avant de rapatrier quoi que ce soit du slot » ; « Un fichier de jeton que d'autres peuvent lire est refusé » ; « Un mode illisible est refusé pour sa propre raison, jamais lu comme permis » ; « Le refus tombe au même point que l'absence de jeton »). *Révisée le 2026-12-22* (décideur, Q2.36 a) : la règle vaut aussi pour la livraison par nunki (UC-23, BR-191).
- **Justification** : un jeton que d'autres lisent n'est plus le jeton du seul décideur. Refuser avant de rapatrier évite un push à moitié fait.
- **Priorité** : Must — relâchée, un jeton exposé enverrait du code sur la forge au nom du projet.
- **Cas d'utilisation** : UC-22, UC-23

### BR-162 — Ne part que le commit jugé

- **Statut** : Validé
- **Règle** : Le système ne doit envoyer à la forge que le commit que les portes et les verdicts de la mission ont jugé.
- **Critère de conformité** : chaque commit jugé part par son identifiant. Du slot, seules les branches de la mission sont rapatriées, sans aucune étiquette. Le système refuse quand une branche du slot n'est pas au commit jugé : rien n'est rapatrié. Il vérifie de nouveau la branche côté dépôt du projet après le rapatriement : si elle n'est pas au commit jugé, rien n'est envoyé. Un rapatriement ou un envoi qui ne serait pas une simple avance est refusé, jamais forcé : ce qui est parti n'est jamais réécrit, et une correction s'ajoute au-dessus. La branche de la fonctionnalité part d'abord à son commit de départ, qui vient de la base et n'apporte aucun code (BR-338).
- **Exemples** :
  - BR-162.E1 (nominal) — Étant donné « m1 » jugée sur « c3 », et la branche du slot sur « c3 », quand le décideur pousse « m1 », alors seul « c3 » est rapatrié, puis envoyé.
  - BR-162.E2 (échec) — Étant donné « m1 » jugée sur « c3 », et la branche du slot sur « c4 », quand le décideur pousse « m1 », alors le push est refusé, rien n'est rapatrié, et le refus nomme « c3 » et « c4 ».
  - BR-162.E3 (échec) — Étant donné la branche de « m1 », côté dépôt du projet, qui n'est pas « c3 » après le rapatriement, quand le push continue, alors rien n'est envoyé.
- **Source** : SRC-1 § 4.2 (« Ce qui sort du slot est ce qui a été jugé » : « `mission fetch` et `nunki push` ne rapportent et ne publient que le commit que les portes et les verdicts ont jugé, par son id ; ils refusent quand la branche du slot n'est pas ce commit, et `push` vérifie de nouveau la pointe côté projet avant de pousser » ; « `--no-tags` »). Le refus d'une avance qui n'est pas simple : *Proposition IA*, tirée de l'existant (`src/push.rs`, `fetch_judged`). *Révisée le 2026-12-22* (décideur, Q2.36 a) : la règle vaut aussi pour la livraison par nunki (UC-23, BR-191). *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : les branches de la stack ; décideur, 2026-12-27, Q2.98 a (C-11).
- **Justification** : un commit venu après le jugement n'a été vu par aucune porte ni aucun agent.
- **Priorité** : Must — relâchée, un code que personne n'a jugé partirait vers la forge.
- **Cas d'utilisation** : UC-22, UC-23

### BR-163 — Un dépôt distant hors de la forge du projet est refusé

- **Statut** : Validé
- **Règle** : Si le dépôt distant du projet n'est pas sur la forge du projet, alors le système doit refuser de pousser avant tout rapatriement.
- **Critère de conformité** : le dépôt distant est reconnu quelle que soit la forme de son adresse. Un dépôt ailleurs est dit ailleurs, jamais deviné. Ce qui est propre à une forge reste dans ce qui lui parle, et rien au-dessus ne le connaît (C-18).
- **Exemples** :
  - BR-163.E1 (nominal) — Étant donné un dépôt distant sur la forge du projet, quand le décideur pousse « m1 », alors le dépôt distant est accepté.
  - BR-163.E2 (échec) — Étant donné un dépôt distant sur une autre forge, quand le décideur pousse « m1 », alors le push est refusé avant tout rapatriement, et le refus dit où est ce dépôt.
- **Source** : SRC-1 § 4.2 (ligne `nunki push` : « Une remote hors GitHub est refusée avant tout rapatriement » ; « une remote ailleurs est dite ailleurs, jamais devinée » ; « Un adaptateur par forge »). C-18. *Révisée le 2026-12-22* (décideur, Q2.36 a) : la règle vaut aussi pour la livraison par nunki (UC-23, BR-191).
- **Justification** : le jeton du projet ne vaut que pour la forge du projet. Une adresse devinée enverrait le code ailleurs.
- **Priorité** : Must — relâchée, le code partirait vers un dépôt que le décideur n'a pas choisi : irrattrapable.
- **Cas d'utilisation** : UC-22, UC-23

### BR-164 — Un texte de pull request trop long est refusé avant que rien ne parte

- **Statut** : Validé
- **Règle** : Le système ne doit jamais envoyer un corps de pull request plus long que la plus longue description que la forge accepte.
- **Critère de conformité** : le corps est le texte, la note des écarts, la note des décisions (BR-202) et la section de sécurité, mesurés ensemble. La limite est celle que la forge donne, en octets : 65 536 pour la forge d'aujourd'hui. Un corps à la limite exacte est envoyé. Le système mesure quand le codeur dit le lot fini, puis avant l'envoi. Trop long à la fin du lot, le texte rend la porte du livrable rouge (BR-340) : le refus dit la longueur, la limite, ce que nunki ajoute, et de combien raccourcir. Devenu trop long ensuite, par les notes de nunki, il est remplacé par le modèle fixe de BR-341, sans la phrase sur la correction si aucun constat n'a été renvoyé. Si ces notes dépassent la limite à elles seules, elles disent leur nombre, et que la suite est au compte rendu.
- **Exemples** :
  - BR-164.E1 (nominal) — Étant donné un corps de 40 000 octets, quand « L1 » part, alors la longueur passe.
  - BR-164.E2 (limite) — Étant donné un corps de 65 536 octets, à la limite exacte, quand « L1 » part, alors le corps est envoyé.
  - BR-164.E3 (échec) — Étant donné un corps de 65 537 octets, quand le codeur dit « L1 » fini, alors la porte du livrable est rouge, et dit de le raccourcir d'un octet.
- **Source** : SRC-1 § 4.2 (ligne `nunki push` : « chaque adaptateur dit la plus longue description que sa forge accepte, en octets UTF-8 (65 536 pour GitHub […]) » ; « Plus long, il est refusé : rien n'est poussé, aucune pull request n'est ouverte » ; « Un corps à la limite exacte est envoyé »). C-18. *Révisée le 2026-12-22* (décideur, Q2.34, précisée le 2026-12-22 ; Q2.36 a) : le corps porte aussi la note des décisions (BR-202), et la règle vaut pour la livraison par nunki (UC-23, BR-191). *Révisée le 2026-12-22* (décideur, Q2.54 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la mise à jour d'une pull request déjà ouverte. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la mesure se fait avant la fin du lot, puisqu'un lot terminé ne se rouvre pas.
- **Justification** : un corps refusé après le push laisserait une branche publiée sans sa pull request, et personne ne pourrait plus la raccourcir.
- **Priorité** : Should — relâchée, la forge refuserait la pull request après le push ; le push resterait fait, et la pull request s'ouvrirait à la main : coûteux, mais visible.
- **Cas d'utilisation** : UC-22, UC-23

### BR-165 — Un push fait reste fait

- **Statut** : Validé
- **Règle** : Si l'ouverture de la pull request échoue après l'envoi du commit, alors le système doit dire le push fait, et rendre l'adresse où ouvrir la pull request, avec la raison.
- **Critère de conformité** : le push n'est jamais rapporté rouge pour sa pull request. Une forge qui ne répond pas à l'ouverture compte comme un refus. Une pull request déjà ouverte pour la branche, au push qui suit un lot de correction, est retrouvée, et ce n'est pas un échec. Son texte est alors mis à jour (BR-292) ; que cette mise à jour échoue ne rend pas le push rouge, et la réponse le dit. Un envoi que la forge refuse est un échec qui le dit : aucune pull request n'est ouverte pour lui, et rien de ce qui se pose dessus ne part. Rejouer un push interrompu n'envoie rien de plus que ce qui manque, et ouvre ou retrouve chaque pull request.
- **Exemples** :
  - BR-165.E1 (nominal) — Étant donné « m1 » envoyée à la forge, quand la forge refuse sa pull request, alors le système dit le push fait, et rend l'adresse où l'ouvrir, avec la raison du refus.
  - BR-165.E2 (limite) — Étant donné la pull request de la fonctionnalité de « m1 » déjà ouverte, quand le décideur pousse « m1 » après un lot de correction, alors elle est retrouvée, et ce n'est pas un échec.
  - BR-165.E3 (échec) — Étant donné la forge qui refuse le commit de « L1 », quand le décideur pousse « m1 », alors le push échoue, le dit, aucune pull request n'est ouverte pour « L1 », et « L2 » ne part pas.
  - BR-165.E4 (limite) — Étant donné le push de « m1 » interrompu après l'envoi, avant la pull request, quand le décideur le relance, alors rien de plus n'est envoyé, et la pull request est ouverte.
- **Source** : SRC-1 § 4.2 (ligne `nunki push` : « Un push que la forge refuse est un échec qui le dit, et aucune pull request n'est ouverte » ; « une pull request déjà ouverte pour la branche — second push après un volet — est retrouvée, pas signalée en échec » ; « Si la forge refuse la pull request, le push reste fait et `nunki` rend l'adresse exacte à ouvrir avec la raison : un push rapporté rouge serait relancé, et le second `git push` ne ferait rien qu'effacer la trace du premier »). La forge qui ne répond pas à l'ouverture, traitée comme un refus : *Proposition IA*, tirée de l'existant (`src/push.rs`, `open_pull_request`). *Révisée le 2026-12-22* (décideur, Q2.36 a) : la règle vaut aussi pour la livraison par nunki (UC-23, BR-191). *Révisée le 2026-12-22* (décideur, Q2.54 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : le texte d'une pull request retrouvée. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la stack.
- **Justification** : un push rapporté rouge serait relancé, et le second envoi ne ferait qu'effacer la trace du premier (SRC-1 § 4.2).
- **Priorité** : Must — relâchée, le décideur croirait la branche non publiée alors qu'elle l'est, et la trace du premier push se perdrait.
- **Cas d'utilisation** : UC-22, UC-23

### BR-166 — Sans texte de pull request, la branche part seule

- **Statut** : Remplacé par BR-340 (2026-12-23, *Proposition IA* de l'analyste métier, lot Q, d'après Q2.93 c et Q2.95 : un lot n'est pas fini sans le texte de sa pull request, donc aucune branche ne part seule)
- **Règle** : Si le texte de la pull request de la mission manque ou est vide, alors, sur un push que le décideur ordonne, le système doit envoyer la branche sans ouvrir de pull request.
- **Critère de conformité** : le système dit qu'aucune pull request n'est ouverte, et rend l'adresse où l'ouvrir à la main. La première ligne du texte qui dit quelque chose est le titre, sauf quand nunki ne publie que ce qu'il écrit : le titre est alors de lui (BR-207). Une pull request ouverte à la main l'est depuis le texte tel qu'il est, sans la section que nunki aurait écrite. Si une pull request est déjà ouverte, son texte n'est pas vidé (BR-292). Dans une livraison par nunki, la branche ne part pas seule : c'est un refus, que nunki lève (BR-191, BR-192).
- **Exemples** :
  - BR-166.E1 (nominal) — Étant donné le texte de la pull request de « m1 », avec un titre, quand le décideur pousse « m1 », alors la pull request s'ouvre avec ce titre.
  - BR-166.E2 (limite) — Étant donné le texte de la pull request de « m1 » vide, quand le décideur pousse « m1 », alors la branche part, aucune pull request n'est ouverte, et le système le dit, avec l'adresse où l'ouvrir.
- **Source** : SRC-1 § 4.2 (ligne `nunki push` : « la première ligne qui dit quelque chose est le titre » ; « sans `PR.md`, ou vide, la branche est poussée et aucune pull request n'est ouverte »), § 4.5 (« Sans `PR.md`, ou vide, il n'y a pas de pull request » ; « Une pull request ouverte à la main l'est depuis `PR.md` tel qu'il est, sans la section que `nunki` aurait écrite »). *Révisée le 2026-12-22* (décideur, Q2.36 a) : la règle ne vaut que pour un push que le décideur ordonne ; dans une livraison par nunki, personne n'ouvrirait la pull request à la main. *Révisée le 2026-12-22* (décideur, Q2.54 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la pull request déjà ouverte.
- **Justification** : une pull request sans titre ne dit pas ce qu'elle livre. Mieux vaut la laisser au décideur.
- **Priorité** : Should — relâchée, une pull request vide s'ouvrirait : coûteux, mais visible.
- **Cas d'utilisation** : UC-22

### BR-167 — La section de sécurité est écrite par nunki, depuis son état

- **Statut** : Validé
- **Règle** : Quand un verdict de sécurité est dû, le système doit écrire lui-même la section de sécurité de la pull request, après tout le reste.
- **Critère de conformité** : la pull request d'un lot dit le contrôle de ce lot ; celle de la fonctionnalité, le contrôle complet. Sans agent security, ou pour un prototype, il n'y a pas de section. Sur un « rien à signaler », elle dit ce résultat et le commit attaqué, puis cite le rapport tel que l'agent l'a écrit, ligne à ligne, chaque caractère de contrôle rendu visible : aucune ligne ne sort de la citation. Dès qu'un constat de la mission est tu, elle ne cite aucun rapport, même un « rien à signaler » venu ensuite (BR-168). Sur des constats levés, elle dit combien de constats par sévérité, combien comme risque accepté, combien comme faux positifs et combien comme corrigés, et qui les a levés : un humain nommé, « nunki, sur l'avis de l'agent arbitre » (BR-177), ou nunki seul pour des `LOW` et `INFO` (BR-151). Pour un constat levé comme corrigé, elle nomme le commit qui corrige, et dit que l'agent security ne l'a pas attaqué (BR-155, BR-189). La pull request d'un lot nomme de même ses autres commits « non attaqués par l'agent security » ; le contrôle complet les couvre, et celle de la fonctionnalité ne les nomme plus (BR-107). Le rapport et les constats viennent de l'état de nunki, gardés avec le verdict, jamais d'un fichier qu'un agent réécrit. Un état qui ne les garde pas fait dire à la section qu'ils n'ont pas pu être lus. L'agent security n'écrit pas le texte de la pull request. À chaque mise à jour, la section est écrite de nouveau, et dit les levées retirées (BR-292).
- **Exemples** :
  - BR-167.E1 (nominal) — Étant donné « m1 » dont aucun contrôle n'a rendu de constat, et le contrôle de « L1 » qui ne rapporte rien sur « c3 », quand la pull request de « L1 » s'ouvre, alors sa dernière section nomme « c3 », puis cite le rapport ligne à ligne.
  - BR-167.E5 (limite) — Étant donné un projet qui tait le détail, un `MEDIUM` de « m1 » levé comme risque, puis un contrôle qui ne rapporte rien sur « c5 », quand la pull request s'ouvre, alors la section dit « rien à signaler » et « c5 », et ne cite aucun mot des rapports.
  - BR-167.E2 (limite) — Étant donné « m1 » au niveau prototype, quand la pull request s'ouvre, alors elle n'a pas de section de sécurité.
  - BR-167.E3 (limite) — Étant donné un rapport dont une ligne porte un caractère de contrôle, quand la section le cite, alors ce caractère paraît visible, et la ligne reste dans la citation.
  - BR-167.E4 (échec) — Étant donné un état de « m1 » qui ne garde pas le rapport, quand la pull request s'ouvre, alors la section dit que le rapport n'a pas pu être lu, et n'en devine rien.
- **Source** : SRC-1 § 4.5 (« Un constat accepté n'est pas un constat corrigé, et la pull request est publiée » : « L'agent sécurité n'écrit pas dans `PR.md` » ; « `nunki push` écrit la section Security de la pull request » ; « Le rapport est cité ligne à ligne (`> `), après que chaque caractère de contrôle a été rendu visible » ; « La section vient en dernier, après la note sur les écarts : rien de ce que `nunki` écrit ne suit la prose de l'agent » ; « Le rapport et les constats viennent de l'état de `nunki` » ; « `nunki push` ne lit jamais `VERDICT.json` »). *Révisée le 2026-12-22* (décideur, Q2.34, précisée le 2026-12-22 ; Q2.35 a ; Q2.36 a) : un constat se lève aussi par nunki, sur l'avis de l'agent arbitre (BR-177), et la règle vaut pour la livraison par nunki (UC-23, BR-191). *Révisée aussi* par Q2.41 c, Q2.44 a, Q2.49 b et Q2.50 a (décideur, 2026-12-22). *Révisée le 2026-12-22* (décideur, Q2.54 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la part de nunki vaut aussi pour la mise à jour. *Révisée le 2026-12-22* (décideur, Q2.66 a) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : un rapport sans constat n'est plus cité dès qu'un constat de la mission est tu. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : une section par pull request, et plus de tours.
- **Justification** : rien de ce que nunki tait ne dépend de ce qu'un agent écrit. Le rapport publié est celui que nunki a gardé avec le verdict.
- **Priorité** : Must — relâchée, la pull request publierait ce qu'un agent a choisi d'y écrire, ou un rapport qui n'est pas celui du verdict.
- **Cas d'utilisation** : UC-22, UC-23

### BR-168 — Le détail des constats est tu par défaut

- **Statut** : Validé
- **Règle** : Si le projet n'a pas choisi de publier le détail des constats, alors le système ne doit publier aucun mot d'un constat de la mission.
- **Critère de conformité** : taire est le défaut, et ce que veut dire un choix absent. Un constat est alors tu, quels que soient le contrôle qui l'a rendu et son issue : accepté comme risque, faux positif, corrigé, ou absent du contrôle suivant. Dès qu'il y en a un, nunki ne cite plus, dans ce qu'il publie, ni un rapport de sécurité, ni aucune raison : il ne sait pas juger si une raison laisse voir un constat, même sur un autre sujet. Publier se choisit dans la configuration du projet, pour un dépôt que seuls ses propriétaires lisent. Tu, un rapport levé comme risque dit combien de constats par sévérité, qui les a levés, et que leur détail est tu jusqu'à leur correction. Tu, des constats levés comme corrigés se disent par leur nombre et leur sévérité, le commit qui les corrige, que l'agent security ne l'a pas attaqué, et qui l'a vérifié ; ni la raison, ni la manière dont la correction a été vérifiée n'est publiée. Un rapport peut porter les deux formes : chacune se dit à part. Publié, la section donne les constats, leurs sévérités, leurs titres et leurs raisons, puis le rapport. Taire vaut pour tout ce que nunki écrit dans une pull request, titre compris : dans la note des écarts et la note des décisions, chaque écart et chaque décision dit son genre, son auteur et sa date, et que sa raison est au fichier de suivi (BR-154, BR-202). Un constat trouvé quand des pull requests sont déjà ouvertes n'y est pas dit ; seul le suivi le montre, et rien n'est fusionné (BR-335). Ce que rendent l'agent code reviewer et l'agent QA, verdicts et jugements, n'est jamais publié, constat tu ou non. Ce qu'un agent écrit après avoir reçu le détail d'un constat suit BR-341 ; qui le reçoit, BR-346. Le diff d'une correction, ses commentaires et les noms de ses tests la montrent forcément : la règle ne les couvre pas. Un texte qui porte un titre de section de sécurité rend la porte du livrable rouge, et le refus nomme chaque ligne (BR-340). Le push dit ce qu'il a tu, et sur combien de constats. Le fichier de suivi garde tout : rien n'est caché à l'arbitre humain ni à l'agent arbitre ; les autres runs n'y lisent pas ce détail (BR-346).
- **Exemples** :
  - BR-168.E1 (nominal) — Étant donné « m1 » dont deux `MEDIUM` sont levés comme risque, et un projet sans choix noté, quand la pull request s'ouvre, alors la section dit deux `MEDIUM`, qui les a levés, et que leur détail est tu, sans aucun mot du rapport.
  - BR-168.E2 (limite) — Étant donné un projet qui a choisi de publier, quand la pull request de « m1 » s'ouvre, alors la section donne chaque constat avec sa sévérité, son titre et sa raison, puis le rapport.
  - BR-168.E3 (limite) — Étant donné « m1 » dont le rapport est levé comme corrigé par « c5 », sur la décision d'un humain, et le détail tu, quand la pull request s'ouvre, alors la section dit le nombre de constats par sévérité, « c5 », qu'il n'a pas été attaqué et qui l'a vérifié, sans la raison de qui l'a levé.
  - BR-168.E4 (échec) — Étant donné le détail tu, et le texte de « L1 » qui porte un titre de section de sécurité, quand le codeur dit « L1 » fini, alors la porte du livrable est rouge, et nomme cette ligne.
  - BR-168.E5 (limite) — Étant donné le détail tu, et un renvoi de « L1 » forcé sur l'avis « à corriger » de l'agent arbitre, quand la pull request s'ouvre, alors la note des écarts dit cet écart, son auteur et sa date, et que sa raison est au fichier de suivi.
- **Source** : SRC-1 § 4.5 (« Un constat accepté n'est pas un constat corrigé, et la pull request est publiée » : « sur un `FINDINGS` levé, retenu […] aucun mot du rapport, d'un titre de constat ni d'un `why_acceptable`, ni dans le titre ni dans le corps » ; « sur un `FINDINGS` levé comme corrigé (`--fixed-by`), retenu » ; « Le projet décide, dans `nunki.yaml` : `security_findings: withhold` (le défaut, et ce que veut dire une clé absente) ou `publish` » ; « `nunki push` dit ce qu'il a retenu, et sur combien de constats » ; « Un seul cas de transition, grossier exprès »). *Révisée le 2026-12-22* (décideur, Q2.34, précisée le 2026-12-22 : chaque décision est écrite dans la pull request) : taire couvre aussi la note des écarts et la note des décisions, qui portent désormais la raison de l'agent arbitre (BR-154, BR-202). Q2.44 a : l'agent arbitre lit le texte avant un push par nunki. Q2.49 b : l'agent arbitre peut aussi avoir vérifié une correction. Elle vaut aussi pour la livraison par nunki (UC-23, BR-191). *Révisée le 2026-12-22* (décideur, Q2.66 a) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : un constat est tu quelle que soit son issue, aucune raison n'est alors citée, et le texte de l'agent d'évaluation n'est jamais publié. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.85 a) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : personne ne relit le texte ; BR-341 et la porte du livrable le remplacent. *Révisée le 2026-12-27* (décideur, Q2.99 a) ; *Proposition IA* de l'analyste métier, lot R (2026-12-27) : ce que montre un diff.
- **Justification** : un rapport ou une raison peut parler d'un constat accepté sans être corrigé, et personne ne le relit avant la fusion. Un constat levé n'est pas corrigé, et la forge garde l'original dans son historique après une modification. Publier le détail d'un constat ouvert, c'est l'annoncer.
- **Priorité** : Must — relâchée, la pull request décrirait sur la forge un constat non corrigé : irrattrapable une fois publié.
- **Cas d'utilisation** : UC-22, UC-23

### BR-169 — Une base qui a avancé ne fait rebaser personne

- **Statut** : Validé
- **Règle** : Si la base de la mission a avancé après avoir été intégrée, alors le système doit envoyer la stack telle qu'elle a été jugée.
- **Critère de conformité** : aucune branche n'est rebasée : rebaser changerait un commit jugé (BR-162). La base n'entre que par une fusion, en haut de la stack (BR-330). Retirer un commit interdit qui n'a pas quitté le slot n'est pas un rebase : le point de départ de la branche ne change pas (BR-297). Sur un push que le décideur ordonne, ou quand la livraison par nunki s'arrête à la pull request, celle de la fonctionnalité porte le conflit, et le suivi le montre (BR-308) : celui qui fusionne le résout, ou renvoie la mission au codeur (UC-21). Dans une livraison qui va jusqu'à la fusion, la forge met la branche à jour sans rebase quand il n'y a pas de conflit (BR-205), et un lot de correction intègre la base quand il y en a un (BR-206).
- **Exemples** :
  - BR-169.E1 (nominal) — Étant donné la base de « m1 » qui n'a pas bougé depuis son intégration, quand le décideur pousse « m1 », alors la stack part telle quelle.
  - BR-169.E2 (limite) — Étant donné la base de « m1 » qui a avancé sur le même fichier, quand le décideur pousse « m1 », alors la stack part telle qu'elle a été jugée, et la pull request de la fonctionnalité porte le conflit.
  - BR-169.E3 (limite) — Étant donné la même base, et une livraison par nunki, quand il en vient à fusionner, alors personne ne rebase, rien n'est fusionné, et un lot de correction s'ouvre pour intégrer la base (BR-206).
- **Source** : SRC-1 § 4.4, porte 2 (« Si la base a avancé pendant la vérification, la branche n'est jamais rebasée par un agent : `nunki push` pousse telle quelle et la pull request porte le conflit, que l'humain résout »). Hors périmètre 4. *Révisée le 2026-12-22* (décideur, Q2.36 a) : dans une livraison par nunki, personne ne résout le conflit dans la pull request ; Q2.43 a (OD-5) : BR-205 et BR-206. Elle vaut aussi pour la livraison par nunki (UC-23, BR-191). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : le conflit quand la livraison s'arrête à la pull request. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la base est intégrée avant l'agent QA, et un conflit venu après ouvre un lot de correction.
- **Justification** : une branche rebasée n'est plus celle que les portes et les verdicts ont jugée.
- **Priorité** : Must — relâchée, un code que personne n'a jugé partirait vers la forge.
- **Cas d'utilisation** : UC-22, UC-23

### BR-170 — Le texte de la pull request part tel que le codeur l'a écrit

- **Statut** : Validé
- **Règle** : Le système ne doit jamais modifier le texte de pull request que le codeur a écrit.
- **Critère de conformité** : nunki ajoute ses notes après ce texte, sans le toucher : la note des écarts, la note des décisions, puis la section de sécurité. Il vérifie la forme du texte et sa longueur (BR-340, BR-164), et n'en juge pas la prose. Aucun agent ne la relit d'office avant l'envoi (décideur, 2026-12-22, Q2.85 a). Sur un push qu'il ordonne, le décideur peut lire chaque pull request entière, et ce qui part est ce qu'il a lu (BR-229). Le texte est pris en entier ou pas du tout : une fois le détail d'un constat tu reçu par le codeur, nunki garde celui d'avant, ou prend le modèle fixe (BR-341). Une mise à jour suit la même règle (BR-292).
- **Exemples** :
  - BR-170.E1 (nominal) — Étant donné le texte de « L1 » écrit par le codeur, quand la pull request s'ouvre, alors son corps commence par ce texte, inchangé, suivi de la note des écarts, puis de la section de sécurité.
  - BR-170.E2 (limite) — Étant donné un texte de « L1 » que le codeur a changé après le renvoi d'un constat de sécurité, quand la pull request s'ouvre, alors le texte d'avant le renvoi est publié, inchangé, et rien du nouveau ne l'est.
- **Source** : SRC-1 § 4.5 (« La limite, écrite. Ce que le codeur ou l'intégrateur écrit dans `PR.md` est publié tel quel, un constat qu'ils décriraient compris : `nunki` ne lit pas leur prose, et le HQ lit `PR.md` avant un push » ; « `PR.md` lui-même n'est pas touché »), § 4.2 (ligne `nunki push` : « le corps est `PR.md` tel qu'il est écrit, suivi de la note sur les écarts puis de la section Security »). *Révisée le 2026-12-22* (décideur, Q2.36 a, Q2.44 a) : dans une livraison par nunki, le décideur ne relit pas le texte ; la note des décisions s'ajoute après la note des écarts (BR-202). Elle vaut aussi pour la livraison par nunki (UC-23, BR-191). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-21 : le renvoi à BR-229. *Révisée le 2026-12-22* (décideur, Q2.54 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la mise à jour d'une pull request déjà ouverte. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.85 a) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : le codeur écrit le texte de chaque lot, et l'agent arbitre ne le lit plus.
- **Justification** : le texte est le livrable du lot ; nunki ne réécrit pas ce que le codeur livre.
- **Priorité** : Should — relâchée, nunki réécrirait le livrable, et la pull request ne dirait plus ce que la mission a livré : coûteux, mais visible.
- **Cas d'utilisation** : UC-22, UC-23

### BR-172 — Un texte de pull request illisible arrête le push

- **Statut** : Validé
- **Règle** : Si le texte de la pull request de la mission existe et ne se lit pas, alors le système doit refuser de pousser.
- **Critère de conformité** : le texte est lu une première fois à la porte du livrable : illisible, elle est rouge (BR-340). Au push, nunki publie la copie gardée dans son état. Si elle ne se lit plus, le refus tombe avant tout rapatriement : rien ne part sur la forge. Il nomme le texte et la raison. Un texte illisible n'est jamais lu comme vide ou absent.
- **Exemples** :
  - BR-172.E1 (nominal) — Étant donné le texte gardé de « L1 », lisible, avec un titre, quand « L1 » part, alors sa pull request s'ouvre avec ce titre.
  - BR-172.E2 (échec) — Étant donné le texte gardé de « L1 », qui ne se lit plus, quand le décideur pousse « m1 », alors le push est refusé, nomme le texte et la raison, et rien ne part.
- **Source** : décideur, 2026-12-21, Q2.32 a (« refuser avant de pousser, en disant pourquoi »). SRC-1 § 4.2 ne distingue pas un texte illisible d'un texte vide. Par analogie, BR-123 : ce qui ne se lit pas n'est jamais « rien ». *Révisée le 2026-12-22* (décideur, Q2.36 a) : la règle vaut aussi pour la livraison par nunki (UC-23, BR-191). *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la copie gardée, d'après BR-340.
- **Justification** : lu comme vide, un texte illisible ferait partir une branche sans pull request, sans que rien ne le dise.
- **Priorité** : Must — relâchée, une branche partirait sur la forge sans la pull request que le décideur a relue, et rien ne le dirait.
- **Cas d'utilisation** : UC-22, UC-23

### BR-190 — nunki ne livre seul que jusqu'où la livraison déclarée le permet

- **Statut** : Validé
- **Règle** : Le système ne doit livrer seul une mission que jusqu'où la livraison déclarée d'avance pour son projet le permet.
- **Critère de conformité** : la livraison déclarée dit jusqu'où nunki livre seul : rien, la pull request, ou la fusion. *Rien*, ou aucune déclaration : rien ne part, et le décideur ordonne l'envoi de toute la stack (UC-22). *Pull request* : chaque lot terminé part avec la sienne ; une fois la mission vérifiée, celle de la fonctionnalité s'ouvre, et nunki s'arrête là. *Fusion* : la même chose, puis la fusion dans la base (BR-342). Pour la fusion, elle nomme les branches cibles où nunki peut fusionner, la méthode de fusion, et les checks exigés quand la forge ne les exige pas elle-même (BR-193). Sans méthode déclarée, rien n'est fusionné ; nunki n'en choisit jamais une. Une mission peut demander moins que la livraison du projet, jamais plus. Pour une mission déjà démarrée, un changement de cette livraison ne compte que s'il la réduit (BR-237). S'arrêtent à la pull request de la fonctionnalité : une base où nunki ne peut pas fusionner, ou où la forge ne le laisse pas fusionner seul (BR-208), une mission sans spécification (BR-85), et un prototype. Une livraison arrêtée avant la fusion le dit dans l'état de la mission, avec sa raison, et le décideur en est prévenu (UC-16).
- **Exemples** :
  - BR-190.E1 (nominal) — Étant donné un projet dont la livraison déclarée va jusqu'à la fusion dans « b1 », avec sa méthode, quand « m1 », de base « b1 », devient vérifiée, alors nunki la livre seul jusqu'à la fusion.
  - BR-190.E2 (limite) — Étant donné un projet sans livraison déclarée, quand « m1 » devient vérifiée, alors rien ne part seul, et « m1 » attend l'ordre du décideur.
  - BR-190.E3 (limite) — Étant donné une livraison déclarée jusqu'à la fusion dans « b1 » seulement, quand « m2 », de base « b2 », devient vérifiée, alors nunki ouvre la pull request de la fonctionnalité, et ne fusionne rien.
  - BR-190.E4 (échec) — Étant donné une livraison déclarée jusqu'à la fusion dans « b1 », sans méthode de fusion, quand « m1 », de base « b1 », devient vérifiée, alors nunki ouvre la pull request de la fonctionnalité, et ne fusionne rien.
  - BR-190.E5 (limite) — Étant donné la livraison de E1, et « m3 », prototype de base « b1 », vérifiée, quand nunki la livre, alors il ouvre la pull request de la fonctionnalité, et ne fusionne rien.
- **Source** : C-10 ; UC-6 ; périmètre 20 ; décideur, 2026-12-22, Q2.36 a ; décideur, 2026-12-19, Q2.22 a. *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : les niveaux de livraison, aucun par défaut, qu'une mission peut abaisser sans jamais relever ; les branches où nunki fusionne ; la méthode de fusion ; les checks requis quand le projet tient ses protections à la main (SRC-2 « En bref » 5, « Nouveau dans ce brouillon » 5, § 4.3 : `delivery.up_to`, `merge_into`, `merge_method`, `required_checks`). *Révisée le 2026-12-22* (décideur, Q2.46 a, Q2.47 a) : le projet déclare la méthode, et un prototype s'arrête à la pull request (OD-8). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-237 : la mission déjà démarrée. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : ce que chaque niveau envoie.
- **Justification** : le décideur contrôle par des règles posées d'avance (C-10). Ce qu'il n'a pas déclaré ne part pas seul.
- **Priorité** : Must — relâchée, nunki fusionnerait là où le décideur ne l'a pas permis : irrattrapable une fois fusionné.
- **Cas d'utilisation** : UC-23

### BR-191 — La livraison par nunki fait tous les contrôles d'un push du décideur

- **Statut** : Validé
- **Règle** : Quand le système livre seul une mission, il doit faire tous les contrôles d'un push que le décideur ordonne.
- **Critère de conformité** : ce sont les contrôles de UC-22, avant l'envoi de chaque lot, puis de la fonctionnalité : le lot terminé ou la mission vérifiée, et ses verdicts (BR-158), la mesure de mutation (BR-159), le jeton (BR-160, BR-161), le commit jugé (BR-162), le dépôt distant (BR-163), et le texte de la pull request (BR-164, BR-172, BR-340). BR-229, qui porte sur ce que le décideur a lu, ne s'y applique pas. Seul l'ordre explicite change : la livraison déclarée en tient lieu (BR-157). Aucun contrôle n'est allégé, et aucun forçage ne passe outre.
- **Exemples** :
  - BR-191.E1 (nominal) — Étant donné « L1 » de « m1 », terminé sur « c3 », et une livraison déclarée jusqu'à la fusion, quand nunki l'envoie, alors les contrôles tiennent, et « c3 » part.
  - BR-191.E2 (échec) — Étant donné « L1 », dont la sécurité a conclu sur « c2 », avec du code de production changé en « c3 », quand nunki en vient à l'envoyer, alors l'envoi est refusé comme le serait le push du décideur, et rien ne part.
  - BR-191.E3 (limite) — Étant donné « m1 » vérifiée sur « f1 », et ses deux lots partis, quand nunki en vient à ouvrir la pull request de la fonctionnalité, alors les contrôles se refont sur « f1 ».
- **Source** : décideur, 2026-12-22, Q2.36 a (rien ne fusionne seul avant qu'OD-17 soit tranchée et prouvée) ; SRC-1 § 4.5 (« Rien ne se pousse en rouge. Il n'existe pas de drapeau pour passer outre »). Le texte vide qui ne fait pas partir la branche seule : *Proposition IA*, puisque personne n'ouvrirait la pull request à la main. *Révisée le 2026-12-22* (décideur, Q2.44 a) : la lecture du texte par l'agent arbitre. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-21 : BR-229 ne vaut que pour un push que le décideur ordonne. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.85 a, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : à chaque lot, sans lecture par l'agent arbitre.
- **Justification** : sans le décideur, ces contrôles sont la seule garde entre la mission et la forge.
- **Priorité** : Must — relâchée, nunki livrerait seul ce que le push du décideur refuse : irrattrapable une fois publié.
- **Cas d'utilisation** : UC-23

### BR-192 — Un refus que nunki sait lever ne rend pas la mission

- **Statut** : Validé
- **Règle** : Quand un contrôle refuse une livraison par nunki, le système doit lever lui-même ce refus quand il le sait, et sinon arrêter la mission sur un problème majeur.
- **Critère de conformité** : nunki lève seul une mesure de mutation qui ne porte pas sur le commit poussé, en lançant la mesure (BR-159) ; un verdict dû qui manque, ou une branche du slot qui a avancé après le jugement, en vérifiant de nouveau (UC-14) ; un texte devenu trop long, par le modèle fixe (BR-164). Un test nommé qui manque au commit ouvre un lot de correction (BR-332, BR-333). Font un problème majeur, tout de suite, comme une panne que nunki ne sait pas lever seul (BR-180) : un jeton qui manque ou que d'autres lisent, un dépôt distant hors de la forge du projet, un état ou un texte qui ne se lit pas, une livraison déclarée qui ne se lit pas (BR-238), une branche du projet qui n'est pas au commit jugé, et un envoi ou une pull request que la forge refuse ; jamais la stack de la forge (BR-344). Chaque refus, et ce qui l'a levé, est écrit dans l'état de la mission. Un refus que nunki lève ne compte pas pour une intervention.
- **Exemples** :
  - BR-192.E1 (nominal) — Étant donné « m1 » vérifiée, dont la dernière mesure porte sur « c2 », avec le haut de la stack sur « c3 », quand nunki en vient à la livrer, alors il lance la mesure sur « c3 », puis livre, sans appeler personne.
  - BR-192.E2 (limite) — Étant donné « L1 » terminé, dont les notes de nunki font dépasser la limite de la forge, quand nunki en vient à l'envoyer, alors le modèle fixe remplace le texte, et « L1 » part.
  - BR-192.E3 (échec) — Étant donné un projet dont le jeton manque, quand nunki en vient à envoyer « L1 » de « m1 », alors c'est un problème majeur, sans attendre la fin de « L2 », et rien ne part.
- **Source** : OD-6, tranchée (« Une livraison automatique refusée […] est-elle un arrêt ? »), à laquelle la règle répond : un refus n'arrête la mission que quand nunki ne sait pas le lever. Elle s'écarte de la recommandation d'OD-6 (« tout refus est un arrêt »), par Q2.34 (décideur, 2026-12-21, précisée le 2026-12-22) et Q2.37 a (décideur, 2026-12-22). BR-179, BR-185. Ce que nunki lève et ce qui fait un problème majeur : *Proposition IA*. *Révisée le 2026-12-22* (décideur, Q2.44 a) : le détail trouvé dans le texte. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après BR-238 : la livraison déclarée illisible. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.85 a, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : plus de volet à la livraison ; les propositions et le texte se jugent avant. *Révisée le 2026-12-27* (décideur, Q2.100) : l'exception de la stack de la forge.
- **Justification** : hors d'un problème majeur, aucune mission n'attend un humain (BR-179). Un refus que nunki sait lever n'appelle personne.
- **Priorité** : Must — relâchée, chaque refus de la livraison rendrait la mission au décideur, ou nunki passerait outre un refus qu'il ne sait pas lever.
- **Cas d'utilisation** : UC-23

### BR-193 — nunki ne fusionne qu'après les checks exigés, verts sur la tête de la pull request de la fonctionnalité

- **Statut** : Validé
- **Règle** : Le système ne doit fusionner la fonctionnalité que si chaque check exigé est vert sur le commit de tête de sa pull request.
- **Critère de conformité** : les checks exigés sont ceux que la forge exige sur la branche cible, ou ceux que le projet nomme quand il tient ses protections à la main (BR-190). Ils se lisent sur la pull request de la fonctionnalité. Un check déclaré pour les lots n'en est pas un : il fait attendre le lot suivant, pas la fusion (BR-339). Sans aucun check exigé, rien n'est fusionné, et la livraison s'arrête à la pull request, en le disant. Un check qui n'a pas conclu est attendu (BR-199). Un check sans réponse, ou dont la réponse ne se lit pas, n'est jamais vert. Un check vert sur un autre commit ne compte pas : quand la forge a mis la branche à jour avec sa base, les checks se rejouent sur le commit de cette mise à jour (BR-205).
- **Exemples** :
  - BR-193.E1 (nominal) — Étant donné le check exigé « tests » vert sur « c3 », tête de la pull request de la fonctionnalité de « m1 », quand nunki en vient à fusionner, alors la fusion continue.
  - BR-193.E2 (limite) — Étant donné « tests » qui n'a pas encore conclu sur « c3 », quand nunki en vient à fusionner, alors il attend, et rien n'est fusionné.
  - BR-193.E3 (échec) — Étant donné une branche cible où la forge n'exige aucun check, et un projet qui n'en nomme aucun, quand nunki en vient à fusionner « m1 », alors rien n'est fusionné.
  - BR-193.E4 (échec) — Étant donné « tests » vert sur « c2 » seulement, et la tête de la pull request sur « c3 », quand nunki en vient à fusionner, alors rien n'est fusionné.
- **Source** : SH-7 (dans la version cible, la forge et sa CI jouent leurs checks sur la branche et reçoivent la fusion). *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : une fusion n'est acceptée qu'avec une CI verte sur la branche à jour de sa base ; les checks requis se nomment quand le projet tient ses protections à la main ; une branche cible qui n'exige aucun check ne permet pas de fusionner ; « un check absent ou en attente n'est pas vert » (SRC-2 « En bref » 6, « Nouveau dans ce brouillon » 5, § 4.3, § 4.5). Par analogie, BR-19 : une réponse absente n'est jamais « tenu ». *Révisée le 2026-12-22* (décideur, Q2.43 a) : les checks sur le commit de la mise à jour. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : lus sur la pull request de la fonctionnalité. *Révisée le 2026-12-27* (décideur, OD-58 b) : les checks des lots.
- **Justification** : le check de la forge joue sur le commit que la forge fusionnera. C'est la dernière preuve avant la branche cible.
- **Priorité** : Must — relâchée, une fusion se ferait sur un commit rouge, ou que rien n'a vérifié sur la forge : irrattrapable.
- **Cas d'utilisation** : UC-23

### BR-194 — Ne se fusionne que le commit jugé, ou ce commit mis à jour avec la seule base

- **Statut** : Validé
- **Règle** : Le système ne doit rien fusionner si une branche de la stack, sur la forge, n'est pas au commit que nunki y a mis, ou que la forge en a fait avec la base (BR-205).
- **Critère de conformité** : le commit attendu de chaque branche se lit dans l'état de la mission, jamais sur la forge : le commit jugé de chaque lot, et le commit vérifié de la fonctionnalité. Chaque tête est relue sur la forge avant chaque envoi, puis juste avant la demande de fusion. La fusion ne porte que sur le commit relu : si la tête change avant que la forge fusionne, rien n'est fusionné. Le commit d'une mise à jour par la forge n'est admis que si le système a vérifié qu'il est le commit jugé plus la base, et rien d'autre (BR-205). Toute autre tête, sur la branche d'un lot aussi, est un code que personne n'a jugé : nunki ne l'écrase pas, et c'est un problème majeur (BR-180).
- **Exemples** :
  - BR-194.E1 (nominal) — Étant donné « m1 » vérifiée sur « f1 », et la tête de la pull request de sa fonctionnalité sur « f1 », quand nunki en vient à fusionner, alors il demande la fusion de « f1 ».
  - BR-194.E2 (échec) — Étant donné « m1 » jugée sur « c3 », et la tête de la pull request de sa fonctionnalité sur « c4 », poussé par quelqu'un d'autre, quand nunki en vient à fusionner, alors rien n'est fusionné, et c'est un problème majeur qui nomme « c3 » et « c4 ».
  - BR-194.E3 (limite) — Étant donné la tête de la pull request de la fonctionnalité de « m1 » qui passe de « c3 » à « c4 » après que nunki l'a lue, quand la forge en vient à fusionner, alors rien n'est fusionné.
  - BR-194.E4 (limite) — Étant donné « m1 » jugée sur « c3 », et la tête de la pull request de sa fonctionnalité sur « u1 », que la forge a fait de « c3 » et de la base « b1 » seulement, quand les checks exigés sont verts sur « u1 », alors nunki demande la fusion de « u1 ».
  - BR-194.E5 (échec) — Étant donné la branche de « L1 », partie sur « c1 », où quelqu'un d'autre a poussé « x1 », quand nunki en vient à envoyer « L2 », alors rien ne part, « x1 » n'est pas écrasé, et c'est un problème majeur qui le nomme.
- **Source** : SRC-1 § 4.2 (« Ce qui sort du slot est ce qui a été jugé »), appliqué à la fusion ; décideur, 2026-12-22, Q2.36 a. Le problème majeur : *Proposition IA*, comme un cas que les règles déclarées ne couvrent pas (BR-180). *Révisée le 2026-12-22* (décideur, Q2.43 a) : le commit de la mise à jour par la forge. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : chaque branche de la stack.
- **Justification** : c'est BR-162 pour la fusion. Un commit venu sur la forge après le jugement n'a été vu par aucune porte ni aucun agent.
- **Priorité** : Must — relâchée, un code que personne n'a jugé entrerait dans la branche cible : irrattrapable.
- **Cas d'utilisation** : UC-23

### BR-195 — La fusion décide sur l'état présent de la mission

- **Statut** : Validé
- **Règle** : Le système doit relire l'état de la mission, en tenant son slot, juste avant de demander la fusion.
- **Critère de conformité** : la fusion n'est demandée que si la mission est toujours vérifiée sur le commit jugé, que tous ses lots sont partis (BR-342), que la base n'a pas avancé depuis les checks (BR-205), que le texte publié des pull requests est à jour (BR-292), et qu'aucune retenue ni aucun problème majeur ne la tient. Une décision d'un humain, le retrait d'une décision compris (BR-305), une retenue ou un recadrage écrits pendant la livraison l'emportent : rien n'est fusionné, la livraison s'arrête, et le système n'efface rien de ce qu'ils ont écrit (BR-140). Le slot est tenu de la relecture jusqu'à la réponse de la forge : un autre geste qui change l'état de la mission refuse, et nomme la livraison (BR-17). Un état qui ne se lit pas ne fusionne rien (BR-123).
- **Exemples** :
  - BR-195.E1 (nominal) — Étant donné « m1 » vérifiée, que rien ne tient, quand nunki en vient à fusionner, alors il demande la fusion.
  - BR-195.E2 (échec) — Étant donné « m1 » que le décideur a retenue pendant l'attente des checks, quand nunki en vient à fusionner, alors rien n'est fusionné, et la retenue reste dans l'état de « m1 ».
  - BR-195.E3 (échec) — Étant donné « m1 » que l'arbitre humain a renvoyée au codeur pendant l'attente des checks, quand nunki en vient à fusionner, alors rien n'est fusionné, et le renvoi reste dans l'état de « m1 ».
- **Source** : BR-17 et BR-140, appliquées à la fusion ; décideur, 2026-12-22, Q2.36 a. *Proposition IA* : la relecture en tenant le slot. *Révisée le 2026-12-22* (décideur, Q2.43 a) : la base relue avec l'état. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-20 : le retrait d'une décision. *Révisée le 2026-12-22* (décideur, Q2.54 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : le texte publié à jour avant la fusion. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : tous les lots partis.
- **Justification** : l'attente des checks peut durer, et un humain peut trancher entre-temps. La fusion ne se fait pas sur une copie ancienne de l'état.
- **Priorité** : Must — relâchée, nunki fusionnerait une mission qu'un humain a retenue ou renvoyée : irrattrapable.
- **Cas d'utilisation** : UC-23

### BR-196 — Une livraison interrompue reprend sans rien faire deux fois

- **Statut** : Validé
- **Règle** : Si une livraison par nunki s'interrompt, alors le système doit la reprendre de son état enregistré, sans rien envoyer deux fois ni rien fusionner deux fois.
- **Critère de conformité** : chaque étape de la livraison est écrite dans l'état de la mission quand elle est faite : chaque lot envoyé, chaque pull request ouverte ou son texte mis à jour (BR-292), celle de la fonctionnalité, branche mise à jour par la forge, checks attendus, fusion demandée, fusionnée, ticket fermé (BR-89). Le moniteur reprend la livraison au retour de la machine ou du système (BR-118). À la reprise, le système demande d'abord à la forge où en est chaque pull request de la stack. Celle de la fonctionnalité fusionnée, il garde le commit fusionné, et ne fusionne rien (BR-197). Une pull request de la stack fermée sans fusion, il le garde, ne la rouvre pas et ne pousse rien de plus : la livraison s'arrête, et le décideur en est prévenu (BR-285, UC-16). Sinon, il reprend à l'étape où il s'était arrêté. Une retenue levée, ou une mission de nouveau vérifiée après un lot de correction ou après le retrait d'une décision (BR-305), relance aussi la livraison depuis son étape enregistrée, sauf après une fermeture sans fusion ou un push du décideur (BR-285). Une réponse absente de la forge n'est jamais lue comme « pas fusionnée » : le système attend (BR-199). Un commit déjà sur la forge n'est pas envoyé de nouveau (BR-165), et une mise à jour déjà faite n'est pas redemandée (BR-205).
- **Exemples** :
  - BR-196.E1 (nominal) — Étant donné la livraison de « m1 » interrompue après l'ouverture de la pull request de « L1 », quand elle reprend, alors « L1 » n'est pas envoyé de nouveau, et la livraison continue avec « L2 ».
  - BR-196.E2 (limite) — Étant donné la livraison de « m1 » interrompue après la demande de fusion, et la fonctionnalité fusionnée sur la forge, quand elle reprend, alors le système garde le commit fusionné, et ne demande aucune fusion.
  - BR-196.E3 (limite) — Étant donné une pull request de la stack de « m1 » fermée sans fusion par quelqu'un d'autre, quand la livraison reprend, alors rien n'est poussé ni fusionné, la livraison s'arrête, et le décideur en est prévenu.
  - BR-196.E4 (échec) — Étant donné la forge qui ne dit pas où en est la pull request de la fonctionnalité de « m1 », quand la livraison reprend, alors rien n'est fusionné, et le système attend.
- **Source** : BR-89 et BR-165, étendues à la fusion ; SRC-1 § 4.2 (ligne `nunki push` : « un push rapporté rouge serait relancé, et le second `git push` ne ferait rien qu'effacer la trace du premier »). Décideur, 2026-12-22, Q2.36 a. *Proposition IA* : les étapes de la livraison dans l'état, et la question à la forge avant toute reprise. *Révisée le 2026-12-22* (décideur, Q2.43 a) : la mise à jour par la forge est une étape. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-20 : la reprise après le retrait d'une décision. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : ce qui ne relance pas la livraison. *Révisée le 2026-12-22* (décideur, Q2.54 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la mise à jour du texte est une étape. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : les étapes d'une stack.
- **Justification** : la machine s'endort, le système s'arrête, la forge tombe. Une reprise qui ne sait pas où elle en est fusionnerait deux fois, ou rouvrirait ce qu'un humain a fermé.
- **Priorité** : Must — relâchée, une livraison reprise fusionnerait deux fois, ou passerait outre une pull request qu'un humain a fermée.
- **Cas d'utilisation** : UC-23

### BR-197 — Le commit fusionné est gardé dans l'état de la mission

- **Statut** : Validé
- **Règle** : Quand la forge a fusionné la fonctionnalité d'une mission, le système doit garder dans son état le commit fusionné, la branche cible et la date de la fusion.
- **Critère de conformité** : le commit fusionné et sa date sont lus sur la forge, jamais supposés. Une fusion faite par un autre que nunki est gardée de même, avec la mention qu'elle n'est pas de nunki. Une mission n'est fusionnée que quand la base a reçu sa fonctionnalité : la fusion de la pull request d'un lot dans une autre branche n'en est pas une. La mission fusionnée est finie, et nunki l'archive seul (BR-268) ; le commit fusionné se lit encore après. La date de la fusion clôt le délai de la fonctionnalité (BO-1).
- **Exemples** :
  - BR-197.E1 (nominal) — Étant donné la pull request de la fonctionnalité de « m1 » que la forge vient de fusionner en « f1 » dans « b1 », quand nunki le lit, alors l'état de « m1 » garde « f1 », « b1 » et la date, et « m1 » est finie.
  - BR-197.E2 (limite) — Étant donné la pull request de la fonctionnalité de « m1 » fusionnée à la main par un humain, quand nunki le lit, alors l'état de « m1 » garde le commit fusionné, et dit que la fusion n'est pas de nunki.
  - BR-197.E3 (échec) — Étant donné la forge qui ne dit pas le commit fusionné de « m1 », quand nunki en vient à garder la fusion, alors il n'écrit aucun commit deviné, et attend (BR-199).
  - BR-197.E4 (limite) — Étant donné la pull request de « L2 » de « m1 », fusionnée par un humain dans la branche de « L1 », quand nunki le lit, alors « m1 » n'est pas dite fusionnée, et son slot reste.
- **Source** : BO-1 (le délai d'une fonctionnalité court jusqu'à sa fusion) ; décideur, 2026-12-22, Q2.36 a. Comme le commit poussé et sa date que l'état garde (UC-22). *Proposition IA*. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après UC-24 : la mission fusionnée est finie. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la fusion d'un lot n'est pas celle de la mission.
- **Justification** : sans le commit fusionné, l'état dirait la mission non livrée, et le délai de BO-1 ne se mesurerait pas.
- **Priorité** : Must — relâchée, l'état dirait non livrée une mission fusionnée, sans que rien ne le dise.
- **Cas d'utilisation** : UC-23, UC-24

### BR-287 — nunki lit sur la forge ce que devient chaque mission poussée

- **Statut** : Validé
- **Règle** : Tant qu'une mission poussée n'est ni fusionnée, ni abandonnée, ni archivée, le système doit demander à la forge, sans aucun geste, où en est chacune de ses pull requests.
- **Critère de conformité** : la règle vaut quel que soit celui qui a poussé ou ouvert la pull request, et aussi pour une mission rendue, retenue ou gelée. Elle tient quand la session HQ est fermée, quand le moniteur s'est arrêté ou a été coupé, et après un redémarrage de la machine ; le moyen relève de la phase 6. Le système demande toutes les [seuil à fixer] (OD-48) ; pendant une livraison par nunki, c'est elle qui lit (BR-196). Une branche sans pull request est dite telle. Une mission archivée ou abandonnée n'est plus suivie, sauf si la forge n'avait pas répondu à l'abandon : le système redemande jusqu'à sa réponse (BR-266). Voir aussi : une fusion ou une fermeture lue (BR-307), un check rouge ou un conflit lu (BR-308), et une forge muette (BR-309).
- **Exemples** :
  - BR-287.E1 (nominal) — Étant donné « m1 » poussée par le décideur, la pull request de sa fonctionnalité ouverte à la main, quand un humain la fusionne en « f1 », alors nunki le lit sans aucun geste, garde « f1 », et « m1 » est fusionnée.
  - BR-287.E5 (limite) — Étant donné « m1 » poussée, son moniteur arrêté, la session HQ fermée, et la machine qui vient de redémarrer, quand le délai entre deux lectures passe, alors nunki demande de nouveau à la forge où en est « m1 ».
  - BR-287.E6 (limite) — Étant donné « m1 » abandonnée, et la forge qui avait répondu à l'abandon, quand le délai passe, alors nunki ne demande plus rien pour « m1 ».
- **Source** : BR-197, BR-251 et BR-268, étendues à toute mission poussée ; BR-199 (le silence n'est pas une réponse) ; décideur, 2026-12-21, Q2.34. *Proposition IA* de l'analyste métier, lot K (2026-12-22). Le rythme n'a pas de source : [seuil à fixer] (OD-48). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique : la règle est coupée ; ce que fait une fusion, une fermeture, un check rouge ou un silence va à BR-307 à BR-309, avec les exemples. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91, et 2026-12-23, Q2.94 a) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : chaque pull request de la stack ; plus de plan.
- **Justification** : la fusion d'un humain se fait hors de nunki. S'il ne la lit pas, la mission reste ouverte, et son slot aussi.
- **Priorité** : Must — relâchée, une mission fusionnée ou refusée se lirait encore en attente, sans que rien ne le montre (BO-1).
- **Cas d'utilisation** : UC-15, UC-22, UC-24

### BR-307 — Une fusion ou une fermeture lue finit l'attente de la mission

- **Statut** : Validé
- **Règle** : Quand la forge dit la fonctionnalité d'une mission fusionnée, ou l'une de ses pull requests fermée, le système doit garder cette réponse, et ne plus rien faire attendre pour elle à ce titre.
- **Critère de conformité** : une fusion de la fonctionnalité dans la base est gardée (BR-197) : la mission est fusionnée, plus personne n'est attendu, sa notification due est sans objet (BR-220), et plus aucun run ne part pour elle. La fusion de la pull request d'un lot dans la branche du lot d'avant est gardée, et se montre au suivi ; elle ne rend pas la mission fusionnée. Pendant une livraison par nunki, elle suit BR-194. Une pull request de lot que la forge dit fusionnée parce que nunki a lui-même fait avancer la branche de la fonctionnalité (OD-57) n'est la fusion de personne d'autre. Une fermeture sans fusion est gardée, et le décideur en est prévenu (BR-209, BR-285).
- **Exemples** :
  - BR-307.E1 (nominal) — Étant donné la pull request d'un lot de « m1 », ouverte, quand nunki lit qu'elle a été fermée sans fusion, alors la fermeture est gardée, et le décideur en est prévenu.
  - BR-307.E2 (limite) — Étant donné « m1 » rendue sur un problème majeur, la pull request de sa fonctionnalité ouverte, quand un humain la fusionne, alors « m1 » est fusionnée, et l'arbitre humain n'est plus attendu.
- **Source** : reprise de BR-287, coupée. *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique. BR-197, BR-268. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la fusion d'un lot n'est pas celle de la mission.
- **Justification** : une mission fusionnée qui attend encore quelqu'un appelle un humain pour rien.
- **Priorité** : Must — relâchée, un run partirait pour une mission déjà fusionnée, et l'arbitre humain resterait dit attendu.
- **Cas d'utilisation** : UC-15, UC-22, UC-24

### BR-308 — Un check rouge ou un conflit que la livraison n'attend pas se montre, sans rien renvoyer

- **Statut** : Validé
- **Règle** : Quand nunki lit, sur une pull request ouverte, un check rouge ou un conflit avec la base que la livraison n'attend pas, le système doit le montrer au suivi, sans rien renvoyer au codeur.
- **Critère de conformité** : la livraison par nunki attend les checks déclarés pour les lots (BR-339, BR-345) et, quand elle va jusqu'à la fusion, les checks exigés et l'état de la base (BR-200, BR-206). Un check dont la cause a été écartée se montre rouge, avec cette décision (BR-348). Tout autre rouge se montre seulement, comme chacun d'eux après un push que le décideur ordonne. Le suivi montre la pull request, le check ou le conflit, et la date de cette lecture ; ce que la forge n'a pas dit est dit non lu. Rien n'est notifié : celui qui fusionne en décide (UC-21).
- **Exemples** :
  - BR-308.E1 (nominal) — Étant donné « m1 », dont la livraison s'est arrêtée à la pull request, et un check rouge, quand on suit « m1 », alors le suivi montre ce check, et rien n'est renvoyé au codeur.
  - BR-308.E2 (limite) — Étant donné la pull request de « m1 » ouverte, et la forge qui dit ses checks sans dire s'il y a un conflit, quand on suit « m1 », alors le conflit est dit non lu, et jamais absent.
- **Source** : reprise de BR-287, coupée. *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique. BR-200 et BR-206, pour une livraison arrêtée à la pull request. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : les pull requests des lots. *Révisée le 2026-12-27* (décideur, OD-58 b) : ce que la livraison attend. *Révisée le 2026-12-27* (décideur, Q2.103 b) : la cause écartée.
- **Justification** : la mission a livré ce qui lui était demandé. Un lot de correction ouvert seul dépenserait ce que personne n'a demandé.
- **Priorité** : Should — relâchée, un lot de correction serait dépensé pour rien, ou un relecteur lirait le check sur la forge : coûteux, mais visible.
- **Cas d'utilisation** : UC-15, UC-21, UC-22, UC-23

### BR-309 — Hors d'une livraison, une forge muette ne conclut rien et n'arrête rien

- **Statut** : Validé
- **Règle** : Si la forge ne répond pas quand nunki demande où en est une mission poussée, hors d'une livraison par nunki, alors le système ne doit rien conclure, et redemander sans plafond.
- **Critère de conformité** : la mission n'est tenue ni pour fusionnée, ni pour fermée. Ce n'est jamais un problème majeur, puisque rien n'est bloqué. Le suivi dit depuis quand la forge se tait. Pendant une livraison par nunki, le silence suit BR-199, avec son plafond.
- **Exemples** :
  - BR-309.E1 (échec) — Étant donné la forge qui ne répond pas, quand nunki demande où en est « m1 », alors rien n'est tenu pour fusionné ni fermé, et le suivi dit depuis quand la forge se tait.
  - BR-309.E2 (nominal) — Étant donné la forge qui répond de nouveau après un long silence, et la pull request de « m1 » fusionnée entre-temps, quand nunki redemande, alors « m1 » est fusionnée.
- **Source** : reprise de BR-287, coupée. *Proposition IA* de l'analyste métier, lot M (2026-12-22), d’après la relecture critique. BR-199 (le silence n'est pas une réponse).
- **Justification** : un silence n'est pas une réponse, et une mission déjà poussée n'attend rien de nunki.
- **Priorité** : Must — relâchée, une mission serait dite fermée ou fusionnée sur un silence.
- **Cas d'utilisation** : UC-15, UC-24

### BR-198 — Une seule fusion à la fois par branche cible

- **Statut** : Validé
- **Règle** : Le système ne doit fusionner qu'une mission à la fois dans une même branche cible.
- **Critère de conformité** : les missions prêtes à fusionner dans une même branche cible passent l'une après l'autre, dans l'ordre où elles sont prêtes. La suivante ne demande sa fusion qu'une fois la précédente fusionnée, ou sortie de la livraison. Sa base a alors avancé : la forge met sa branche à jour (BR-205), et la mission garde son tour jusqu'à sa fusion, checks de la mise à jour compris. Seule une fusion faite par un autre que nunki peut encore faire avancer la base à ce moment. Une mission qui ouvre un lot de correction quitte son tour. Deux branches cibles différentes ne s'attendent pas. L'envoi des lots ne prend pas de tour : il ne touche pas la branche cible.
- **Exemples** :
  - BR-198.E1 (nominal) — Étant donné « m1 » et « m2 » prêtes à fusionner dans « b1 », « m1 » la première, quand nunki fusionne dans « b1 », alors « m1 » est fusionnée, puis seulement « m2 » demande sa fusion.
  - BR-198.E2 (limite) — Étant donné « m1 » prête à fusionner dans « b1 », et « m3 » dans « b2 », quand nunki fusionne, alors aucune n'attend l'autre.
  - BR-198.E3 (limite) — Étant donné « m2 » dont la forge vient de mettre la branche à jour après la fusion de « m1 », et « m4 » prête à fusionner dans « b1 », quand les checks de « m2 » se jouent, alors « m4 » attend que « m2 » soit fusionnée, ou sortie de la livraison.
- **Source** : *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : la file de fusion, « Les fusions passent une à une, par branche cible » (SRC-2 « En bref » 9, § 4.5). Décideur, 2026-12-22, Q2.36 a. *Révisée le 2026-12-22* (décideur, Q2.43 a) : OD-5 est tranchée ; garder son tour pendant la mise à jour est une *proposition IA*. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : le tour ne vaut que pour la fusion de la fonctionnalité.
- **Justification** : deux missions fusionnées ensemble entreraient chacune sur une base que ses checks n'ont pas vue.
- **Priorité** : Must — relâchée, deux missions fusionnées ensemble mettraient dans la branche cible un code que personne n'a vérifié en entier : irrattrapable.
- **Cas d'utilisation** : UC-23

### BR-199 — Une forge qui ne répond pas fait attendre, jamais fusionner

- **Statut** : Validé
- **Règle** : Si la forge ne répond pas, ou que ses checks ne concluent pas, alors le système doit attendre puis réessayer, sans rien lire comme une réponse.
- **Critère de conformité** : une réponse absente n'est jamais lue comme un check vert, une pull request fusionnée ou non fusionnée, ni un envoi fait. L'attente est écrite dans l'état de la mission, et le moniteur la rappelle à l'échéance (BR-118) ; elle ne tient pas le slot. Quand la forge ne répond pas, le système réessaie à un rythme croissant, pendant [seuil à fixer] au plus depuis la première absence de réponse d'affilée. Quand la forge répond qu'un check est encore en cours, ou ne le montre pas encore, le système attend qu'il conclue, pendant [seuil à fixer] au plus depuis qu'il attend ce check. Ces valeurs relèvent d'OD-43. Ces plafonds courent chaque fois que la forge est seule à empêcher la mission d'avancer : un lot qui attend les checks du précédent (BR-339), la base à intégrer, même sans livraison déclarée (BR-330), la livraison par nunki. Tant qu'un lot avance, ou une fois la mission poussée hors d'une livraison par nunki, une forge muette n'arrête rien (BR-309). Au-delà de l'un ou l'autre plafond, c'est une panne que nunki ne sait pas lever seul : un problème majeur (BR-180), qui nomme ce que la mission attend, et le check s'il y en a un. Sa cause est un incident technique, et le geste du décideur ne compte pas pour une intervention (BR-181).
- **Exemples** :
  - BR-199.E1 (nominal) — Étant donné la forge qui ne répond pas, puis répond au deuxième essai, quand nunki attend les checks de « m1 », alors il reprend, et rien n'a été lu comme vert entre-temps.
  - BR-199.E2 (limite) — Étant donné un check exigé qui n'a pas conclu, et dont le plafond d'attente n'est pas atteint, quand nunki attend, alors il attend encore, et ne fusionne rien.
  - BR-199.E3 (échec) — Étant donné la forge qui ne répond plus d'affilée jusqu'à son plafond d'attente, quand le plafond passe, alors c'est un problème majeur, rien n'est fusionné, et le geste du décideur ne compte pas pour une intervention.
  - BR-199.E4 (échec) — Étant donné le check « lint », déclaré pour les lots, que la forge ne lance jamais sur la pull request de « L1 », quand son plafond passe, alors c'est un problème majeur qui nomme « lint », et « L2 » n'est pas lancé.
  - BR-199.E5 (échec) — Étant donné « m1 », sans livraison déclarée, ses lots terminés, et la forge muette quand il faut intégrer la base, quand le plafond passe, alors c'est un problème majeur.
- **Source** : par analogie, BR-19 (le silence du moteur de conteneurs n'est jamais une réponse) et BR-97 (le rythme et le plafond de l'attente d'un harnais en panne, SRC-1 § 4.3). Aucune source ne chiffre l'attente de la forge, ni le plafond d'un check encore en cours : [seuil à fixer] (OD-43). Le lot B proposait le rythme et le plafond de BR-97 par analogie ; l'orchestrateur les a retirés, faute de source (2026-12-22). Décideur, 2026-12-22, Q2.37 a (une panne que nunki ne sait pas lever seul). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : où valent les plafonds. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : le plafond ne court pas pendant qu'un lot avance. *Révisée le 2026-12-27* (décideur, OD-58 b) ; *Proposition IA* de l'analyste métier, lot R (2026-12-27), d'après la relecture critique (S7) : le plafond court partout où la forge seule bloque.
- **Justification** : une forge qui se tait n'a rien dit. Lire son silence comme un vert ferait fusionner sans preuve ; l'attendre sans fin ferait attendre la mission en silence.
- **Priorité** : Must — relâchée, nunki fusionnerait sur un silence de la forge, ou attendrait sans fin sans le dire.
- **Cas d'utilisation** : UC-14, UC-23

### BR-200 — Un check rouge ouvre un lot de correction

- **Statut** : Validé
- **Règle** : Si, dans une livraison par nunki qui va jusqu'à la fusion, un check exigé est rouge sur la tête de la pull request de la fonctionnalité, alors le système doit ouvrir un lot de correction.
- **Critère de conformité** : le lot a pour cause le nom du check et ce que la forge en dit, portés au fichier de suivi (BR-332). Il compte dans la borne des lots de correction ; la borne atteinte, c'est un problème majeur (BR-333, BR-180). La mission est vérifiée de nouveau, puis livrée : le lot de correction part avec sa pull request, et celle de la fonctionnalité, retrouvée, reçoit le nouveau commit vérifié, par une simple avance (BR-165). Rien n'est fusionné tant qu'un check exigé est rouge. Un check rouge pour le seul risque que le décideur a accepté n'ouvre pas de lot (BR-311), ni un check dont l'agent arbitre a écarté la cause (BR-348). Quand la livraison s'arrête à la pull request, nunki n'attend aucun check exigé et ne renvoie rien seul : le suivi montre le check rouge (BR-308), et celui qui fusionne peut renvoyer la mission (UC-21).
- **Exemples** :
  - BR-200.E1 (nominal) — Étant donné une livraison déclarée jusqu'à la fusion, le check exigé « tests » rouge sur « f1 », tête de la pull request de la fonctionnalité de « m1 », et aucun lot de correction encore, quand nunki le lit, alors le lot de correction « C1 » s'ouvre, avec « tests » pour cause, et rien n'est fusionné.
  - BR-200.E2 (échec) — Étant donné la même livraison, « tests » rouge sur « f1 », et la borne des lots de correction atteinte, quand nunki le lit, alors c'est un problème majeur, et rien n'est fusionné.
  - BR-200.E3 (limite) — Étant donné la même livraison, « tests » vert sur « f1 », puis rouge sur « u1 », que la forge a fait de « f1 » et de la base, quand nunki le lit, alors « C1 » s'ouvre au-dessus de « u1 », avec « tests » pour cause.
  - BR-200.E4 (limite) — Étant donné « m1 », dont la livraison déclarée s'arrête à la pull request, et « tests » rouge sur sa tête, quand nunki le lit, alors aucun lot de correction ne s'ouvre, et le suivi montre « tests » rouge.
- **Source** : par analogie, BR-108 (un rouge renvoie la mission au codeur, en volet) ; décideur, 2026-12-21, Q2.34 (principe). *Proposition IA*. *Proposition de SRC-2*, écartée par Q2.43 a : une CI rouge après correction arrête la mission, et après une mise à jour de la branche par la forge, tout problème l'arrête (SRC-2 § 4.5, § 4.7). *Révisée le 2026-12-22* (décideur, Q2.43 a) : le check rouge après une mise à jour par la forge. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : la livraison qui s'arrête à la pull request. *Révisée aussi* par Q2.64 a (décideur, 2026-12-22) : le check rouge pour un risque accepté. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après BR-332 : un lot de correction, et non un volet. *Révisée le 2026-12-27* (décideur, Q2.103 b) : la cause écartée.
- **Justification** : un check rouge est un rouge comme un autre. Le codeur le corrige sans que personne ne soit appelé.
- **Priorité** : Should — relâchée, un check rouge serait un problème majeur, et le décideur serait appelé : coûteux, mais visible.
- **Cas d'utilisation** : UC-23

### BR-311 — Un check rouge pour le seul risque accepté arrête la mission, sans lot de correction

- **Statut** : Validé
- **Règle** : Si un check que la livraison par nunki attend n'est rouge que pour un avis de vulnérabilité dont le décideur a accepté le risque (BR-296), alors le système doit arrêter la mission sur un problème majeur, sans ouvrir de lot de correction.
- **Critère de conformité** : le système ne le conclut que si ce que la forge dit du check nomme cet avis, et ne nomme aucune autre cause. S'il ne sait pas pourquoi le check est rouge, ou s'il y a une autre cause, la règle ordinaire vaut : un lot de correction (BR-200, BR-345). Aucun lot de correction n'est ouvert, et rien n'est fusionné. La remise nomme le check, l'avis et l'acceptation, et dit ce qui lève la cause : que la CI du projet admette ce risque, ou que le décideur retire son acceptation ; le constat suit alors BR-280. nunki ne change jamais la CI du projet. Une fois la mission reprise, le système relit le check (BR-257). Un check que la livraison n'attend pas n'arrête rien : le suivi le montre (BR-308).
- **Exemples** :
  - BR-311.E1 (nominal) — Étant donné une livraison déclarée jusqu'à la fusion, le risque de « v-1 » accepté par le décideur, et le check exigé « audit » rouge sur « c3 » pour le seul « v-1 », quand nunki lit les checks de « m1 », alors « m1 » est rendue sur un problème majeur qui nomme « audit » et « v-1 », et aucun lot de correction ne s'ouvre.
  - BR-311.E2 (limite) — Étant donné « audit » rouge pour « v-1 », accepté, et pour « v-2 », qui ne l'est pas, quand nunki le lit, alors un lot de correction s'ouvre.
  - BR-311.E3 (échec) — Étant donné « audit » rouge, sans que la forge dise pourquoi, quand nunki le lit, alors un lot de correction s'ouvre, avec « audit » pour cause.
- **Source** : décideur, 2026-12-22, Q2.64 a (« un problème majeur, sans volet dépensé »). *Proposition IA* de l'analyste métier, lot N (2026-12-22) : ce qui établit que le risque accepté est la seule cause, et les suites. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après BR-332 : un lot de correction, et non un volet. *Révisée le 2026-12-27* : *Proposition IA* de l'analyste métier, lot R (2026-12-27), d'après OD-58 b : les checks des lots.
- **Justification** : le codeur ne peut pas corriger une faille sans correctif. Le relancer dépenserait chaque lot de correction pour rien.
- **Priorité** : Should — relâchée, les lots de correction s'épuisent, puis c'est un problème majeur : coûteux, mais visible.
- **Cas d'utilisation** : UC-23, UC-28

### BR-201 — Une fusion que la forge refuse, et qu'aucun lot de correction ne lève, est un problème majeur

- **Statut** : Validé
- **Règle** : Si la forge refuse la fusion pour une raison qu'aucun lot de correction ne lève, alors le système doit arrêter la mission sur un problème majeur.
- **Critère de conformité** : une telle raison est, par exemple, une protection de la branche cible qui exige l'accord d'un humain, ou une méthode de fusion que la forge ne permet pas sur cette branche. C'est un cas que les règles déclarées d'avance ne couvrent pas (BR-180). La remise nomme la pull request, la raison de la forge, et ce que l'arbitre humain peut faire (BR-181). Les pull requests restent ouvertes, le push reste fait, et rien n'est fusionné. Le système ne contourne jamais une protection de la forge. Un refus pour un check rouge ouvre un lot de correction (BR-200), sauf BR-311 et BR-348 ; un refus pour un conflit avec la base aussi (BR-206), et un refus parce que la base a avancé est une mise à jour (BR-205). La règle est le repli de BR-208 : la forge a changé depuis la dernière vérification, ou n'a pas dit ce qu'elle exige.
- **Exemples** :
  - BR-201.E1 (nominal) — Étant donné une branche cible dont la protection exige l'accord d'un humain depuis la dernière vérification, quand nunki demande la fusion de « m1 », alors la forge refuse, c'est un problème majeur qui nomme cette raison, et la pull request reste ouverte.
  - BR-201.E2 (limite) — Étant donné la forge qui refuse la fusion de « m1 » pour un check exigé rouge, quand nunki lit le refus, alors un lot de correction s'ouvre, et ce n'est pas un problème majeur.
- **Source** : décideur, 2026-12-22, Q2.36 a (« Il ne t'appelle que sur un problème majeur ») et Q2.37 a. *Proposition IA*. *Proposition de SRC-2*, gardée (décideur, 2026-12-22, Q2.74 a) : une forge qui refuse la fusion arrête la mission (SRC-2 § 4.7). *Révisée le 2026-12-22* (décideur, Q2.43 a, Q2.45 a) : le conflit va au codeur, et BR-208 vérifie d'avance. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après BR-332 : un lot de correction, et non un volet.
- **Justification** : nunki ne sait pas lever un refus qui demande un humain. L'attendre en silence, ou passer outre, serait pire que d'appeler le décideur.
- **Priorité** : Must — relâchée, la mission attendrait sans fin une fusion refusée, sans que rien ne le dise, ou nunki chercherait à passer outre la forge.
- **Cas d'utilisation** : UC-23

### BR-202 — Chaque pull request dit les décisions prises sur ce qu'elle porte

- **Statut** : Validé
- **Règle** : Quand le système ouvre une pull request de la mission, il doit y écrire chaque décision prise sur ce qu'elle porte, avec son auteur.
- **Critère de conformité** : la pull request d'un lot dit les décisions prises sur ce lot ; celle de la fonctionnalité dit celles qu'aucune pull request de lot ne porte, et renvoie à celles des lots pour les autres. La note des décisions vient après la note des écarts, avant la section de sécurité ; elle n'est pas écrite quand aucune décision n'a été prise. Elle dit chaque survivant tranché, avec son fichier et son issue : équivalent, accepté tel quel ou à traiter ; chaque proposition d'équivalence ratifiée ou refusée ; chaque problème majeur, et la décision humaine qui l'a suivi. Chaque décision porte son auteur : un humain nommé, « nunki, sur l'avis de l'agent arbitre », ou nunki seul (BR-139, BR-177). Quand aucun constat n'est tu, sa raison est citée ligne à ligne, chaque caractère de contrôle rendu visible, comme le rapport de sécurité (BR-167). Les levées de constats sont dites dans la section de sécurité (BR-167), et les renvois forcés dans la note des écarts (BR-154) : la note des décisions ne les répète pas. Dès qu'un constat de la mission est tu, la note ne cite aucune raison, quel qu'en soit le sujet : chaque décision dit son genre, son objet, son auteur et sa date, et que sa raison est au fichier de suivi. L'objet d'une décision sur un constat est tu aussi (BR-168). Une décision prise sur ce qu'a rendu l'agent code reviewer ou l'agent QA (BR-314, BR-321), ou sur un check rouge (BR-348), y est dite sans citer son texte. La note vient de l'état de nunki, jamais d'un fichier qu'un agent écrit. À chaque mise à jour d'une pull request ouverte, elle est écrite de nouveau ; une décision retirée y est dite retirée, par qui et quand (BR-292).
- **Exemples** :
  - BR-202.E1 (nominal) — Étant donné « m1 » sans aucun constat tu, dont le survivant « m-7 », de « L1 », a été jugé équivalent par nunki, sur l'avis de l'agent arbitre, avec sa raison, quand la pull request de « L1 » s'ouvre, alors la note des décisions dit « m-7 », son fichier, « équivalent », son auteur et sa raison.
  - BR-202.E4 (limite) — Étant donné la même décision sur « m-7 », et un constat de « m1 » tu, quand la pull request de « L1 » s'ouvre, alors la note dit « m-7 », son fichier, « équivalent » et son auteur, sans la raison, qui est au fichier de suivi.
  - BR-202.E2 (limite) — Étant donné « L2 », sur lequel aucune décision n'a été prise, quand sa pull request s'ouvre, alors il n'y a pas de note des décisions.
  - BR-202.E3 (limite) — Étant donné aucun constat tu, et une raison de l'agent arbitre qui porte un caractère de contrôle, quand la note la cite, alors ce caractère paraît visible, et la ligne reste dans la citation.
- **Source** : décideur, 2026-12-21, Q2.34, précisée le 2026-12-22 (« chaque décision est écrite dans la pull request ») ; BR-177 (« Ce que la pull request publie de ces décisions relève de la livraison »). Décideur, 2026-11-29, Q1.29 a, et SH-9 : la pull request est publique. *Révisée le 2026-12-22* (décideur, Q2.44 a) : aucune raison d'agent n'est citée quand nunki ne publie que ce qu'il écrit. *Proposition IA* : la note, sa place, et ce qu'elle ne répète pas. *Révisée le 2026-12-22* (décideur, Q2.54 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la part de nunki vaut aussi pour la mise à jour. *Révisée le 2026-12-22* (décideur, Q2.66 a) ; *Proposition IA* de l'analyste métier, lot O (2026-12-22) : aucune raison n'est citée dès qu'un constat est tu. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : une note par pull request. *Révisée le 2026-12-27* (décideur, Q2.103 b) : le check rouge dont la cause a été écartée.
- **Justification** : sans le décideur, la pull request est le seul endroit où un lecteur voit ce que nunki a décidé en son nom, et sur l'avis de qui (BO-4).
- **Priorité** : Must — relâchée, une équivalence ou un survivant accepté au nom du décideur entrerait dans la branche cible sans que la pull request le dise : silencieux.
- **Cas d'utilisation** : UC-22, UC-23

### BR-203 — Pendant une livraison par nunki, le push du décideur est refusé

- **Statut** : Validé
- **Règle** : Tant que le système livre seul une mission, il doit refuser le push que le décideur ordonne pour elle, et nommer la livraison en cours.
- **Critère de conformité** : la livraison commence quand le premier lot terminé est pris par la livraison déclarée ; elle finit à la fusion de la fonctionnalité, ou quand elle s'arrête. Elle tient le slot quand elle rapatrie un commit et quand elle fusionne (BR-17) ; entre les deux, l'état de la mission la dit en cours. Le refus dit l'étape de la livraison. Pour reprendre la main, le décideur retient la mission (UC-17) : la livraison s'arrête avant la fusion (BR-195), et il peut pousser lui-même la mission une fois vérifiée (UC-22). Ce push met fin à la livraison par nunki, et la fusion revient au décideur (BR-285, BR-157). S'il lève la retenue sans avoir poussé, nunki reprend la livraison (BR-196).
- **Exemples** :
  - BR-203.E1 (nominal) — Étant donné « m1 » dont nunki attend les checks, quand le décideur ordonne de la pousser, alors son push est refusé, et nomme la livraison en cours et son étape.
  - BR-203.E2 (limite) — Étant donné « m1 » dont la livraison s'est arrêtée à la pull request, quand le décideur ordonne de la pousser, alors son push n'est pas refusé pour elle.
- **Source** : BR-17 (« la livraison de la mission à la forge » est un geste qui change l'état du slot), étendue à l'attente des checks ; décideur, 2026-12-22, Q2.36 a. *Proposition IA*. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : ce que devient la livraison quand le décideur pousse. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la livraison commence au premier lot.
- **Justification** : deux livraisons d'une même mission, l'une du décideur et l'autre de nunki, ne diraient plus qui a livré, ni qui fusionne.
- **Priorité** : Should — relâchée, le push du décideur doublerait celui de nunki ; rien ne partirait deux fois (BR-165), mais qui livre ne se lirait plus : coûteux, mais visible.
- **Cas d'utilisation** : UC-22, UC-23

### BR-285 — Après une fermeture sans fusion, ou un push du décideur, nunki ne livre plus seul la mission

- **Statut** : Validé
- **Règle** : Si une pull request de la mission a été fermée sans fusion, ou si le décideur a poussé la mission lui-même, alors le système ne doit plus rien envoyer ni fusionner seul pour elle.
- **Critère de conformité** : fermer une seule pull request de la stack suffit. La livraison par nunki de cette mission est finie, et elle ne reprend pas : ni quand une retenue est levée, ni quand la mission est de nouveau vérifiée après un renvoi, un retrait ou un recadrage. Les lots encore à faire continuent, sans être envoyés. Chaque envoi suivant est ordonné par le décideur (BR-157), et la fusion lui revient. Le push qu'il ordonne ouvre les pull requests qui manquent ; nunki ne rouvre jamais l'ancienne. Un push refusé avant l'envoi n'est pas un push : la livraison reste à nunki. Un push ordonné sur un commit que nunki avait déjà envoyé compte, même si rien de plus ne part (BR-165). Une pull request que la forge ou nunki ferme à la fusion de la fonctionnalité n'est pas une fermeture sans fusion (BR-343). La règle ne vaut pas pour une livraison qui s'est arrêtée à la pull request comme déclaré : après un renvoi, nunki avance encore la stack (BR-264). Mettre à jour les parts de nunki dans une pull request encore ouverte, après le retrait d'une décision, n'est ni un envoi ni une fusion, et nunki le fait encore (BR-292). L'état de la mission dit pourquoi nunki ne livre plus, et la mission vérifiée attend l'ordre du décideur, qui en est prévenu (BR-209).
- **Exemples** :
  - BR-285.E1 (nominal) — Étant donné la pull request de « L1 » de « m1 » fermée sans fusion pendant « L2 », quand « m1 » est vérifiée, alors « L2 » n'est pas envoyé, et le décideur est prévenu que « m1 » attend son ordre.
  - BR-285.E2 (limite) — Étant donné « m1 » que nunki livrait, retenue puis poussée par le décideur, quand la retenue est levée et que les checks sont verts, alors nunki ne la fusionne pas.
  - BR-285.E3 (échec) — Étant donné « m1 » retenue pendant sa livraison, et un push du décideur refusé pour un jeton absent, quand la retenue est levée, alors la livraison par nunki reprend.
- **Source** : BR-157 (la fusion d'une mission que le décideur pousse reste à lui), BR-196 (nunki ne rouvre pas ce qu'un humain a fermé) et BR-203. *Proposition IA* de l'analyste métier, lot K (2026-12-22). *Révisée le 2026-12-22* (décideur, Q2.54 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la mise à jour du texte publié. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : chaque pull request de la stack.
- **Justification** : un humain a dit non, ou a repris la main. Livrer encore seul passerait outre son geste.
- **Priorité** : Must — relâchée, nunki fusionnerait ce qu'un humain a refusé ou repris : irrattrapable.
- **Cas d'utilisation** : UC-21, UC-22, UC-23

### BR-205 — Une base qui a avancé sans conflit est fusionnée dans la branche par la forge

- **Statut** : Validé
- **Règle** : Si la base d'une mission a avancé sans conflit quand nunki en vient à fusionner la fonctionnalité, alors le système doit faire mettre sa branche à jour par la forge, sans rebase, avant de la fusionner.
- **Critère de conformité** : le système relit la base quand le tour de la mission vient, puis juste avant de demander la fusion. Seule la branche de la fonctionnalité est mise à jour, jamais celle d'un lot. La mise à jour se demande sur le commit jugé, et aucun commit existant n'est réécrit. Le système vérifie que le commit que la forge a fait est le commit jugé plus la base, et rien d'autre ; sinon, rien n'est fusionné, et c'est un problème majeur (BR-194). Il garde ce commit, et la base qu'il porte, dans l'état de la mission. Les checks exigés doivent être verts sur ce nouveau commit (BR-193) : ce sont eux qui prouvent la mission sur sa nouvelle base. Les portes et les verdicts restent ceux du commit jugé. La mission garde son tour (BR-198). Si la base avance encore avant la fusion, la mise à jour se refait, [seuil à fixer] fois au plus pour une livraison (OD-44) ; au-delà, c'est une borne d'essais atteinte, un problème majeur (BR-180). Une réponse absente de la forge n'est jamais lue comme une mise à jour faite (BR-199).
- **Exemples** :
  - BR-205.E1 (nominal) — Étant donné « m1 » jugée sur « c3 », et sa base « b1 » qui a avancé sans conflit, quand nunki en vient à fusionner, alors la forge fait « u1 » de « c3 » et de « b1 », et nunki fusionne une fois les checks exigés verts sur « u1 ».
  - BR-205.E2 (limite) — Étant donné les checks verts sur « c3 », et pas encore conclus sur « u1 », quand nunki en vient à fusionner, alors il attend, et rien n'est fusionné.
  - BR-205.E3 (échec) — Étant donné « u1 » qui porte un changement qui n'est ni de « c3 » ni de « b1 », quand nunki le vérifie, alors rien n'est fusionné, et c'est un problème majeur.
  - BR-205.E4 (limite) — Étant donné la branche de « m1 » mise à jour autant de fois que la borne le permet, quand la base avance encore, alors c'est un problème majeur, et la pull request reste ouverte.
- **Source** : décideur, 2026-12-22, Q2.43 a (« sans conflit, la forge met la branche à jour, sans rebase, et nunki exige les checks verts sur ce nouveau commit avant de fusionner »). *Proposition de SRC-2*, reprise (SRC-2 « Nouveau dans ce brouillon » 2, § 4.5). SRC-1 § 4.4, porte 2, laissait le conflit à l'humain, et la branche telle quelle. *Proposition IA* : la vérification du commit que la forge fait vient de BR-194 ; la borne des mises à jour, qu'aucune source ne chiffre. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la branche de la fonctionnalité seule.
- **Justification** : deux missions menées en parallèle ont toujours ce cas (BR-198). La forge prouve l'ensemble par ses checks, sans rejouer la mission ni appeler personne.
- **Priorité** : Must — relâchée, la branche cible recevrait un code qu'aucun check n'a vu sur sa vraie base, ou chaque mission menée en parallèle attendrait un humain.
- **Cas d'utilisation** : UC-23

### BR-206 — Un conflit avec la base ouvre un lot de correction, qui l'intègre

- **Statut** : Validé
- **Règle** : Si la base d'une mission a avancé avec un conflit quand nunki en vient à la fusionner, alors le système doit ouvrir un lot de correction qui commence par intégrer cette base.
- **Critère de conformité** : le lot a pour cause le conflit et les fichiers qu'il touche (BR-332). L'intégration se fait comme en BR-330 : nunki apporte la base au slot, le codeur résout le conflit, sans rebase (BR-169), et aucun agent n'atteint la forge. Le lot compte dans la borne ; la borne atteinte, c'est un problème majeur (BR-333, BR-180). La base intégrée devient celle de la mission, et elle est gardée dans son état. La porte de périmètre juge ce que la branche change par rapport à cette base : les commits que la base apporte ne sont pas ceux de l'agent, même sur un chemin refusé. La spécification figée et le rendu approuvé des services restent ceux du démarrage. Tout est vérifié de nouveau, l'agent QA et le contrôle complet compris (BR-332). Un nouveau conflit, plus tard, est un nouveau lot de correction. La pull request de la fonctionnalité est retrouvée (BR-165). Quand la livraison s'arrête à la pull request, nunki ne renvoie rien seul : le suivi montre le conflit (BR-308). Si un humain renvoie la mission pour ce conflit (UC-21), tout ce qui précède vaut de même.
- **Exemples** :
  - BR-206.E1 (nominal) — Étant donné « m1 » vérifiée, et sa base qui a avancé sur les mêmes lignes, quand nunki en vient à fusionner, alors le lot de correction « C1 » s'ouvre, avec le conflit pour cause, et rien n'est fusionné.
  - BR-206.E2 (limite) — Étant donné la base intégrée par « C1 », qui apporte un changement sur un chemin refusé à « m1 », quand la porte de périmètre se joue, alors ce changement ne la rend pas rouge.
  - BR-206.E3 (échec) — Étant donné le même conflit, et la borne des lots de correction atteinte, quand nunki le lit, alors c'est un problème majeur, et la pull request reste ouverte.
- **Source** : décideur, 2026-12-22, Q2.43 a (« sur conflit, le codeur fusionne la base dans sa branche, en volet, et tout est revérifié »). SRC-1 § 4.4, porte 2, disait que l'humain résout le conflit : la règle s'en écarte par Q2.43 a dans une livraison par nunki. *Proposition IA* : la base apportée au slot, et ce que juge la porte de périmètre après la fusion. *Révisée le 2026-12-22* (décideur, Q2.50 a) : la fusion a son tour de sécurité quand les tours sont épuisés (BR-204, qui remplace BR-224). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : la livraison qui s'arrête à la pull request. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après BR-330 et BR-332 : un lot de correction, et non un volet ; plus de tours.
- **Justification** : un conflit demande un choix sur le code, et ce choix se vérifie comme tout le reste. Personne n'est appelé tant que la borne n'est pas atteinte.
- **Priorité** : Must — relâchée, un conflit résolu sans être vérifié entrerait dans la branche cible, ou chaque conflit attendrait un humain.
- **Cas d'utilisation** : UC-14, UC-23

### BR-338 — Chaque lot terminé a sa pull request, posée sur celle du lot précédent

- **Statut** : Validé
- **Règle** : Quand un lot terminé est envoyé, le système doit ouvrir sa pull request vers la branche du lot précédent.
- **Critère de conformité** : celle du premier lot vise la branche de la fonctionnalité, que nunki met d'abord sur la forge au commit d'où part la mission. Celle d'un lot de correction vise la branche du dernier lot parti ; elle montre aussi ce qui s'est posé entre les deux, l'intégration de la base et les tests de l'agent QA, et une note de nunki le dit. Un lot ne part jamais avant celui d'en dessous. Un lot non terminé n'a pas de pull request (BR-328). Tant qu'un constat de sécurité de la mission n'est ni corrigé ni levé, aucun lot ne part : il attend. Le constat d'un lot en cours est corrigé quand le contrôle de ce lot, rejoué, ne le rapporte plus. Celui d'un lot terminé, ou du contrôle complet, est corrigé quand ni le contrôle du lot de correction ni le contrôle complet joué ensuite ne le rapportent : ce lot de correction attend donc le contrôle complet. Un constat trouvé une fois des lots partis n'est pas dit dans leurs pull requests (BR-168). Chaque envoi et chaque ouverture sont écrits dans l'état de la mission (BR-196).
- **Exemples** :
  - BR-338.E1 (nominal) — Étant donné « L1 » et sa pull request, et « L2 » terminé, quand nunki envoie « L2 », alors sa pull request vise la branche de « L1 ».
  - BR-338.E2 (limite) — Étant donné « L1 », premier lot de « m1 », terminé, quand nunki l'envoie, alors sa pull request vise la branche de la fonctionnalité, restée au commit d'où part « m1 ».
  - BR-338.E3 (échec) — Étant donné « L2 » terminé, et « L1 » que la forge n'a pas encore reçu, quand nunki en vient à « L2 », alors « L2 » attend, et n'a pas de pull request.
  - BR-338.E4 (échec) — Étant donné « L2 » terminé et pas encore parti, et un constat de « m1 » ni corrigé ni levé, quand nunki en vient à l'envoyer, alors rien ne part.
  - BR-338.E5 (limite) — Étant donné la levée d'un constat de « L1 », terminé, retirée par un humain, et le lot de correction « C1 » terminé, quand ni le contrôle de « C1 » ni le contrôle complet ne rapportent ce constat, alors il est corrigé, et les lots retenus partent.
- **Source** : décideur, 2026-12-22, Q2.91 (« une pull request par lot ») et Q2.93 c (« la pull request d'un lot n'est créée qu'une fois le lot vert, posée sur la précédente »). *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la cible du premier lot et d'un lot de correction, et l'attente sur un constat ouvert. *Révisée le 2026-12-27* : *Proposition IA* de l'analyste métier, lot R (2026-12-27), d'après la relecture critique (S2) : quand le constat d'un lot terminé est corrigé.
- **Justification** : un lecteur relit un lot à la fois, et chaque pull request ne montre que ce que son lot apporte.
- **Priorité** : Must — relâchée, un lot rouge, ou une faille connue et ouverte, serait publié : irrattrapable.
- **Cas d'utilisation** : UC-22, UC-23

### BR-339 — Le lot suivant n'attend de la forge que les checks déclarés pour les lots

- **Statut** : Validé
- **Règle** : Si le projet déclare des checks pour les lots, alors le système ne doit lancer le lot suivant qu'une fois ces checks verts sur la pull request du lot précédent, sauf un rouge qui ne retient rien (BR-345, BR-348).
- **Critère de conformité** : un projet qui n'en déclare aucun n'attend rien. Le commit du lot est rapatrié avant que le suivant commence : ni redemander à la forge ni attendre ses checks ne tient le slot (BR-17). Le lot reste terminé : l'envoi et les checks viennent après. L'attente vaut dans toute livraison par nunki, même arrêtée à la pull request ; après le dernier lot, l'intégration de la base attend de même. Elle suit les plafonds de BR-199, et un check rouge suit BR-345. Le système n'attend que la forge : un lot qu'il n'envoie pas (BR-190, BR-285), ou qu'il retient pour un constat ouvert (BR-338), ne fait rien attendre, et un rouge en dessous de lui ne retient ni le lot suivant, ni l'intégration de la base. Les checks de ce lot se lisent à son envoi, et la pull request de la fonctionnalité ne s'ouvre qu'une fois qu'ils sont verts, ou que leur rouge ne retient rien. Pour chaque check, seul compte le résultat sur la pull request du lot le plus haut parmi ceux qui sont partis, car ce lot porte tout ce qui est en dessous : plus bas, ni un rouge ni un check sans conclusion ne retient rien, et aucun plafond n'y court. Ces checks ne disent pas jusqu'où nunki livre : par exception à BR-237, un check retiré de la déclaration n'est plus attendu, et un check ajouté ne vaut que pour les missions démarrées ensuite. Rien n'est fusionné tant qu'un lot n'est pas parti (BR-342). Un refus que nunki ne sait pas lever est un problème majeur tout de suite (BR-192) : la mission s'arrête, le lot en cours compris (BR-181).
- **Exemples** :
  - BR-339.E1 (nominal) — Étant donné le check « lint » déclaré pour les lots, et la pull request de « L1 » ouverte, quand « lint » y devient vert, alors le codeur est lancé sur « L2 », et pas avant.
  - BR-339.E2 (nominal) — Étant donné un projet qui ne déclare aucun check pour les lots, « L1 » terminé, et la forge muette, quand « L2 » est dû, alors le codeur est lancé sur « L2 », et nunki redemande à la forge.
  - BR-339.E3 (échec) — Étant donné la forge qui refuse le jeton pour « L1 », pendant « L2 », quand nunki lit ce refus, alors c'est un problème majeur tout de suite, et « L2 » n'est pas mené à sa fin d'abord.
  - BR-339.E4 (limite) — Étant donné « lint » déclaré pour les lots, et le lot de correction « C1 » que nunki retient jusqu'au contrôle complet, quand « C1 » est terminé, alors l'agent QA et le contrôle complet se jouent sans attendre « lint ».
  - BR-339.E5 (limite) — Étant donné « lint » rouge sur « L2 », et « C1 », terminé au-dessus, que nunki retient pour un constat ouvert de « L1 », quand « L3 » est dû, alors « L3 » est lancé, et « lint » se lit sur « C1 » une fois « C1 » parti.
- **Source** : décideur, 2026-12-27, OD-58 b (« il attend ceux que le projet déclare pour les lots »). *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après BR-179 et BR-199 : la forge muette et le refus. *Proposition IA* de l'analyste métier, lot R (2026-12-27) : la fin de la fonctionnalité qui attend de même, le lot que nunki retient, et le changement de la déclaration. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la relecture critique (point 2) : seul compte le lot parti le plus haut. *Révisée le 2026-12-27* (décideur, Q2.103 b) : le rouge dont la cause a été écartée. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27) : le rouge sous un lot retenu, sans quoi « L3 », « C1 » et le constat s'attendraient l'un l'autre. *Révisée le 2026-12-28* (décideur, Q2.104 a) : l'intégration de la base, nommée avec le lot suivant.
- **Justification** : un défaut vu tôt coûte moins cher. Une panne de la forge, elle, ne change rien au code. Un refus vaudra pour chaque lot : mieux vaut le savoir au premier.
- **Priorité** : Must — relâchée, une panne de la forge arrêterait chaque mission à chaque lot, ou le lot suivant se bâtirait sur un défaut que le projet a demandé de voir.
- **Cas d'utilisation** : UC-14, UC-23

### BR-345 — Un check déclaré pour les lots, rouge, ouvre un lot de correction avant le lot suivant

- **Statut** : Validé
- **Règle** : Si un check déclaré pour les lots est rouge sur la pull request du lot le plus haut parmi ceux qui sont partis, alors le système doit ouvrir un lot de correction en haut de la stack, avant de lancer le lot suivant.
- **Critère de conformité** : le lot rouge reste terminé. Le lot de correction a pour cause le nom du check et ce que la forge en dit. Il suit BR-332, et compte dans la borne (BR-333). Le lot suivant attend que les checks déclarés soient verts sur la pull request du lot de correction (BR-339) ; un rouge plus bas ne retient rien et n'ouvre rien. Tant qu'un lot terminé, posé au-dessus, reste à envoyer, un rouge n'ouvre rien : les checks de ce lot diront s'il est corrigé. Si, d'après ce que la forge en dit, le check n'est rouge que pour des tests de l'agent QA dont l'écart a été écarté, il n'ouvre aucun lot et ne retient rien : l'agent QA s'en charge à son passage suivant (BR-332). Un rouge dont l'agent arbitre a écarté la cause non plus (BR-348). Si nunki ne sait pas pourquoi le check est rouge, ou s'il y a une autre cause, un lot de correction s'ouvre, et le codeur peut contester le check (BR-321). Un lot déjà en cours va d'abord à son terme. L'agent QA et le contrôle complet ne se jouent toujours qu'à la fin de la fonctionnalité. Un check rouge pour le seul risque accepté suit BR-311. Après un push que le décideur ordonne, le check se montre seulement (BR-308).
- **Exemples** :
  - BR-345.E1 (nominal) — Étant donné « lint », déclaré pour les lots, rouge sur la pull request de « L1 », et « L2 » pas encore lancé, quand nunki le lit, alors « C1 » s'ouvre au-dessus de « L1 », avec « lint » pour cause, et « L2 » attend que « lint » soit vert sur la pull request de « C1 ».
  - BR-345.E2 (échec) — Étant donné la même mission, et la borne des lots de correction atteinte, quand nunki lit « lint » rouge, alors c'est un problème majeur, et « L2 » n'est pas lancé.
  - BR-345.E3 (limite) — Étant donné « lint » vert sur la pull request de « C1 », et resté rouge sur celle de « L1 », quand « L2 » est dû, alors il est lancé.
  - BR-345.E4 (limite) — Étant donné « L2 » et « C1 », retenus puis partis ensemble, « lint » rouge sur « L2 » et vert sur « C1 », posé au-dessus, quand nunki lit les checks, alors aucun lot de correction ne s'ouvre.
  - BR-345.E5 (limite) — Étant donné « tests », déclaré pour les lots, rouge sur « C1 » pour le seul test « w-4 », dont l'agent arbitre a écarté l'écart, quand nunki le lit, alors aucun lot ne s'ouvre, et l'agent QA est relancé pour corriger ou retirer « w-4 ».
  - BR-345.E6 (limite) — Étant donné « L2 » parti, « C1 » terminé au-dessus et pas encore envoyé, quand nunki lit « lint » rouge sur « L2 », alors aucun lot ne s'ouvre, et « lint » se lit sur « C1 » une fois « C1 » parti.
- **Source** : *Proposition IA* de l'analyste métier, lot R (2026-12-27), d'après OD-58 b (décideur, 2026-12-27) et BR-200. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la relecture critique (point 2) : le lot parti le plus haut, et le test dont l'écart a été écarté. *Révisée le 2026-12-27* (décideur, Q2.103 b) : la cause écartée. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la seconde relecture (T9) : le lot terminé qui reste à envoyer.
- **Justification** : le projet a demandé ce check lot par lot : bâtir le lot suivant sur son rouge perdrait ce qu'il apporte.
- **Priorité** : Should — relâchée, le rouge se verrait à la fin de la fonctionnalité : plus cher à corriger, mais visible.
- **Cas d'utilisation** : UC-14, UC-23

### BR-348 — Un check rouge que le code ne cause pas ne retient aucun lot ; exigé, il bloque toujours la fusion

- **Statut** : Validé
- **Règle** : Tant qu'une décision prise sur l'avis de l'agent arbitre écarte un check rouge, le système ne doit ni ouvrir de lot de correction pour lui, ni lui faire retenir un lot.
- **Critère de conformité** : la cause est écartée quand le codeur a contesté le check, et que l'agent arbitre dit qu'elle n'est pas dans le code (BR-321). Elle quitte alors le lot de correction ; s'il ne lui en reste aucune, il est fermé sans suite (BR-332), et ne compte pas (BR-333). Un check déclaré pour les lots ne retient plus ni le lot suivant, ni l'intégration de la base, ni la pull request de la fonctionnalité. Il n'est jamais lu comme vert : le suivi et les pull requests le disent rouge, avec cette décision (BR-308, BR-202). La décision vaut pour le résultat contesté, que la forge l'explique ou non. Elle vaut aussi pour un résultat venu ensuite, sur une autre pull request de la mission ou rejoué, tant que la forge en dit la même cause. Sinon, c'est un rouge neuf (BR-345, BR-200), que le codeur peut contester à son tour (BR-321). Dans une livraison qui va jusqu'à la fusion, un check exigé, rouge pour une cause écartée sur la pull request de la fonctionnalité, est un problème majeur, sans lot de correction de plus : rien n'est fusionné (BR-193, BR-180). La remise nomme le check, ce que la forge en dit et la raison de l'agent arbitre, et dit de réparer la CI et de rejouer le check ; une fois la mission reprise, le système relit le check (BR-257). Le geste de l'humain compte pour une intervention (BR-181) : nunki ne sait pas dire si la CI est en panne ou mal réglée. nunki ne change jamais la CI du projet.
- **Exemples** :
  - BR-348.E1 (nominal) — Étant donné « lint », déclaré pour les lots, rouge sur « L1 » parce que la CI est en panne, et le codeur de « C1 » qui le conteste, quand l'agent arbitre écarte la cause, alors « C1 » est fermé sans suite, « L2 » est lancé, et le suivi montre « lint » rouge, avec cette décision.
  - BR-348.E2 (limite) — Étant donné la même décision, quand « lint » est rouge sur « L2 » pour la même cause, alors aucun lot de correction ne s'ouvre, et « L3 » est lancé.
  - BR-348.E3 (échec) — Étant donné le check exigé « tests », rouge sur la pull request de la fonctionnalité, quand l'agent arbitre écarte la cause, alors c'est un problème majeur qui nomme « tests », et rien n'est fusionné.
  - BR-348.E4 (limite) — Étant donné la même décision sur « lint », quand « lint » est rouge sur « L2 » pour une autre cause, alors un lot de correction s'ouvre.
- **Source** : décideur, 2026-12-27, Q2.103 b (« ok pour l'agent arbitre »), qui assouplit OD-58 b. *Proposition IA*, lot S (2026-12-27) : ce que dure la décision, le rouge neuf, ce que dit la remise, et le geste compté pour une intervention. H-30 (reconnaître la même cause) reste à vérifier.
- **Justification** : aucun commit ne répare une panne de la CI. Arrêter la mission pour elle appellerait un humain pour un travail sain ; fusionner malgré elle ferait entrer dans la base un code que rien n'a prouvé.
- **Priorité** : Should — relâchée, le codeur épuiserait ses tentatives sur un rouge qu'il ne peut pas corriger, et le décideur serait appelé : coûteux, mais visible.
- **Cas d'utilisation** : UC-14, UC-23

### BR-342 — La base reçoit toute la fonctionnalité, ou rien

- **Statut** : Validé
- **Règle** : Le système ne doit fusionner dans la base que la fonctionnalité entière, en une seule fois.
- **Critère de conformité** : une seule fusion va vers la base : celle de la pull request de la fonctionnalité, sur le commit vérifié (BR-194). Elle n'est demandée qu'une fois tous les lots partis, et les checks exigés verts (BR-193, BR-195). nunki ne fusionne jamais la pull request d'un lot dans la base. Une fusion interrompue laisse la base comme avant, ou avec toute la fonctionnalité ; la reprise le demande d'abord à la forge (BR-196). Le geste exact sur la forge relève d'OD-57.
- **Exemples** :
  - BR-342.E1 (nominal) — Étant donné « m1 » vérifiée sur « f1 », ses trois lots partis, et les checks exigés verts, quand nunki fusionne, alors la base reçoit les trois lots en une seule fois.
  - BR-342.E2 (échec) — Étant donné la fusion de « m1 » demandée, puis la machine qui s'arrête, quand on lit la base, alors elle porte les trois lots, ou aucun.
  - BR-342.E3 (limite) — Étant donné « L1 » et « L2 » partis, et « L3 » en cours, quand les checks de leurs pull requests sont verts, alors rien n'est fusionné dans la base.
- **Source** : décideur, 2026-12-22, Q2.91 (« La stack est fusionnée, et le ticket fermé, seulement quand ce test est vert »). *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : une seule fusion, d'après OD-57.
- **Justification** : la moitié d'une fonctionnalité n'a été jugée par personne, ni l'agent QA ni le contrôle complet.
- **Priorité** : Must — relâchée, la base porterait une fonctionnalité à moitié faite, et chaque mission suivante partirait d'elle.
- **Cas d'utilisation** : UC-23

### BR-343 — Une fois la fonctionnalité fusionnée, nunki ferme son ticket et les pull requests de ses lots

- **Statut** : Validé
- **Règle** : Quand la fonctionnalité d'une mission est fusionnée, le système doit fermer le ticket que son cadre nomme, et les pull requests de ses lots restées ouvertes.
- **Critère de conformité** : la règle vaut quel que soit celui qui a fusionné : le décideur l'a ordonné d'avance, en validant un cadre qui nomme ce ticket. La fusion est d'abord lue sur la forge et gardée (BR-197). Sans ticket au cadre, il n'y a rien à fermer. Les branches restent. Un ticket ou une pull request déjà fermés ne sont pas un échec. Interrompue, la fermeture se rejoue sans rien faire deux fois. Un échec ne défait pas la fusion, et n'est pas un problème majeur : le système redemande jusqu'à l'archivage, qui n'attend pas. Le suivi, puis le compte rendu, disent ce qui reste ouvert ; un humain le ferme alors sur la forge. Une mission abandonnée ne ferme rien (BR-267).
- **Exemples** :
  - BR-343.E1 (nominal) — Étant donné « m1 », dont le cadre nomme le ticket 40, et la pull request de « L2 » encore ouverte, quand la fonctionnalité est fusionnée, alors le ticket 40 et cette pull request sont fermés.
  - BR-343.E2 (échec) — Étant donné la forge qui refuse de fermer le ticket 40, quand nunki le demande, alors « m1 » reste fusionnée, et le suivi dit le ticket 40 ouvert.
  - BR-343.E3 (limite) — Étant donné le ticket 40 déjà fermé par un humain, quand nunki en vient à le fermer, alors rien n'est à signaler.
- **Source** : décideur, 2026-12-22, Q2.91 (« le ticket fermé »). *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : les pull requests des lots, la fusion faite par un autre que nunki, et la suite d'un échec. *Acceptée le 2026-12-27* (décideur, Q2.102) : nunki ferme le ticket et les pull requests des lots.
- **Justification** : le code des lots est dans la base : une pull request laissée ouverte ferait croire qu'il reste à fusionner.
- **Priorité** : Should — relâchée, le décideur ferme le ticket à la main ; rien n'est perdu.
- **Cas d'utilisation** : UC-23, UC-24

### BR-344 — La stack de la forge n'ajoute qu'un lien entre les pull requests des lots

- **Statut** : Validé
- **Règle** : Quand le projet déclare la stack de la forge, le système doit lier les pull requests des lots d'une mission en une seule stack sur la forge.
- **Critère de conformité** : avec ou sans elle, tout le reste est identique : le nombre de pull requests, leur cible, leurs commits, leur texte, leur ordre, et la fusion unique (BR-342). Quels checks la forge lance relève d'elle, et le lien peut le changer (H-28). Sans déclaration, il n'y a pas de lien. Le lien se fait à la deuxième pull request de lot ; chaque lot envoyé ensuite, de correction compris, s'y ajoute. Un seul lot n'est lié à rien, et la pull request de la fonctionnalité n'en fait pas partie. La règle vaut aussi quand le décideur ordonne l'envoi (UC-22). La valeur est celle du démarrage de la mission : un changement, dans un sens ou dans l'autre, vaut pour les missions démarrées ensuite. Elle ne fait pas partie de la livraison déclarée, et ne permet à nunki ni de trancher ni de livrer (BR-190). Après une interruption, le système demande d'abord à la forge si la stack existe, et n'en crée jamais deux (BR-196). Si la forge ne l'offre pas, la refuse ou ne répond pas, alors les pull requests restent telles quelles, la mission continue, et le suivi le dit. L'absence du lien n'est jamais un problème majeur, et ni un lot ni la fusion ne l'attendent, par exception à BR-192 et BR-199 ; le système réessaie à l'envoi suivant. Un check déclaré pour les lots qui ne démarre que par le lien, lui, suit BR-199 quand le lien manque. nunki ne fusionne, ne met à jour et ne réécrit aucune branche par elle (BR-162, BR-169, BR-194, BR-205).
- **Exemples** :
  - BR-344.E1 (nominal) — Étant donné un projet qui la déclare, et la pull request de « L1 » ouverte, quand celle de « L2 » s'ouvre vers la branche de « L1 », alors les deux sont liées en une stack sur la forge.
  - BR-344.E2 (nominal) — Étant donné la même mission dans un projet qui ne la déclare pas, quand « L1 » et « L2 » partent, alors les mêmes pull requests s'ouvrent, avec les mêmes cibles, commits et textes, et aucune n'est liée.
  - BR-344.E3 (échec) — Étant donné un projet qui la déclare, et la forge qui la refuse, quand « L2 » part, alors sa pull request reste ouverte, « L3 » est lancé, et le suivi dit la stack non faite.
  - BR-344.E4 (limite) — Étant donné la machine arrêtée pendant la création de la stack, quand la livraison reprend, alors le système demande à la forge si elle existe, et n'en crée pas une seconde.
- **Source** : décideur, 2026-12-27, Q2.100 (« Il faut pouvoir dire qu'on ne souhaite pas utiliser stack sans que ça remettre en question le fonctionnement de création des PRs »). *Proposition IA* de l'analyste métier, lot R (2026-12-27) : ce qui reste identique, la valeur du démarrage, la reprise, et la suite d'un refus de la forge. H-28 (les droits du jeton, et ce que la forge fait des branches) reste à vérifier. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la relecture critique (point 3) : les checks ne sont pas promis identiques.
- **Justification** : la stack de la mission tient par les cibles des pull requests. Le lien aide à la lire sur la forge, et rien ne repose sur lui.
- **Priorité** : Could (décideur, 2026-12-27, « garde la stack en Could ») — relâchée, un lecteur suit la stack par la cible de chaque pull request ; rien n'est perdu.
- **Cas d'utilisation** : UC-6, UC-22, UC-23

### BR-207 — L'agent arbitre lit le texte de la pull request avant un push par nunki

- **Statut** : Remplacé par BR-341 (2026-12-23, décideur, 2026-12-22, Q2.85 a : personne ne relit plus le texte avant l'envoi)
- **Règle** : Avant d'envoyer seul une mission à la forge, le système doit soumettre à l'agent arbitre le texte de la pull request que les agents ont écrit.
- **Critère de conformité** : l'agent arbitre lit le titre et le texte, avec les constats dont le détail est tu (BR-168). Deux avis sont possibles : « rien à taire », ou « détail trouvé », avec le passage. « Rien à taire » : le texte part tel qu'il est (BR-170). « Détail trouvé » : rien ne part, et la mission retourne au codeur en volet, avec ce passage pour cause (BR-109, BR-192). L'avis est celui que l'agent arbitre a rendu (BR-175), gardé dans l'état de la mission, et il vaut pour ce texte et pour les constats tus à ce moment-là. Si le texte change, ou si un constat de plus est tu, le texte est lu de nouveau avant l'envoi suivant, et avant qu'il remplace celui d'une pull request déjà ouverte (BR-292). Une limite de la mission atteinte n'empêche pas cette lecture (BR-99). Elle a alors son propre plafond, [seuil à fixer] tokens et [seuil à fixer] minutes (OD-55), pour toutes ses tentatives ensemble. Sa dépense compte dans la consommation de la mission, et se montre à part. « Détail trouvé » demande alors un run du codeur, qui ne peut pas partir : la mission est rendue sur cette limite (BR-99). Sans avis, ses tentatives épuisées (BR-176) ou ce plafond atteint, le système ne publie que ce qu'il écrit lui-même : un titre de lui, qui nomme la mission, la note des écarts, la note des décisions et la section de sécurité, sans aucune phrase écrite par un agent. La pull request dit que le texte de la mission n'est pas publié, et pourquoi. Ce n'est pas un problème majeur. Ni l'avis ni le passage trouvé ne sont publiés ; le fichier de suivi les garde. Sur un push que le décideur ordonne, c'est lui qui relit (BR-170).
- **Exemples** :
  - BR-207.E1 (nominal) — Étant donné le texte de « m1 », qui ne décrit aucun constat, quand l'agent arbitre rend « rien à taire », alors nunki envoie « m1 », et le texte est publié inchangé.
  - BR-207.E2 (échec) — Étant donné un constat tu, et le texte de « m1 » qui le décrit, quand l'agent arbitre rend « détail trouvé », alors rien ne part, et « m1 » retourne au codeur en volet, avec ce passage pour cause.
  - BR-207.E3 (limite) — Étant donné l'agent arbitre qui n'a pas rendu d'avis, ses tentatives épuisées, quand nunki livre « m1 », alors la pull request ne porte que ce que nunki écrit lui-même, et dit que le texte de la mission n'est pas publié.
  - BR-207.E4 (limite) — Étant donné le texte de « m1 » que le codeur a changé dans un volet, après l'avis « rien à taire », quand nunki en vient à livrer « m1 », alors l'agent arbitre lit le nouveau texte.
  - BR-207.E5 (limite) — Étant donné « rien à taire » rendu sur le texte de « m1 », puis un constat de plus tu, le texte inchangé, quand nunki en vient à livrer « m1 », alors l'agent arbitre lit ce texte de nouveau.
  - BR-207.E6 (limite) — Étant donné « m1 » vérifiée, et son budget atteint, quand nunki en vient à la livrer, alors l'agent arbitre lit le texte sous le plafond propre à cette lecture, et « m1 » n'est pas rendue pour cette limite.
- **Source** : décideur, 2026-12-22, Q2.44 a (« l'agent arbitre le lit avant le push ; s'il y trouve le détail d'un constat tu, volet au codeur ; sans son avis, nunki ne publie que ce qu'il écrit lui-même »). Elle tranche OD-1. SRC-1 § 4.5 (« La limite, écrite » : « le HQ lit `PR.md` avant un push ») : la règle remplace cette lecture dans une livraison par nunki. *Proposition IA* : ce que contient une pull request que nunki écrit seul. *Révisée le 2026-12-22* (décideur, Q2.54 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : le texte qui remplace celui déjà publié. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot P (2026-12-22), d’après la seconde relecture critique : l'avis lié aux constats tus, et la lecture au-delà d'une limite. Aucune source ne chiffre son plafond.
- **Justification** : un texte publié sur la forge ne se reprend pas. Sans le décideur, quelqu'un d'autre que son auteur doit l'avoir lu.
- **Priorité** : Must — relâchée, le détail d'un constat non corrigé serait publié sans que personne l'ait lu : irrattrapable.
- **Cas d'utilisation** : UC-23

### BR-340 — Toute pull request a quatre parties : What, Why, Changes, Testing

- **Statut** : Validé
- **Règle** : Le système ne doit ouvrir une pull request que si son texte a quatre parties remplies, dans cet ordre : What, Why, Changes, Testing.
- **Critère de conformité** : la règle vaut pour un lot, un lot de correction et la fonctionnalité, que le texte vienne du codeur ou de nunki. Le codeur écrit le titre et le texte de son lot. La porte du livrable les vérifie à la fin du run qui dit le lot fini (BR-91) : le texte est là et se lit, les quatre parties y sont, dans l'ordre et non vides, le corps tient dans la limite de la forge (BR-164), et aucun titre n'annonce une section de sécurité quand le détail est tu (BR-168). Elle ne se joue pas quand le texte du codeur ne sera pas publié (BR-341). Rouge, elle fait une tentative échouée du codeur, et dit ce qui manque. nunki ne juge pas ce que les parties disent. Verte, nunki garde le texte dans son état : c'est cette copie qui part. Ses propres notes viennent après les quatre parties (BR-170). nunki écrit lui-même le texte de la fonctionnalité, depuis son état : le titre de la mission, son objectif et ses critères, ses lots avec leurs pull requests, et le résultat de chaque contrôle.
- **Exemples** :
  - BR-340.E1 (nominal) — Étant donné le texte de « L1 », avec ses quatre parties remplies, quand « L1 » part, alors sa pull request les porte dans l'ordre, puis les notes de nunki.
  - BR-340.E2 (échec) — Étant donné le texte de « L1 » sans partie « Testing », quand le codeur dit « L1 » fini, alors la porte du livrable est rouge, nomme « Testing », et c'est une tentative échouée.
  - BR-340.E3 (échec) — Étant donné « L1 » dit fini sans aucun texte, quand la porte du livrable se joue, alors elle est rouge, et « L1 » n'est pas terminé.
  - BR-340.E4 (limite) — Étant donné une partie « Why » présente et vide, quand la porte se joue, alors elle est rouge, et nomme « Why ».
- **Source** : décideur, 2026-12-23, Q2.95 (« La PR doit respecter le format what, why, change, testing »). *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : la porte qui le vérifie, la tentative échouée, et la place des notes. Remplace BR-166.
- **Justification** : un lecteur trouve la même chose au même endroit dans chaque pull request, et personne ne relit le texte avant l'envoi.
- **Priorité** : Must — relâchée, un texte vide ou incomplet serait publié sans que personne l'ait lu.
- **Cas d'utilisation** : UC-14, UC-22, UC-23

### BR-341 — Une fois le détail d'un constat tu reçu par un agent, rien de ce qu'il écrit ensuite dans ce lot ou à cette étape n'est publié

- **Statut** : Validé
- **Règle** : Une fois qu'un agent a reçu, dans un lot ou à une étape de la fin de la fonctionnalité, le détail d'un constat tu (BR-168), le système ne doit publier aucun mot qu'il y écrit ensuite.
- **Critère de conformité** : la règle vaut quelle que soit la cause de ce qu'il écrit, volets suivants compris. nunki ne rédige rien : il remplit un modèle fixe. Le texte gardé avant reste (BR-340), suivi d'une phrase fixe, et la porte du livrable ne se joue plus pour ce lot. Le message de chaque commit fait ensuite est remplacé par une phrase fixe, après les portes de fin de run et avant les contrôles du lot (BR-91, BR-105, BR-297). Si aucun texte n'avait été gardé, ou si le lot est un lot de correction dont une cause est un constat tu, tout le texte vient du modèle : What est le titre du lot, Why les critères qu'il sert, Changes sa description validée au départ et la phrase fixe, Testing le résultat de chaque contrôle. Un lot de correction n'a ni titre ni description validés : le modèle y met des phrases fixes, et l'objectif de la mission pour Why. Il en va de même d'un lot qui ne cite aucun critère. Le texte écarté reste au compte rendu (BR-270). La règle vaut pour un push que le décideur ordonne aussi. À la fin de la fonctionnalité, où aucun agent n'écrit de texte publié, seuls les messages de commit sont en jeu : ceux que l'agent QA, ou le codeur qui résout un conflit avec la base, fait au même passage après avoir reçu un constat sont remplacés de même, avant que les portes se rejouent, et le verdict de ce run est reporté sur le nouveau commit (BR-105). Les autres lots s'écrivent normalement : aucun de leurs runs n'a reçu ce détail (BR-346).
- **Exemples** :
  - BR-341.E1 (nominal) — Étant donné le texte de « L1 » gardé, puis un constat de sécurité renvoyé au codeur, quand « L1 » part, alors sa pull request porte le texte gardé, la phrase fixe, et rien de ce que le codeur a écrit depuis.
  - BR-341.E2 (limite) — Étant donné le lot de correction « C1 », ouvert pour un constat du contrôle complet et un écart de l'agent QA, quand « C1 » part, alors tout son texte vient du modèle fixe.
  - BR-341.E3 (échec) — Étant donné un commit « c4 » du codeur qui corrige un constat de sécurité, quand son run finit, ses portes de fin de run vertes, alors son message est remplacé par la phrase fixe, et les contrôles du lot ne se jouent qu'ensuite.
  - BR-341.E4 (limite) — Étant donné le constat de « L1 » corrigé, puis un volet pour un survivant, quand le codeur commite « c6 », alors le message de « c6 » est remplacé lui aussi.
  - BR-341.E5 (limite) — Étant donné le commit « w2 », où l'agent QA corrige ce que la sécurité mécanique a trouvé dans son commit « w1 », quand son run finit, ses portes de fin de run vertes, alors le message de « w2 » est remplacé par la phrase fixe, et les portes ne se rejouent qu'ensuite.
- **Source** : décideur, 2026-12-22, Q2.85 a, revue pour ne valoir que pour les constats de sécurité (« 3a mais nunki n'est qu'un outil pas une IA ») ; décideur, 2026-12-27, Q2.99 a. *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : le détail du modèle et de ses phrases fixes (OD-59), et le texte gardé. *Proposition IA* de l'analyste métier, lot R (2026-12-27), d'après la relecture critique (S10) : le moment où le message est remplacé. Remplace BR-207. *Acceptée le 2026-12-27* (décideur, Q2.102) : le modèle fixe vaut aussi après un constat de la sécurité mécanique. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la relecture critique (point 1) : l'agent QA, et le run qui résout un conflit avec la base.
- **Justification** : le codeur connaît alors le détail du constat. Personne ne relit ses mots avant qu'ils soient publics (BR-168).
- **Priorité** : Must — relâchée, le détail d'une faille pourrait être publié avant sa correction : irrattrapable (Q1.29 a).
- **Cas d'utilisation** : UC-14, UC-22, UC-23

### BR-346 — Seul le run qui doit corriger un constat tu en reçoit le détail

- **Statut** : Validé
- **Règle** : Le système ne doit donner le détail d'un constat tu qu'aux runs qui doivent le corriger.
- **Critère de conformité** : le détail est tout mot du rapport ou du constat, et la raison de chaque décision prise sur lui. Il n'est ni dans le fichier de suivi que lisent les autres runs, ni dans leur contrat, le bloc de reprise, le journal de la mission, les rapports ou les messages de commit qu'on leur remet : ils y lisent le nombre de constats, leur sévérité, l'issue, son auteur et sa date. Ce que le run qui corrige écrit, bloc de reprise et journal compris, n'est remis qu'aux runs du même lot. Un run d'un autre lot part d'une session neuve du harnais. À la fin de la fonctionnalité, l'agent QA et le run qui résout un conflit avec la base (BR-330) ne reçoivent qu'un détail : celui d'un constat que la sécurité mécanique trouve dans leurs propres commits (BR-91), qu'eux seuls peuvent corriger. Ce qu'ils écrivent ensuite n'est remis qu'aux runs du même passage, et le passage suivant de l'agent QA part d'une session neuve ; cela ne rend aucune tentative (BR-95, BR-332). D'un écart qu'il rapporte alors, le codeur ne reçoit que le test qui échoue, et le critère ou le lot que ce test nomme. Un constat levé sans avoir été renvoyé n'est remis ni au codeur ni à l'agent QA, dans aucun lot ; un rapport renvoyé pour un autre constat ne le porte pas. L'agent security, l'agent arbitre et l'arbitre humain voient tout, et aucun mot des agents parmi eux n'est publié (BR-168).
- **Exemples** :
  - BR-346.E1 (nominal) — Étant donné un `MEDIUM` de « L1 » renvoyé au codeur, quand son run part, alors il reçoit le rapport et la raison du renvoi.
  - BR-346.E2 (échec) — Étant donné un `MEDIUM` de « L1 » levé sans avoir été renvoyé, quand un volet de « L1 » part pour un survivant, alors le codeur lit qu'un `MEDIUM` est levé, et par qui, sans aucun mot du rapport ni de la raison.
  - BR-346.E3 (limite) — Étant donné « L1 », où le codeur a corrigé un `HIGH`, quand « L2 » part, alors ni le rapport, ni le bloc de reprise, ni le journal des runs de cette correction ne sont remis au codeur.
  - BR-346.E4 (limite) — Étant donné un `HIGH` du contrôle complet, quand l'agent QA est relancé après la correction, alors il n'en lit aucun mot.
  - BR-346.E5 (limite) — Étant donné un `HIGH` que la sécurité mécanique trouve dans le commit « w1 » de l'agent QA, quand sa tentative suivante part, alors il reçoit ce constat, et aucun mot d'un autre constat tu.
- **Source** : décideur, 2026-12-27, Q2.99 a (« un agent ne reçoit le détail d'un constat que s'il doit le corriger »). *Proposition IA* de l'analyste métier, lot R (2026-12-27) : ce que lisent les autres runs, et la session neuve. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la relecture critique (point 1) : le constat dans les commits de l'agent QA, ou du run qui résout un conflit.
- **Justification** : un agent ne peut pas laisser voir ce qu'il n'a pas lu. Les autres lots gardent des textes écrits par le codeur, donc lisibles.
- **Priorité** : Must — relâchée, un mot d'un constat non corrigé pourrait paraître dans un texte ou un message publié : irrattrapable (Q1.29 a).
- **Cas d'utilisation** : UC-14, UC-19, UC-22, UC-23

### BR-208 — nunki vérifie d'avance que la forge le laisse fusionner seul

- **Statut** : Validé
- **Règle** : Quand le décideur déclare une livraison jusqu'à la fusion, et à chaque contrôle du projet, le système doit vérifier que la forge le laisse fusionner seul dans chaque branche cible déclarée.
- **Critère de conformité** : la forge laisse nunki fusionner seul quand la branche cible n'exige l'accord d'aucun humain, et qu'elle permet la méthode de fusion déclarée (BR-190). Sinon, la livraison du projet dans cette branche s'arrête à la pull request : la déclaration et le contrôle le disent, avec ce qui l'empêche, et la ligne du contrôle est ambre (BR-35). Quand la forge ne répond pas, ou ne le dit pas, la ligne est non vérifiée, jamais tenue (BR-34) ; rien n'est fusionné dans cette branche tant que ce n'est pas établi, et nunki redemande quand il en vient à livrer. Quand le projet tient ses protections à la main, la forge n'est pas interrogée : la ligne le dit (BR-33), et un refus de fusion relève de BR-201. Le dernier résultat établi est gardé avec la livraison du projet. Une protection changée depuis relève aussi de BR-201. Le système ne change jamais une protection de la forge.
- **Exemples** :
  - BR-208.E1 (nominal) — Étant donné la branche « b1 », qui n'exige l'accord d'aucun humain et permet la méthode déclarée, quand le décideur déclare la livraison jusqu'à la fusion dans « b1 », alors la livraison va jusqu'à la fusion.
  - BR-208.E2 (échec) — Étant donné « b1 », qui exige l'accord d'un humain, quand le décideur déclare la même livraison, alors le système dit que la livraison s'arrête à la pull request, et pourquoi.
  - BR-208.E3 (limite) — Étant donné la forge qui ne répond pas au contrôle, quand le décideur contrôle le projet, alors la ligne de « b1 » est non vérifiée, et rien n'est fusionné dans « b1 » tant que la forge ne l'a pas dit.
  - BR-208.E4 (limite) — Étant donné un projet qui tient ses protections à la main, quand le décideur le contrôle, alors la ligne dit « tenue à la main », et la livraison déclarée ne change pas.
- **Source** : décideur, 2026-12-22, Q2.45 a (« nunki le vérifie dès que le décideur déclare la livraison, et au contrôle ; si la forge ne le laisse pas fusionner seul, la livraison du projet s'arrête à la pull request, et c'est dit dès le départ »). Q2.46 a pour la méthode. BR-33, BR-34, BR-35 ; C-6. *Proposition IA* : la couleur de la ligne, la forge muette, et les protections tenues à la main.
- **Justification** : appris à la fusion, ce refus serait un problème majeur à chaque mission. Appris d'avance, il se règle une fois.
- **Priorité** : Must — relâchée, chaque mission s'arrêterait sur un problème majeur au moment de fusionner, ou le décideur croirait ses missions livrées jusqu'au bout.
- **Cas d'utilisation** : UC-6, UC-23, UC-25

### BR-229 — Sur un push que le décideur ordonne, ce qui part est ce qu'il a lu

- **Statut** : Validé
- **Règle** : Si ce qui partirait a changé depuis que le décideur l'a lu, alors le système doit refuser le push qu'il ordonne, et le lui montrer de nouveau.
- **Critère de conformité** : avant d'ordonner, le décideur peut lire tout ce qui sera publié, sans rien envoyer ni rien changer : le dépôt distant, la base, puis, pour chaque lot et pour la fonctionnalité, la branche, le commit, le titre et le corps entier de la pull request. Le corps comprend ce que nunki y ajoute : la note des écarts, la note des décisions et la section de sécurité, telles qu'elles partiront. La lecture dit ce qui sera tu, et sur combien de constats (BR-168), si le push serait refusé, et quelles pull requests sont déjà ouvertes. Une pull request ouverte est retrouvée et non rouverte (BR-165) : la lecture montre le texte qui remplacera celui qui est publié (BR-292), et dit si un humain a modifié celui-ci sur la forge (BR-293). L'ordre porte sur la dernière lecture. Le moindre changement de l'un de ces éléments fait refuser le push avant tout rapatriement ; le refus dit ce qui a changé. La lecture est offerte, jamais imposée : un ordre donné sans elle passe les autres contrôles, et la réponse dit que rien n'avait été lu. Dans une livraison par nunki, personne ne lit avant l'envoi (Q2.85 a), et cette règle ne s'applique pas.
- **Exemples** :
  - BR-229.E1 (nominal) — Étant donné « m1 » vérifiée, sans pull request ouverte, dont le décideur a lu ce qui partira, notes et section de sécurité comprises, quand il ordonne de la pousser et que rien n'a changé, alors ce qui est publié est, mot pour mot, ce qu'il a lu.
  - BR-229.E2 (échec) — Étant donné cette lecture, puis une décision de plus sur « m1 », qui change la note des décisions, quand le décideur ordonne le push, alors il est refusé, rien ne part, et le refus dit que la note a changé.
  - BR-229.E3 (limite) — Étant donné « m1 » que le décideur n'a pas lue, quand il ordonne de la pousser, alors le push passe les autres contrôles, et la réponse dit que rien n'avait été lu.
- **Source** : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après IR-21, comme BR-74 et BR-146. SRC-1 § 4.5 (« le HQ lit `PR.md` avant un push ») ne parle que du texte de la mission. Décideur, 2026-12-22, Q2.44 a (dans une livraison par nunki, l'agent arbitre lit). *Révisée le 2026-12-22* (décideur, Q2.54 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : le texte lu remplace celui qui est publié. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.85 a, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : toute la stack.
- **Justification** : nunki ajoute au texte des parties que le décideur ne découvrait qu'une fois publiées. Une publication ne se reprend pas.
- **Priorité** : Must — relâchée, le décideur publierait sous son ordre un texte qu'il n'a pas lu, en croyant l'avoir lu : irrattrapable.
- **Cas d'utilisation** : UC-22

### BR-265 — Seule une mission finie, ou jamais démarrée, s'archive

- **Statut** : Validé
- **Règle** : Si une mission démarrée n'est pas finie, alors le système doit refuser de l'archiver, et dire ce qui la finirait.
- **Critère de conformité** : est finie une mission fusionnée (BR-197), une mission abandonnée (BR-266), et une mission dont la livraison déclarée s'est achevée ou arrêtée avant la fusion (BR-190, BR-196), dont une mission vérifiée à qui aucune livraison n'est déclarée. Une mission jamais démarrée s'archive telle quelle, sans raison à donner : elle n'a ni slot, ni branche, ni travail à perdre, et son dossier est rangé. Sont refusées : une mission qui avance, dont une livraison est en cours, rendue sur un problème majeur, retenue, ou dont l'état ne se lit pas : le décideur met d'abord cet état de côté, puis la mission s'abandonne et s'archive, ou s'archive sans abandon si la forge la dit fusionnée (BR-295). Une mission dont l'état est mis de côté n'est jamais lue comme jamais démarrée. Archiver une mission livrée sans fusion est un geste du décideur. La réponse nomme les branches et les pull requests qui restent, et dit que nunki ne suivra plus leur fusion.
- **Exemples** :
  - BR-265.E1 (nominal) — Étant donné « m1 », dont la livraison déclarée s'arrête à la pull request 12, ouverte, quand le décideur l'archive, alors « m1 » est archivée, et la réponse nomme la pull request 12.
  - BR-265.E2 (échec) — Étant donné « m1 » rendue sur un problème majeur, quand le décideur l'archive, alors l'archivage est refusé : « m1 » se reprend ou s'abandonne d'abord.
  - BR-265.E3 (limite) — Étant donné « m1 » cadrée et jamais démarrée, quand le décideur l'archive sans donner de raison, alors son dossier est rangé, aucun slot n'est touché, et son identifiant est libre.
- **Source** : SRC-1 § 4.2 (l'archivage refuse une mission qui travaille encore). *Proposition IA* : la mission rendue ou retenue, et la mission livrée sans fusion. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : la mission jamais démarrée, d'accord avec UC-10 (3a). *Révisée le 2026-12-22* (décideur, Q2.60 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la suite d'un état illisible. *Révisée le 2026-12-23* (décideur, Q2.94 a) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : le plan est abandonné ; les pull requests de la stack.
- **Justification** : archiver détruit le slot. Une mission qui peut encore avancer y perdrait son lieu de travail.
- **Priorité** : Must — relâchée, le slot d'une mission en cours est détruit : la perte est irrattrapable.
- **Cas d'utilisation** : UC-10, UC-24

### BR-266 — Un abandon porte sa raison, et il est définitif

- **Statut** : Validé
- **Règle** : Quand un humain abandonne une mission, le système doit exiger sa raison, arrêter ce qui tourne pour elle, et ne plus jamais la relancer.
- **Critère de conformité** : l'auteur est un humain nommé (BR-139). La raison est écrite, datée, dans l'état et au fichier de suivi. L'abandon est possible à toute étape d'une mission démarrée, avant la fusion, même pour une mission rendue, retenue, gelée ou vérifiée. Un run ou une campagne en cours ne le fait pas refuser : le système l'arrête d'abord, comme par une retenue, puis écrit l'abandon en tenant le slot (BR-17). Les commits du run restent sur la branche. Le moniteur s'arrête (BR-124). Une notification due est sans objet (BR-220). Une mission jamais démarrée n'a rien à abandonner : l'archiver suffit, sans raison (BR-265). L'abandon est refusé pour une mission fusionnée ou archivée, et pendant une demande de fusion (BR-17). Si des lots sont déjà partis, le système lit d'abord la forge. Si elle ne répond pas, l'abandon s'écrit, et la réponse dit que la fusion est inconnue ; si la mission se révèle fusionnée, elle est tenue pour fusionnée (BR-197). Une mission dont l'état ne se lit pas ne s'abandonne qu'une fois cet état mis de côté (BR-295) : l'abandon s'écrit alors à part de l'état abîmé, et le système demande à la forge si la mission était poussée ou fusionnée. Une mission abandonnée ne se reprend pas (BR-260). Son travail se reprend par une nouvelle mission.
- **Exemples** :
  - BR-266.E1 (nominal) — Étant donné « m1 » avec un run du codeur en cours, quand le décideur l'abandonne avec la raison « le besoin a disparu », alors le run est arrêté, ses commits restent, et plus rien n'est lancé pour « m1 ».
  - BR-266.E2 (échec) — Étant donné « m1 » fusionnée au commit « f1 », quand le décideur l'abandonne, alors l'abandon est refusé et nomme « f1 ».
  - BR-266.E3 (limite) — Étant donné « m1 » cadrée et jamais démarrée, quand le décideur l'abandonne, alors l'abandon est refusé, et le refus dit que l'archiver suffit.
- **Source** : SRC-1 § 4.2 (« `end` », raison obligatoire ; l'archivage d'une mission jamais démarrée). *Proposition IA* : l'abandon d'une mission poussée, et la mission jamais démarrée, qui s'archive sans abandon. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : la mission jamais démarrée est laissée à BR-265. *Révisée le 2026-12-22* (décideur, Q2.60 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : l'abandon après un état mis de côté. *Acceptée le 2026-12-27* (décideur, Q2.102) : un abandon est définitif.
- **Justification** : une mission close sans raison ne dit pas, six mois plus tard, si le travail était mauvais ou inutile.
- **Priorité** : Must — relâchée, une mission abandonnée repart ou se livre seule : l'erreur est irrattrapable une fois fusionnée.
- **Cas d'utilisation** : UC-24

### BR-267 — Un abandon laisse ce qui est publié, et le nomme

- **Statut** : Validé
- **Règle** : Quand une mission dont des lots sont partis est abandonnée, le système ne doit rien écrire de plus sur la forge, et doit nommer ce qui y reste.
- **Critère de conformité** : les branches poussées et les pull requests restent telles quelles, celles des lots comprises. nunki n'en ferme aucune, ne supprime aucune branche, ne ferme pas le ticket, et ne fusionne rien. La réponse et le suivi donnent chaque branche et l'adresse de chaque pull request ; ils disent lesquelles restent ouvertes, et que quelqu'un peut encore les fusionner. Les fermer se fait sur la forge, par un humain. Dans le dépôt du projet, une branche déjà rapatriée reste aussi. Une branche jamais rapatriée ne l'est pas par l'abandon : ses commits sont une perte, montrée à l'archivage (BR-228).
- **Exemples** :
  - BR-267.E1 (nominal) — Étant donné « m1 » et les pull requests 11 et 12 de ses lots, ouvertes, quand le décideur abandonne « m1 », alors les deux restent ouvertes, et la réponse les nomme.
  - BR-267.E2 (limite) — Étant donné « m1 » abandonnée avec trois commits jamais rapatriés, quand le décideur l'archive sans forcer, alors l'archivage est refusé, et montre ces trois commits.
- **Source** : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22), d'après C-11, qui ne permet de rapatrier une branche que pour la pousser, et BR-165. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : les pull requests des lots, et le ticket.
- **Justification** : supprimer ou fermer ce que d'autres lisent déjà est un geste public que l'abandon ne demande pas.
- **Priorité** : Should — relâchée, une pull request reste ouverte sans que le décideur y pense : coûteux, mais visible sur la forge.
- **Cas d'utilisation** : UC-24

### BR-268 — nunki archive seul une mission fusionnée qui n'a rien à perdre

- **Statut** : Validé
- **Règle** : Quand le système lit sur la forge qu'une mission est fusionnée, et que son slot ne porte rien à perdre, il doit archiver la mission lui-même.
- **Critère de conformité** : la fusion se lit sur la forge, jamais d'un silence (BR-199). Elle est lue par la livraison de nunki (BR-197) ou, pour toute autre mission poussée, par la lecture de BR-287, qui que ce soit qui ait ouvert la pull request. Rien à perdre veut dire : aucun commit que le dépôt principal n'ait pas, et aucun travail non commité (BR-13, BR-55). nunki ne force jamais. Si quelque chose serait perdu, ou si la perte ne se lit pas, la mission reste fusionnée et non archivée. Le suivi le dit, avec ce qui serait perdu et le geste qui l'archive. Personne n'est notifié : une mission fusionnée n'attend personne (BR-210). Un slot occupé fait attendre l'archivage (BR-17) ; une retenue ou un gel aussi, jusqu'à la reprise (BR-265). Une pull request de lot restée ouverte ne le fait pas attendre (BR-343). Le journal du projet dit que nunki l'a fait.
- **Exemples** :
  - BR-268.E1 (nominal) — Étant donné « m1 » que nunki vient de fusionner au commit « f1 », et son slot sans rien à perdre, quand nunki lit la fusion, alors « m1 » est archivée et son slot détruit, sans aucun geste.
  - BR-268.E2 (limite) — Étant donné « m1 » fusionnée, et un fichier non commité dans son slot, quand nunki lit la fusion, alors rien n'est détruit, et le suivi montre ce fichier et le geste qui archive « m1 ».
  - BR-268.E3 (échec) — Étant donné une forge qui ne répond pas, quand nunki demande si « m1 » est fusionnée, alors « m1 » n'est pas archivée, et nunki redemande.
- **Source** : *Proposition IA* de l'analyste métier, lot H2 (2026-12-22) : aucune source ne le dit. D'après Q2.36 a (la livraison sans geste) et Q2.7 a (un slot par mission). *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot K (2026-12-22) : la fusion lue pour toute mission poussée. *Révisée le 2026-12-23* (décideur, Q2.94 a) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : le plan est abandonné. *Acceptée le 2026-12-27* (décideur, Q2.102) : nunki archive seul une mission fusionnée.
- **Justification** : nunki livre seul. Si chaque mission fusionnée gardait son slot jusqu'à un geste, la machine se remplirait, et aucune autre ne démarrerait.
- **Priorité** : Should — relâchée, le décideur archive chaque mission à la main : coûteux, mais visible au suivi.
- **Cas d'utilisation** : UC-24

### BR-269 — Une clôture refusée ne change rien, une clôture interrompue se finit

- **Statut** : Validé
- **Règle** : Si le slot d'une mission ne peut pas être détruit, alors le système doit refuser de l'archiver, sans rien déplacer.
- **Critère de conformité** : le système vérifie tout ce qui peut refuser avant de rien déplacer : l'état de la mission (BR-265), la perte (BR-13, BR-55, BR-228) et le slot libre (BR-17). Le refus dit ce qui l'empêche et ce qui le lèverait (IR-1). Forcer ne couvre que la perte montrée. Le dossier est rangé avant que le slot soit détruit : une interruption ne laisse jamais une mission sans compte rendu. Interrompue, la clôture se rejoue et finit ce qui reste, sans rien refaire ; nunki rejoue lui-même celle qu'il avait commencée. Tant qu'il reste quelque chose à finir, le suivi le dit, et l'identifiant n'est pas libre.
- **Exemples** :
  - BR-269.E1 (nominal) — Étant donné « m1 » abandonnée, avec deux commits non rapatriés, quand le décideur l'archive sans forcer, alors l'archivage est refusé, le dossier n'a pas bougé, et le slot est intact.
  - BR-269.E2 (échec) — Étant donné une clôture de « m1 » interrompue après le rangement du dossier, quand elle est rejouée, alors le slot est détruit, et le dossier rangé est inchangé.
- **Source** : SRC-1 § 4.2 (l'archivage déplace, et n'efface rien) ; BR-13, BR-49, BR-50, BR-55, BR-228. *Proposition IA* : l'ordre des étapes et le rejeu ; elle répond à UC-2 6b et 6d.
- **Justification** : une mission à moitié archivée n'a ni slot pour finir, ni dossier où la lire.
- **Priorité** : Must — relâchée, un compte rendu ou un travail disparaît sans que personne l'ait accepté.
- **Cas d'utilisation** : UC-24

### BR-270 — Une mission archivée garde tout son compte rendu

- **Statut** : Validé
- **Règle** : Quand une mission est archivée, le système doit garder tout ce qui dit ce qu'elle a fait, et le rendre lisible sans son slot.
- **Critère de conformité** : le compte rendu est le dossier de la mission : son cadre et ses recadrages, ses journaux, le fichier de suivi, ses verdicts et ses rapports, les jugements de l'agent code reviewer (BR-317) et les avis de l'agent arbitre (BR-178), ses décisions avec leurs auteurs, ses comptes face à ses limites (BR-325), les textes de ses pull requests, écartés ou publiés (BR-341), les textes modifiés sur la forge que nunki a remplacés (BR-293), son commit fusionné, ou la raison de son abandon. Un état mis de côté y est gardé tel quel (BR-295). Rien n'en est effacé. Le détail d'un constat de sécurité y reste, hors du dépôt et hors de portée des agents. Un identifiant repris plus tard (BR-63) ne mélange pas deux comptes rendus : l'ancien se lit toujours, avec la date de son archivage. Une donnée que le compte rendu n'a pas se dit absente.
- **Exemples** :
  - BR-270.E1 (nominal) — Étant donné « m1 » archivée et son slot détruit, quand le décideur la lit, alors il voit ses verdicts, ses décisions avec leurs auteurs, et son commit fusionné.
  - BR-270.E2 (limite) — Étant donné « m1 » archivée, puis une nouvelle mission « m1 » archivée à son tour, quand le décideur lit les archives, alors les deux comptes rendus sont là, chacun avec sa date.
- **Source** : SRC-1 § 4.2 (l'archivage n'efface jamais rien) ; IR-16. *Proposition IA* : l'identifiant repris. *Révisée le 2026-12-22* (décideur, Q2.60 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : l'état abîmé gardé. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : les textes de la stack. *Révisée le 2026-12-27* : *Proposition IA* de l'analyste métier, lot R (2026-12-27), d'après la relecture critique (S10) : les deux agents nommés.
- **Justification** : nunki décide seul. Le compte rendu est la seule façon de savoir après coup ce qu'il a décidé, et les seuils encore à fixer se mesurent dessus.
- **Priorité** : Must — relâchée, ce que nunki a décidé seul ne se retrouve plus : la perte est irrattrapable.
- **Cas d'utilisation** : UC-24

### BR-292 — Le texte d'une pull request déjà ouverte est remis à jour

- **Statut** : Validé
- **Règle** : Quand un push retrouve une pull request déjà ouverte, ou quand une décision sur ce qu'elle porte est prise ou retirée alors qu'elle l'est, le système doit mettre à jour le texte publié.
- **Critère de conformité** : le texte que le codeur a écrit pour un lot parti ne change plus : le lot est terminé. Dans sa pull request, seules changent les parts que nunki écrit (BR-167, BR-202). Celle de la fonctionnalité, que nunki écrit entière, est refaite après un lot de correction. Après une décision prise une fois la pull request ouverte, comme sur un check rouge (BR-348), les parts de nunki la disent (BR-202) ; un constat trouvé après l'envoi n'y est toujours pas dit (BR-338). Après le retrait d'une décision (BR-145, BR-227), les parts de nunki disent la décision retirée, son auteur et la date, et le détail d'un constat reste tu, comme les rapports et les raisons (BR-168). Cette mise à jour n'envoie aucun commit et ne fusionne rien : ce n'est ni un push, ni une livraison (BR-157, BR-285). Sur une pull request ouverte à la main, où nunki n'a encore rien écrit, un retrait ne change pas le texte ; la réponse le dit, et le push suivant le met à jour. Une mise à jour qui échoue ne rend pas rouge un push fait (BR-165) et n'annule pas un retrait : la réponse et le suivi disent que le texte publié est périmé, et pourquoi, jusqu'à ce qu'une mise à jour passe. Rejouer le push la refait. Dans une livraison par nunki, un échec suit BR-192 et BR-199, comme une ouverture refusée, et rien n'est fusionné sur un texte périmé (BR-195).
- **Exemples** :
  - BR-292.E1 (nominal) — Étant donné la pull request 12 de la fonctionnalité de « m1 », ouverte, quand « m1 » est poussée après le lot de correction « C1 », alors la pull request 12 nomme « C1 » et porte les parts de nunki, à jour.
  - BR-292.E2 (nominal) — Étant donné la pull request 11 de « L1 », ouverte, qui dit un constat levé par nunki, quand « Alice » retire cette levée, alors la section de sécurité dit la levée retirée, et le texte du codeur ne change pas.
  - BR-292.E3 (échec) — Étant donné la forge qui accepte le commit et refuse le nouveau texte, quand le décideur pousse « m1 », alors le push est dit fait, et la réponse dit que le texte publié est périmé, avec la raison.
  - BR-292.E4 (limite) — Étant donné la pull request 11 de « L1 », ouverte, et « lint » rouge, quand l'agent arbitre écarte sa cause, alors la note des décisions de la pull request 11 le dit, et aucun commit n'est envoyé.
- **Source** : décideur, 2026-12-22, Q2.54 a (« nunki le met à jour, avec le texte lu et les parts qu'il écrit »). *Proposition IA* de l'analyste métier, lot L (2026-12-22) : le texte de la mission laissé tel quel après un retrait, la pull request ouverte à la main, et la suite d'un échec. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.85 a, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : le texte d'un lot parti ne change plus. *Révisée le 2026-12-27* : *Proposition IA*, lot S (2026-12-27), d'après la seconde relecture (T8) : la décision prise une fois la pull request ouverte.
- **Justification** : un texte périmé dit accepté un risque qu'un humain a refusé, ou décrit un travail qui a changé. Qui relit ou fusionne le croirait.
- **Priorité** : Must — relâchée, une mission serait fusionnée sur un texte faux, sans que rien le montre (BO-4).
- **Cas d'utilisation** : UC-18, UC-19, UC-22, UC-23

### BR-293 — Un texte modifié sur la forge n'est jamais remplacé en silence

- **Statut** : Validé
- **Règle** : Si le texte publié d'une pull request n'est plus celui que nunki y a écrit en dernier, alors le système doit garder ce texte avant d'en remplacer la moindre part.
- **Critère de conformité** : le système relit le texte publié juste avant de le mettre à jour (BR-292). S'il diffère, il est gardé en entier dans le compte rendu de la mission, avec la date et l'adresse de la pull request. Un texte ouvert à la main est traité de même. La réponse et le suivi disent qu'un texte modifié a été remplacé, et où le lire. La pull request le dit aussi, dans la part de nunki, sans le citer. nunki ne le republie pas, et ne le mêle pas au sien : c'est à un humain de l'y remettre. Quand le décideur lit ce qui partira (BR-229), il voit que le texte publié a été modifié, et qu'il sera remplacé. Dans la pull request d'un lot, seules changent les parts de nunki (BR-292) : les mots ajoutés ailleurs restent en place, après un push comme après un retrait ; si nunki ne reconnaît plus ses propres parts, il ne remplace rien, et le dit. Celle de la fonctionnalité, et une pull request où nunki n'a encore rien écrit, sont remplacées entières. Si le texte publié ne se lit pas ou ne peut pas être gardé, rien n'est remplacé : c'est une mise à jour qui échoue (BR-292). Personne n'est attendu pour cela (BR-179).
- **Exemples** :
  - BR-293.E1 (nominal) — Étant donné la pull request 12 de la fonctionnalité de « m1 », dont personne n'a changé le texte, quand un push la met à jour, alors son texte est remplacé, et rien n'est à signaler.
  - BR-293.E2 (limite) — Étant donné un paragraphe qu'un relecteur a ajouté sur la forge à la pull request 12 de la fonctionnalité, quand un push la met à jour, alors ce texte est gardé au compte rendu de « m1 », et la réponse, le suivi et la pull request disent qu'il a été remplacé.
  - BR-293.E3 (échec) — Étant donné la forge qui ne rend pas le texte publié, quand un push doit le mettre à jour, alors rien n'est remplacé, le push est dit fait, et le texte est dit non mis à jour.
  - BR-293.E4 (limite) — Étant donné le même paragraphe, ajouté à la pull request de « L1 », hors des parts de nunki, quand une levée est retirée, alors la section de sécurité change, et ce paragraphe reste.
- **Source** : *Proposition IA* de l'analyste métier, lot L (2026-12-22), d'après Q2.54 a (décideur, 2026-12-22), qui demande la mise à jour sans dire ce que deviennent les mots d'un humain. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23), d'après BR-292 : les mots d'un humain restent dans la pull request d'un lot.
- **Justification** : un humain a pu écrire là ce qu'il n'a dit nulle part ailleurs. Mêler son texte à celui de nunki ferait passer l'un pour l'autre.
- **Priorité** : Must — relâchée, les mots d'un humain disparaîtraient sans qu'il le sache.
- **Cas d'utilisation** : UC-22, UC-23

### Exigences d'interaction

### IR-21 — Lire ce qui sera publié avant d'ordonner le push

- **Statut** : Validé
- **Exigence** : Quand il s'apprête à ordonner un push, le décideur doit pouvoir lire exactement ce qui sera publié, et où.
- **Critère de conformité** : sans rien envoyer, le décideur peut lire la destination, puis, pour chaque lot et pour la fonctionnalité, la branche, le commit, et la pull request entière : le texte du codeur ou du modèle fixe, et ce que nunki y ajoute. Il sait ce qui y sera tu, les rapports et les raisons compris, et de combien de constats (BR-168). Si une pull request est déjà ouverte, il sait que ce texte remplacera le sien, et si un humain l'a modifiée sur la forge (BR-292, BR-293). Il distingue le texte du codeur de celui de nunki. Si un push serait refusé, il l'apprend là. Si la mission change ensuite, ce qu'il a lu est dit périmé, et le push est refusé jusqu'à une nouvelle lecture. Le push reste un ordre explicite, sans dialogue : cette lecture est offerte, jamais imposée.
- **Exemples** :
  - IR-21.E1 (nominal) — Étant donné « m1 » vérifiée, avec un écart au niveau d'exigence et deux constats levés, quand le décideur lit ce qui partira, alors il voit la note des écarts, la note des décisions et la section de sécurité telles qu'elles seront publiées.
  - IR-21.E2 (limite) — Étant donné « L1 », dont le texte vient du modèle fixe, quand le décideur lit ce qui partira, alors il le voit dit de nunki, et non du codeur.
  - IR-21.E3 (échec) — Étant donné une branche du slot qui n'est pas au commit jugé, quand le décideur lit ce qui partira, alors il apprend que le push serait refusé, et pourquoi.
- **Source** : UC-22 (préconditions ; 1d, 1e). S'appuie sur BR-157, BR-162, BR-164, BR-166, BR-167, BR-168, BR-170, BR-202 et BR-229. *Proposition IA* : cette lecture avant le push, que BR-229 garantit. *Révisée le 2026-12-22* : *Proposition IA* de l'analyste métier, lot G (2026-12-22), d'après BR-229 : la règle qui garantit cette lecture. *Révisée le 2026-12-22* (décideur, Q2.54 a) ; *Proposition IA* de l'analyste métier, lot L (2026-12-22) : la pull request déjà ouverte. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : toute la stack.
- **Justification** : nunki ajoute au texte du codeur des parties que le décideur ne découvrirait qu'une fois publiées. Une publication ne se reprend pas.
- **Priorité** : Must — relâchée, le décideur publie sous son ordre un texte qu'il n'a pas lu : c'est irrattrapable.
- **Cas d'utilisation** : UC-22

### IR-22 — Savoir jusqu'où une livraison est allée

- **Statut** : Validé
- **Exigence** : Quand il le demande, le décideur doit pouvoir savoir ce qui est déjà fait sur la forge, ce qui ne l'est pas, et ce qu'il peut encore arrêter.
- **Critère de conformité** : pour chaque lot, puis pour la fonctionnalité, deux faits se lisent séparément : la branche envoyée et la pull request ouverte. Pour la mission, un troisième : la fusion faite. Chacun est dit fait, non fait ou inconnu, avec le commit et l'adresse quand il y en a. Une livraison qui attend dit ce qu'elle attend. Une livraison arrêtée dit où, pourquoi, et si c'était prévu. Tant que la fusion n'est pas demandée, le décideur sait comment reprendre la main. Une fusion faite dit par qui, et si le ticket est fermé.
- **Exemples** :
  - IR-22.E1 (nominal) — Étant donné « m1 » en livraison, dont la pull request de la fonctionnalité attend un check, quand le décideur la suit, alors il lit : lots envoyés, pull requests ouvertes, non fusionnée, le check attendu, et que retenir la mission arrête la livraison.
  - IR-22.E2 (limite) — Étant donné une livraison déclarée jusqu'à la fusion, arrêtée à la pull request faute de spécification, quand le décideur la suit, alors il lit que l'arrêt était prévu, sa raison, et que la fusion est à lui.
  - IR-22.E3 (échec) — Étant donné une forge muette juste après la demande de fusion, quand le décideur suit « m1 », alors la fusion est dite inconnue, ni faite ni refusée, et il sait que nunki le redemandera à la forge.
- **Source** : UC-22 (6a, 6c, 8a), UC-23 (1a à 1f, 3a, 4a, 6f, 6g, 8c, 9b). S'appuie sur BR-165, BR-190, BR-196, BR-197, BR-199 et BR-203. *Proposition IA* : les trois faits lus ensemble, et ce qui peut encore être arrêté. *Révisée le 2026-12-23* (décideur, 2026-12-22, Q2.91) ; *Proposition IA* de l'analyste métier, lot Q (2026-12-23) : les faits de chaque lot.
- **Justification** : une livraison peut être faite en partie, et ce n'est pas un échec. Lue comme un seul oui ou non, elle fait pousser deux fois, ou croire fusionné ce qui ne l'est pas.
- **Priorité** : Must — relâchée, une mission que personne n'a fusionnée passe pour livrée : l'erreur est silencieuse.
- **Cas d'utilisation** : UC-22, UC-23

### Critères d'acceptation

### AC-235 — Un seul ordre du décideur fait partir toute la stack

- **Statut** : Validé
- **Vérifie** : UC-22, BR-157, BR-162, BR-338

```gherkin
@AC-235
Scenario: One order of the decider sends the whole stack of a verified mission
  Given the mission "m1" verified on "f1", with the lots "L1" and "L2" completed and never sent
    And each branch of "m1" in its slot on its judged commit
  When the decider orders the push of "m1" with the explicit argument
  Then "L1", then "L2", then the feature are sent to the forge, and nothing but their judged commits
    And three pull requests open, each on top of the one before, and the one of the feature toward the base
    And the state of "m1" keeps each pushed commit, with its date
    And nothing is merged
```

### AC-236 — Sans ordre explicite, rien ne part

- **Statut** : Validé
- **Vérifie** : UC-22, BR-157

```gherkin
@AC-236
Scenario: Without the explicit argument, nothing is sent to the forge
  Given the mission "m1" verified
  When the push of "m1" is asked without the explicit argument
  Then the push is refused
    And nothing is sent to the forge
```

### AC-237 — Une mission non vérifiée n'est pas poussée

- **Statut** : Validé
- **Vérifie** : UC-22, BR-158

```gherkin
@AC-237
Scenario: A mission stopped on findings is not pushed
  Given the mission "m1" stopped on a security report
  When the decider orders the push of "m1"
  Then the push is refused
    And the refusal names the stage of "m1"
    And nothing is brought from the slot
```

### AC-238 — Un verdict sur un autre commit refuse le push

- **Statut** : Validé
- **Vérifie** : UC-22, BR-158

```gherkin
@AC-238
Scenario: A full security control on another commit refuses the push
  Given the mission "m1" whose full security control concluded on "f1", the top of its stack on "f2"
  When the decider orders the push of "m1"
  Then the push is refused
    And the refusal names the security verdict
```

### AC-239 — Les commits de tests qui suivent le contrôle de sécurité d'un lot sont nommés

- **Statut** : Validé
- **Vérifie** : UC-22, BR-158, BR-107, BR-167

```gherkin
@AC-239
Scenario: Commits that only touch tests after the security control of a lot are named not attacked
  Given the completed lot "L1" of "m1", whose security control reported nothing on "c2"
    And its head commit "c3", which touches only tests
  When the pull request of "L1" opens
  Then the pull request of "L1" names "c3" as not attacked by the security agent
```

### AC-568 — Du code de production non attaqué ne se pousse pas

- **Statut** : Validé
- **Vérifie** : UC-22, UC-23, BR-158, BR-204

```gherkin
@AC-568
Scenario: A lot whose production code no security control attacked is not sent
  Given the lot "L1" of "m1", whose security control reported nothing on "c2"
    And its head commit "c3", which changes production code
  When nunki comes to send "L1"
  Then nothing is sent to the forge
    And the refusal names the security control that is due
```

### AC-240 — Sans mesure sur le commit poussé, le push est refusé

- **Statut** : Validé
- **Vérifie** : UC-22, BR-159

```gherkin
@AC-240
Scenario: A mutation measure on another commit refuses the push
  Given the mission "m1" whose last mutation measure is on "c2", its head commit "c3"
  When the decider orders the push of "m1"
  Then the push is refused
    And the refusal names the gesture that launches a measure
```

### AC-241 — Un test nommé absent du commit poussé refuse le push

- **Statut** : Validé
- **Vérifie** : UC-22, BR-159

```gherkin
@AC-241
Scenario: A test named by an outcome and missing from the pushed commit refuses the push
  Given the mission "m1" whose outcome on "m-3" names the test "reads_an_empty_entry"
    And that test is not in the pushed commit
  When the decider orders the push of "m1"
  Then the push is refused
```

### AC-242 — Une proposition d'équivalence en attente refuse le push

- **Statut** : Validé
- **Vérifie** : UC-22, BR-149, BR-185

```gherkin
@AC-242
Scenario: A proposal of equivalence awaiting a decision refuses the push
  Given the lot "L2" of "m1", whose survivor "m-7" carries a proposal of the coder neither ratified nor refused
  When the decider orders the push of "m1"
  Then the push is refused, for "L2" is not completed
    And the refusal names "m-7", its source and the two answers
```

### AC-243 — Les accès personnels de l'humain ne servent jamais

- **Statut** : Validé
- **Vérifie** : UC-22, BR-160

```gherkin
@AC-243
Scenario: Only the project token speaks to the forge, never the human's own access
  Given the project token in place
    And a machine that holds the human's own access to the forge
  When the decider orders the push of "m1"
  Then the commit is sent with the project token
    And the human's own access is not used
```

### AC-244 — Sans jeton du projet, rien n'est rapatrié

- **Statut** : Validé
- **Vérifie** : UC-22, BR-161

```gherkin
@AC-244
Scenario: Without the project token, the push is refused before anything is brought from the slot
  Given a project without its token
    And a machine that holds the human's own access to the forge
  When the decider orders the push of "m1"
  Then the push is refused
    And nothing is brought from the slot, nothing is sent and no pull request is opened
    And the refusal names the expected path of the token
```

### AC-245 — Un jeton que d'autres peuvent lire est refusé

- **Statut** : Validé
- **Vérifie** : UC-22, BR-161

```gherkin
@AC-245
Scenario: A project token the group can read is refused before anything is brought from the slot
  Given a project token the group can read
  When the decider orders the push of "m1"
  Then the push is refused
    And nothing is brought from the slot
    And the refusal says how to correct the access rights
```

### AC-246 — Une branche du slot qui n'est pas le commit jugé est refusée

- **Statut** : Validé
- **Vérifie** : UC-22, BR-162

```gherkin
@AC-246
Scenario: A slot branch that is not the judged commit refuses the push
  Given the mission "m1" judged on "c3"
    And the branch of "m1" in its slot on "c4"
  When the decider orders the push of "m1"
  Then the push is refused
    And nothing is brought from the slot
    And the refusal names "c3" and "c4"
```

### AC-247 — Un dépôt distant hors de la forge du projet est refusé

- **Statut** : Validé
- **Vérifie** : UC-22, BR-163

```gherkin
@AC-247
Scenario: A remote repository outside the project forge is refused before anything is brought
  Given a project whose remote repository is on another forge
  When the decider orders the push of "m1"
  Then the push is refused
    And nothing is brought from the slot
    And the refusal says where that repository is
```

### AC-248 — Un texte trop long rend la porte du livrable rouge

- **Statut** : Validé
- **Vérifie** : UC-14, BR-164, BR-340

```gherkin
@AC-248
Scenario: A pull request body one byte over the forge limit turns the deliverable gate red
  Given the forge limit of 65536 bytes
    And a pull request body of 65537 bytes for the lot "L1"
  When the coder says that "L1" is finished
  Then the deliverable gate is red, and "L1" is not completed
    And its reason names the length, the limit, what nunki adds and how much to shorten
```

### AC-249 — Un corps à la limite exacte est envoyé

- **Statut** : Validé
- **Vérifie** : UC-22, BR-164

```gherkin
@AC-249
Scenario: A pull request body exactly at the forge limit is sent
  Given the forge limit of 65536 bytes
    And a pull request body of exactly 65536 bytes for the lot "L1"
  When "L1" is sent
  Then the body is sent with the pull request
```

### AC-250 — La forge refuse la pull request, et le push reste fait

- **Statut** : Validé
- **Vérifie** : UC-22, BR-165

```gherkin
@AC-250
Scenario: The forge refuses a pull request, and the push stays done
  Given the commit of the lot "L1" of "m1" sent to the forge on the order of the decider
  When the forge refuses the pull request of "L1"
  Then nunki says the push is done
    And nunki gives the exact address to open the pull request at, with the reason
```

### AC-251 — Une pull request déjà ouverte est retrouvée

- **Statut** : Validé
- **Vérifie** : UC-22, BR-165, BR-292

```gherkin
@AC-251
Scenario: A pull request already open is found again, not reported as a failure
  Given the feature pull request of "m1" already open
  When the decider orders the push of "m1" after a correction lot
  Then the feature pull request is found again
    And its text is the one of the present mission, and names the correction lot
    And the push is not reported as a failure
```

### AC-252 — La forge refuse un commit, et rien de ce qui se pose dessus ne part

- **Statut** : Validé
- **Vérifie** : UC-22, BR-165

```gherkin
@AC-252
Scenario: The forge refuses a commit, and nothing on top of it is sent
  Given a forge that refuses the commit of the lot "L1" of "m1"
  When the decider orders the push of "m1"
  Then the push fails and says so
    And no pull request is opened for "L1"
    And "L2" is not sent
```

### AC-253 — Un push interrompu se rejoue sans rien envoyer deux fois

- **Statut** : Validé
- **Vérifie** : UC-22, BR-165

```gherkin
@AC-253
Scenario: A push interrupted between two lots is replayed without sending twice
  Given the push of "m1" interrupted after the lot "L1" was sent, before its pull request
  When the decider orders the push of "m1" again
  Then the commit of "L1" is not sent again
    And the pull request of "L1" is opened, then "L2" is sent
```

### AC-254 — Sans texte de pull request, la branche part seule

- **Statut** : Remplacé par AC-663 (2026-12-23, *Proposition IA* de l'analyste métier, lot Q, d'après Q2.95 : un lot sans texte n'est pas terminé)
- **Vérifie** : UC-22, BR-166

```gherkin
@AC-254
Scenario: Without a pull request text, the branch is sent alone
  Given the mission "m1" verified, whose pull request text is empty
  When the decider orders the push of "m1"
  Then the branch of "m1" is sent to the forge
    And no pull request is opened
    And nunki says so, with the address to open one by hand
```

### AC-255 — Sur un rapport sans constat, la section de sécurité cite le rapport

- **Statut** : Validé
- **Vérifie** : UC-22, BR-167

```gherkin
@AC-255
Scenario: On a security report with nothing to report, the security section names the attacked commit and quotes the report
  Given the lot "L1" of "m1", whose security agent reported nothing on "c3"
    And no finding reported by any control of "m1"
  When the pull request of "L1" opens
  Then its last section is the security section written by nunki
    And it names "c3", then quotes the report line by line, each control character made visible
```

### AC-256 — Un prototype n'a pas de section de sécurité

- **Statut** : Validé
- **Vérifie** : UC-22, BR-167

```gherkin
@AC-256
Scenario: A prototype mission has no security section
  Given the mission "m1" at the prototype rigor, verified
  When the decider orders the push of "m1"
  Then no security verdict is asked
    And no pull request of "m1" has a security section
```

### AC-257 — Le détail des constats levés est tu par défaut

- **Statut** : Validé
- **Vérifie** : UC-22, BR-168

```gherkin
@AC-257
Scenario: By default, the detail of lifted findings is withheld from the pull request
  Given the lot "L1" of "m1", whose two "MEDIUM" findings were lifted as an accepted risk by the human arbiter
    And a project that made no choice about publishing the detail of findings
  When the pull request of "L1" opens
  Then the security section says two "MEDIUM" findings, who lifted them, and that their detail is withheld
    And no word of the report, of a finding title or of a reason is in what nunki writes
    And nunki says what it withheld, and on how many findings
```

### AC-258 — Le projet choisit de publier le détail

- **Statut** : Validé
- **Vérifie** : UC-22, BR-168

```gherkin
@AC-258
Scenario: A project that chose to publish the detail gets each finding in the pull request
  Given a project that chose to publish the detail of findings
    And the lot "L1" of "m1", whose "MEDIUM" finding was lifted with its reason
  When the pull request of "L1" opens
  Then the security section gives the finding with its severity, its title and its reason, then the report
```

### AC-259 — Un titre de section de sécurité dans le texte est refusé quand le détail est tu

- **Statut** : Validé
- **Vérifie** : UC-14, BR-168, BR-340

```gherkin
@AC-259
Scenario: A pull request text that carries a security heading turns the deliverable gate red while the detail is withheld
  Given a project that withholds the detail of findings
    And the pull request text of the lot "L1" that carries a line titled as a security section
  When the coder says that "L1" is finished
  Then the deliverable gate is red, and names that line
    And it is a failed attempt of the coder
```

### AC-260 — Une base qui a avancé laisse la stack telle quelle

- **Statut** : Validé
- **Vérifie** : UC-22, BR-169

```gherkin
@AC-260
Scenario: A base that moved on leaves the stack as judged, and the feature pull request carries the conflict
  Given the mission "m1" verified on "f1"
    And its base that moved on, on the same file
  When the decider orders the push of "m1"
  Then the stack is sent as it was judged, and nobody rebases it
    And the feature pull request carries the conflict, for the decider to resolve
```

### AC-261 — Le texte de la pull request part inchangé

- **Statut** : Validé
- **Vérifie** : UC-22, BR-170

```gherkin
@AC-261
Scenario: The pull request text of a lot is published unchanged, followed by what nunki adds
  Given the pull request text of the lot "L1" written by the coder
    And a departure from the rigor recorded on "L1"
  When the pull request of "L1" opens
  Then its body starts with that text, unchanged
    And the note of departures follows it, then the security section
```

### AC-262 — Un push pendant une vérification est refusé

- **Statut** : Validé
- **Vérifie** : UC-22, BR-17, BR-140

```gherkin
@AC-262
Scenario: A push while a verification holds the mission is refused
  Given a verification of "m1" in progress
  When the decider orders the push of "m1"
  Then the push is refused
    And the refusal names the verification in progress
    And nothing is sent to the forge
```

### AC-263 — Une mission sans spécification va jusqu'à la pull request, sans fusion

- **Statut** : Validé
- **Vérifie** : UC-22, BR-85

```gherkin
@AC-263
Scenario: A mission without a specification is pushed and its pull requests opened, and nunki merges nothing
  Given the mission "m1" verified, whose frozen framing notes it has no specification
  When the decider orders the push of "m1"
  Then the stack of "m1" is sent and its pull requests open
    And nunki merges nothing
```

### AC-264 — Un état illisible n'est jamais dit « pas démarrée » au push

- **Statut** : Validé
- **Vérifie** : UC-22, BR-123

```gherkin
@AC-264
Scenario: A push on a mission state that cannot be read never says the mission has not started
  Given the state of "m1" that cannot be read
  When the decider orders the push of "m1"
  Then the push is refused
    And nunki says it cannot read the state of "m1"
    And nunki never says that "m1" has not started
    And nothing is sent to the forge
```

### AC-265 — Le push décide sur l'état présent de la mission

- **Statut** : Validé
- **Vérifie** : UC-22, BR-140

```gherkin
@AC-265
Scenario: A push decides on the mission state as it is once it holds the mission, never on an older copy
  Given the decider orders the push of the verified mission "m1"
    And the human arbiter sends "m1" back to the coder just before the push holds the mission
  When the push goes on
  Then the push is refused, for "m1" is no longer verified
    And the send-back of the human arbiter stays in the state of "m1"
```

### AC-266 — Une branche du projet qui n'est pas le commit jugé après le rapatriement n'envoie rien

- **Statut** : Validé
- **Vérifie** : UC-22, BR-162

```gherkin
@AC-266
Scenario: A project branch that is not the judged commit once brought from the slot sends nothing
  Given the lot "L1" of "m1" judged on "c3"
    And the branch of "L1" in the project repository that is not on "c3" once brought from the slot
  When the push goes on
  Then nothing is sent to the forge
    And the refusal names "c3" and the commit found
```

### AC-267 — La forge ne répond pas à l'ouverture, et le push reste fait

- **Statut** : Validé
- **Vérifie** : UC-22, BR-165

```gherkin
@AC-267
Scenario: The forge does not answer when the pull request opens, and the push stays done
  Given the commit of the lot "L1" of "m1" sent to the forge on the order of the decider
  When the forge does not answer the opening of the pull request
  Then nunki says the push is done
    And nunki gives the address to open the pull request at, with the reason
```

### AC-269 — Un texte gardé qui ne se lit plus arrête le push avant que rien ne parte

- **Statut** : Validé
- **Vérifie** : UC-22, BR-172

```gherkin
@AC-269
Scenario: A kept pull request text that cannot be read any more stops the push before anything leaves
  Given the mission "m1" verified
    And the text kept for the pull request of the lot "L1", which cannot be read any more
  When the decider orders the push of "m1"
  Then the push is refused, naming the text and the reason
    And nothing of "m1" is fetched from the slot
    And nothing is sent to the forge
```

### AC-300 — nunki livre seul une mission, lot par lot, jusqu'à la fusion

- **Statut** : Validé
- **Vérifie** : UC-23, BR-190, BR-191, BR-193, BR-194, BR-197, BR-338, BR-342

```gherkin
@AC-300
Scenario: nunki delivers a mission lot by lot up to the merge without any gesture of the decider
  Given a project whose declared delivery goes up to the merge into "b1", with its merge method
    And the mission "m1" of base "b1", with the lots "L1" and "L2"
  When each lot is completed, then "m1" is verified on "f1"
  Then each lot was sent with its pull request as soon as it was completed
    And the feature pull request opens toward "b1" on "f1"
    And nunki merges it once every required check is green on "f1"
    And the state of "m1" keeps the merged commit, "b1" and the date of the merge
    And the decider made no gesture
```

### AC-301 — Sans livraison déclarée, rien ne part seul

- **Statut** : Validé
- **Vérifie** : UC-23, BR-190

```gherkin
@AC-301
Scenario: Without a declared delivery, nothing leaves on its own
  Given a project with no declared delivery
  When the mission "m1" becomes verified
  Then nothing is sent to the forge
    And "m1" waits for the order of the decider to push it
```

### AC-302 — Une base où nunki ne peut pas fusionner arrête la livraison à la pull request

- **Statut** : Validé
- **Vérifie** : UC-23, BR-190

```gherkin
@AC-302
Scenario: A base outside the branches nunki may merge into stops the delivery at the pull request
  Given a project whose declared delivery goes up to the merge into "b1" only
    And the mission "m2" verified, its base "b2"
  When nunki delivers "m2"
  Then the feature pull request of "m2" opens
    And nothing is merged
```

### AC-303 — Une mission sans spécification n'est pas fusionnée par nunki

- **Statut** : Validé
- **Vérifie** : UC-23, BR-85, BR-190

```gherkin
@AC-303
Scenario: A mission without a specification is delivered up to its pull request, and nunki merges nothing
  Given a project whose declared delivery goes up to the merge
    And the mission "m1" verified, whose frozen framing notes it has no specification
  When nunki delivers "m1"
  Then the feature pull request of "m1" opens
    And nunki merges nothing
```

### AC-304 — Une livraison déclarée sans méthode de fusion ne fusionne rien

- **Statut** : Validé
- **Vérifie** : UC-23, BR-190

```gherkin
@AC-304
Scenario: A declared delivery up to the merge that names no merge method merges nothing
  Given a project whose declared delivery goes up to the merge into "b1", without a merge method
    And the mission "m1" verified, its base "b1"
  When nunki delivers "m1"
  Then the feature pull request of "m1" opens
    And nothing is merged
```

### AC-305 — La livraison par nunki refuse ce que le push du décideur refuse

- **Statut** : Validé
- **Vérifie** : UC-23, BR-191, BR-158

```gherkin
@AC-305
Scenario: The delivery by nunki refuses what the push of the decider refuses
  Given a project whose declared delivery goes up to the merge
    And the mission "m1" whose full security control concluded on "f1", the top of its stack on "f2"
  When nunki comes to open the feature pull request of "m1"
  Then the delivery is refused for the security verdict
    And nothing more is sent to the forge
```

### AC-306 — Une mesure qui ne porte pas sur le commit poussé est lancée par nunki

- **Statut** : Validé
- **Vérifie** : UC-23, BR-192, BR-159

```gherkin
@AC-306
Scenario: A mutation measure on another commit is a refusal nunki lifts without calling anyone
  Given a project whose declared delivery goes up to the merge
    And the mission "m1" verified, whose last mutation measure is on "f1", the top of its stack on "f2"
  When nunki comes to open the feature pull request of "m1"
  Then nunki launches the measure on "f2" before anything is sent
    And no human is called
```

### AC-307 — Un texte que les notes de nunki rendent trop long est remplacé par le modèle fixe

- **Statut** : Validé
- **Vérifie** : UC-23, BR-164, BR-192, BR-341

```gherkin
@AC-307
Scenario: A text that the notes of nunki push over the forge limit is replaced by the fixed template
  Given the completed lot "L1" of "m1", its text written by the coder
    And a decision taken since, whose note takes the body over the forge limit
  When nunki comes to send "L1"
  Then "L1" is sent with the text of the fixed template, and its four parts
    And "L1" does not go back to the coder
```

### AC-308 — Un jeton du projet manquant est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-23, BR-192, BR-181

```gherkin
@AC-308
Scenario: A missing project token is a refusal nunki cannot lift, and a major problem
  Given a project whose declared delivery goes up to the merge, without its token
    And the lot "L1" of "m1" completed
  When nunki comes to send "L1"
  Then nothing is sent to the forge
    And "m1" is handed back to the human arbiter on a major problem that names the missing token
```

### AC-309 — Un check exigé qui n'a pas conclu est attendu

- **Statut** : Validé
- **Vérifie** : UC-23, BR-193

```gherkin
@AC-309
Scenario: A required check that has not concluded is waited for, and nothing is merged
  Given the feature pull request of "m1" open on "c3"
    And the required check "tests" not yet concluded on "c3"
  When nunki comes to merge "m1"
  Then nothing is merged
    And nunki waits for "tests", without holding the slot of "m1"
```

### AC-310 — Sans check exigé, rien n'est fusionné

- **Statut** : Validé
- **Vérifie** : UC-23, BR-193

```gherkin
@AC-310
Scenario: A target branch without any required check merges nothing
  Given a target branch "b1" on which the forge requires no check
    And a project that names no check for "b1"
    And the feature pull request of "m1" open on "c3", toward "b1"
  When nunki comes to merge "m1"
  Then nothing is merged
    And nunki says the delivery stops at the pull request, and why
```

### AC-311 — Un check vert sur un autre commit ne compte pas

- **Statut** : Validé
- **Vérifie** : UC-23, BR-193

```gherkin
@AC-311
Scenario: A required check green on another commit does not count
  Given the required check "tests" green on "c2" only
    And the feature pull request of "m1" whose head is "c3"
  When nunki comes to merge "m1"
  Then nothing is merged
```

### AC-312 — Une tête de pull request qui n'est pas le commit jugé ne fusionne rien

- **Statut** : Validé
- **Vérifie** : UC-23, BR-194

```gherkin
@AC-312
Scenario: A pull request head that is not the judged commit merges nothing
  Given the mission "m1" judged on "c3"
    And the head of its feature pull request on the forge on "c4"
  When nunki comes to merge "m1"
  Then nothing is merged
    And "m1" is handed back to the human arbiter on a major problem that names "c3" and "c4"
```

### AC-313 — Une retenue posée pendant l'attente empêche la fusion

- **Statut** : Validé
- **Vérifie** : UC-23, BR-195

```gherkin
@AC-313
Scenario: A hold written while nunki waits for the checks stops the merge
  Given the feature pull request of "m1" open, its required checks not yet concluded
    And the decider holds "m1" while nunki waits
  When the required checks turn green and nunki comes to merge "m1"
  Then nothing is merged
    And the hold stays in the state of "m1"
```

### AC-314 — Un renvoi de l'arbitre humain pendant la livraison l'emporte sur la fusion

- **Statut** : Validé
- **Vérifie** : UC-23, BR-195, BR-140

```gherkin
@AC-314
Scenario: A send-back by the human arbiter during the delivery wins over the merge
  Given the feature pull request of "m1" open, its required checks not yet concluded
    And the human arbiter sends "m1" back to the coder while nunki waits
  When nunki comes to merge "m1"
  Then nothing is merged
    And the send-back stays in the state of "m1"
```

### AC-315 — Une livraison interrompue après la demande de fusion ne fusionne jamais deux fois

- **Statut** : Validé
- **Vérifie** : UC-23, BR-196, BR-197

```gherkin
@AC-315
Scenario: A delivery interrupted after the merge was asked never merges twice
  Given the delivery of "m1" interrupted after nunki asked the forge to merge
    And the feature pull request of "m1" merged on the forge as "f1"
  When the delivery of "m1" resumes
  Then nunki asks the forge where the pull request stands before anything else
    And the state of "m1" keeps "f1"
    And no merge is asked again
```

### AC-316 — Une livraison interrompue entre l'envoi et la pull request reprend sans rien envoyer deux fois

- **Statut** : Validé
- **Vérifie** : UC-23, BR-196, BR-165

```gherkin
@AC-316
Scenario: A delivery interrupted between the send and the pull request resumes without sending twice
  Given the delivery of "m1" interrupted after the commit of the lot "L1" was sent, before its pull request
  When the delivery of "m1" resumes after the machine wakes up
  Then the commit of "L1" is not sent again
    And the pull request of "L1" is opened or found again
```

### AC-317 — Une pull request fusionnée par un autre est gardée, et nunki ne fusionne rien

- **Statut** : Validé
- **Vérifie** : UC-23, BR-196, BR-197

```gherkin
@AC-317
Scenario: A pull request merged by someone else is recorded, and nunki merges nothing
  Given the feature pull request of "m1" merged by hand on the forge while nunki waited for its checks
  When nunki comes to merge "m1"
  Then nunki merges nothing
    And the state of "m1" keeps the merged commit, marked as not merged by nunki
```

### AC-318 — Une pull request fermée sans fusion arrête la livraison

- **Statut** : Validé
- **Vérifie** : UC-23, BR-196, BR-285

```gherkin
@AC-318
Scenario: A pull request of the stack closed without a merge stops the delivery
  Given the feature pull request of "m1" closed without a merge by someone else
  When the delivery of "m1" resumes
  Then nunki neither reopens the pull request nor sends anything more
    And the delivery of "m1" stops, and the decider is told
```

### AC-319 — Une forge qui ne dit pas où en est la pull request n'est jamais lue comme « pas fusionnée »

- **Statut** : Validé
- **Vérifie** : UC-23, BR-196, BR-199

```gherkin
@AC-319
Scenario: A forge that does not say where the pull request stands is never read as not merged
  Given the delivery of "m1" interrupted after nunki asked the forge to merge
    And the forge that does not answer
  When the delivery of "m1" resumes
  Then no merge is asked
    And nunki waits, and asks again at the next due time
```

### AC-320 — Deux missions fusionnent l'une après l'autre dans une même branche cible

- **Statut** : Validé
- **Vérifie** : UC-23, BR-198

```gherkin
@AC-320
Scenario: Two missions ready to merge into the same target branch are merged one after the other
  Given the missions "m1" and "m2" ready to merge into "b1", "m1" ready first
  When nunki merges into "b1"
  Then "m1" is merged first
    And "m2" asks for its merge only once "m1" is merged or out of the delivery
```

### AC-321 — Une forge qui ne répond pas n'est jamais lue comme un check vert

- **Statut** : Validé
- **Vérifie** : UC-23, BR-199

```gherkin
@AC-321
Scenario: A forge that does not answer is never read as a green check
  Given the feature pull request of "m1" open on "c3"
    And the forge that does not answer about its checks
  When nunki comes to merge "m1"
  Then nothing is merged
    And nunki waits, the wait written in the state of "m1"
```

### AC-322 — Une forge muette au-delà du plafond est un problème majeur qui ne compte pas

- **Statut** : Validé
- **Vérifie** : UC-23, BR-199, BR-181

```gherkin
@AC-322
Scenario: A forge silent beyond the waiting ceiling is a major problem that does not count as an intervention
  Given the forge that has not answered about "m1" in a row up to its waiting ceiling
  When the ceiling passes
  Then "m1" is handed back to the human arbiter on a major problem, caused by a technical incident
    And nothing is merged
    And the gesture of the decider on it does not count as an intervention
```

### AC-323 — Un check exigé rouge ouvre un lot de correction

- **Statut** : Validé
- **Vérifie** : UC-23, BR-200, BR-332

```gherkin
@AC-323
Scenario: A red required check opens a correction lot
  Given a declared delivery that goes up to the merge
    And the required check "tests" red on "f1", head of the feature pull request of "m1"
    And no correction lot yet
  When nunki reads the checks of "m1"
  Then the correction lot "C1" opens on top of the stack, with "tests" and what the forge says as its cause
    And nothing is merged
```

### AC-562 — Un check rouge pour le seul risque accepté est un problème majeur, sans lot de correction

- **Statut** : Validé
- **Vérifie** : UC-23, UC-28, BR-311, BR-180

```gherkin
@AC-562
Scenario: A required check red only for an accepted risk is a major problem and opens no correction lot
  Given the delivery by nunki declared up to the merge
    And the risk of the advisory "v-1" accepted by the decider
    And the required check "audit" red on "f1", head of the feature pull request of "m1", naming "v-1" as its only cause
  When nunki reads the checks of "m1"
  Then "m1" is handed back to the human arbiter on a major problem that names "audit" and "v-1"
    And no correction lot is opened
    And nothing is merged
```

### AC-577 — Un check rouge sans raison lisible suit la règle ordinaire

- **Statut** : Validé
- **Vérifie** : UC-23, BR-311, BR-200

```gherkin
@AC-577
Scenario: A red required check whose reason is unknown opens a correction lot even when a risk is accepted
  Given the delivery by nunki declared up to the merge
    And the risk of the advisory "v-1" accepted by the decider
    And the required check "audit" red on "f1", head of the feature pull request of "m1", with no reason given by the forge
  When nunki reads the checks of "m1"
  Then a correction lot opens, with "audit" as its cause
```

### AC-324 — Un check rouge, la borne des lots de correction atteinte, est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-23, BR-200, BR-333

```gherkin
@AC-324
Scenario: A red required check with the correction lots spent is a major problem
  Given a declared delivery that goes up to the merge
    And the required check "tests" red on "f1", head of the feature pull request of "m1"
    And three correction lots completed, the default bound
  When nunki reads the checks of "m1"
  Then "m1" is handed back to the human arbiter on a major problem
    And nothing is merged
```

### AC-325 — Une fusion que la forge refuse faute de l'accord d'un humain est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-23, BR-201

```gherkin
@AC-325
Scenario: A merge the forge refuses for want of a human approval is a major problem, and the pull request stays open
  Given a target branch whose protection came to require the approval of a human after nunki last checked it
  When nunki asks the forge to merge the feature pull request of "m1"
  Then the forge refuses
    And "m1" is handed back to the human arbiter on a major problem that names the reason of the forge
    And the feature pull request of "m1" stays open, and nothing is merged
```

### AC-326 — La pull request d'un lot dit chaque décision prise sur lui

- **Statut** : Validé
- **Vérifie** : UC-23, BR-202

```gherkin
@AC-326
Scenario: The pull request of a lot says each decision taken on it, with its author
  Given the lot "L1" of "m1", whose survivor "m-7" was judged equivalent, signed "nunki, on the opinion of the arbiter agent", with its reason
    And no finding reported by any control of "m1"
  When the pull request of "L1" opens
  Then its note of decisions names "m-7", its file, the outcome "equivalent", its author and its reason
    And the note comes after the note of departures and before the security section
```

### AC-327 — Le détail tu ne paraît dans aucune note que nunki écrit

- **Statut** : Validé
- **Vérifie** : UC-23, BR-168, BR-202

```gherkin
@AC-327
Scenario: While the detail is withheld, no note nunki writes carries a word of a finding
  Given a project that withholds the detail of findings
    And a send-back of the lot "L1" forced on its security report, on the opinion "to fix" of the arbiter agent
  When the pull request of "L1" opens
  Then the note of departures names that departure, its author and its date, and says its reason is in the follow-up file
    And no word of the finding is in what nunki writes
```

### AC-328 — Le push du décideur est refusé pendant une livraison par nunki

- **Statut** : Validé
- **Vérifie** : UC-23, BR-203

```gherkin
@AC-328
Scenario: The push of the decider is refused while nunki delivers the mission
  Given nunki waiting for the required checks of "m1"
  When the decider orders the push of "m1"
  Then the push is refused
    And the refusal names the delivery in progress and its step
```

### AC-329 — Un verdict qui ne peut pas être garanti ne fait rien fusionner

- **Statut** : Validé
- **Vérifie** : UC-23, BR-106

```gherkin
@AC-329
Scenario: A verdict the system cannot hold as the one its agent rendered merges nothing
  Given a project whose declared delivery goes up to the merge
    And the mission "m1" whose security verdict the system cannot guarantee as the one its agent rendered
  When nunki comes to deliver "m1"
  Then that verdict does not count
    And nothing is merged
```

Ce critère ne s'exécute qu'une fois OD-17 tranchée : elle dira comment un verdict ou un avis se garantit. D'ici là, nunki ne fusionne rien (BR-106, BR-175).

### AC-330 — Un conflit avec la base ouvre un lot de correction, et personne ne rebase la stack

- **Statut** : Validé
- **Vérifie** : UC-23, BR-169, BR-206, BR-332

```gherkin
@AC-330
Scenario: A base that moved on with a conflict opens a correction lot, and nobody rebases the stack
  Given the mission "m1" verified on "f1", delivered by nunki up to the merge
    And its base "b1" that moved on, in conflict with "f1"
  When nunki comes to merge "m1"
  Then nobody rebases the stack of "m1"
    And nothing is merged
    And a correction lot opens on top of the stack, that starts by integrating "b1"
```

### AC-331 — Un état illisible ne fait rien livrer

- **Statut** : Validé
- **Vérifie** : UC-23, BR-123, BR-192

```gherkin
@AC-331
Scenario: A delivery on a mission state that cannot be read sends nothing
  Given a project whose declared delivery goes up to the merge
    And the state of "m1" that cannot be read
  When nunki comes to deliver "m1"
  Then nothing is sent to the forge
    And nunki says it cannot read the state of "m1", never that "m1" has not started
```

### AC-332 — Un commit que la forge refuse dans une livraison par nunki est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-23, BR-165, BR-192

```gherkin
@AC-332
Scenario: A commit the forge refuses in a delivery by nunki is a major problem, and no pull request is opened
  Given a project whose declared delivery goes up to the merge
    And a forge that refuses the commit of the lot "L1" of "m1"
  When nunki sends "L1"
  Then no pull request is opened for "L1"
    And "m1" is handed back to the human arbiter on a major problem that names the reason of the forge
```

### AC-333 — Une pull request que la forge n'ouvre pas laisse le push fait, et nunki réessaie

- **Statut** : Validé
- **Vérifie** : UC-23, BR-165, BR-199

```gherkin
@AC-333
Scenario: A pull request the forge does not open leaves the push done, and nunki tries again
  Given the commit of the lot "L1" of "m1" sent to the forge by nunki
  When the forge does not answer the opening of the pull request
  Then the push stays done
    And nunki tries again at the next due time, without sending the commit again
```

### AC-334 — Un problème majeur après le push laisse la pull request ouverte et ne fusionne rien

- **Statut** : Validé
- **Vérifie** : UC-23, BR-181, BR-165

```gherkin
@AC-334
Scenario: A major problem after the push leaves the pull request open and merges nothing
  Given the feature pull request of "m1" open, its required checks not yet concluded
  When a major problem stops "m1"
  Then nothing is merged while it lasts
    And the push stays done, and the feature pull request of "m1" stays open
```

### AC-335 — Une proposition en attente va à l'agent arbitre avant que rien ne parte

- **Statut** : Remplacé par AC-278 (2026-12-23, *Proposition IA* de l'analyste métier, lot Q : une proposition se juge avant que le lot soit terminé, BR-185)
- **Vérifie** : UC-23, BR-149, BR-185

```gherkin
@AC-335
Scenario: A proposal of equivalence still pending goes to the arbiter agent before anything leaves
  Given a project whose declared delivery goes up to the merge
    And the mission "m1" verified, whose survivor "m-7" carries a proposal neither ratified nor refused
  When nunki comes to deliver "m1"
  Then nothing is sent to the forge
    And nunki submits the proposal on "m-7" to the arbiter agent, and applies its opinion
```

### AC-336 — Une forge muette à l'envoi n'est jamais lue comme un envoi fait

- **Statut** : Validé
- **Vérifie** : UC-23, BR-199, BR-165

```gherkin
@AC-336
Scenario: A forge that does not answer the send is never read as a send done
  Given a project whose declared delivery goes up to the merge
    And the forge that does not answer when nunki sends the commit of the lot "L1" of "m1"
  When nunki reads that silence
  Then no pull request is opened for "L1"
    And nunki tries again at the next due time
    And the commit is never sent twice once the forge has it
```

### AC-337 — Une écriture du commit fusionné interrompue est reprise depuis la forge

- **Statut** : Validé
- **Vérifie** : UC-23, BR-196, BR-197

```gherkin
@AC-337
Scenario: A merge whose record was interrupted is read again from the forge, then recorded
  Given the feature pull request of "m1" merged by the forge as "f1"
    And the record of "f1" in the state of "m1" interrupted
  When the delivery of "m1" resumes
  Then nunki reads "f1" and its date from the forge
    And the state of "m1" keeps "f1", and no merge is asked again
```

### AC-338 — Un prototype s'arrête à la pull request, sans verdict de sécurité ni mesure de mutation

- **Statut** : Validé
- **Vérifie** : UC-23, BR-66, BR-190, BR-191

```gherkin
@AC-338
Scenario: A prototype mission is delivered by nunki up to its pull request, without any security verdict or mutation measure asked
  Given a project whose declared delivery goes up to the merge
    And the mission "m1" at the prototype rigor, verified
  When nunki comes to deliver "m1"
  Then no security verdict and no mutation measure is asked
    And no pull request of "m1" has a security section
    And nunki merges nothing
```

### AC-339 — Un moteur de conteneurs arrêté pendant l'attente ne fait rien envoyer deux fois

- **Statut** : Validé
- **Vérifie** : UC-23, BR-196, BR-89

```gherkin
@AC-339
Scenario: A container engine that stops while nunki waits for the checks leaves the delivery to resume from its recorded step
  Given nunki waiting for the required checks of "m1", its pull request open
  When the container engine stops, then starts again
  Then the delivery of "m1" goes on from its recorded step
    And nothing is sent to the forge twice
```

### AC-340 — Une retenue levée relance la livraison à son étape

- **Statut** : Validé
- **Vérifie** : UC-23, BR-196, BR-195

```gherkin
@AC-340
Scenario: A hold lifted after it stopped the delivery resumes the delivery from its recorded step
  Given the delivery of "m1" stopped by a hold of the decider, its pull request open
  When the decider lifts the hold
  Then the delivery of "m1" resumes from its recorded step
    And nothing is sent to the forge twice
```

### AC-347 — Une base qui a avancé sans conflit est mise à jour par la forge avant la fusion

- **Statut** : Validé
- **Vérifie** : UC-23, BR-205, BR-193, BR-194

```gherkin
@AC-347
Scenario: A base that moved on without a conflict is merged into the feature branch by the forge before nunki merges
  Given the mission "m1" judged on "f1", its required checks green on "f1"
    And its base "b1" that moved on without a conflict
  When nunki comes to merge "m1"
  Then the forge updates the feature branch of "m1" without a rebase, as "u1"
    And no branch of a lot is updated
    And nunki merges only once every required check is green on "u1"
    And no human is called
```

### AC-348 — Une mise à jour qui porte autre chose que le commit jugé et la base ne fusionne rien

- **Statut** : Validé
- **Vérifie** : UC-23, BR-205, BR-194, BR-180

```gherkin
@AC-348
Scenario: An update of the forge that carries anything else than the judged commit and the base merges nothing
  Given the mission "m1" judged on "c3"
    And the update "u1" of its branch by the forge, which carries a change that is neither in "c3" nor in "b1"
  When nunki checks "u1"
  Then nothing is merged
    And "m1" is handed back to the human arbiter on a major problem that names "c3" and "u1"
```

### AC-349 — Un check rouge sur la mise à jour ouvre un lot de correction, qui part de ce commit

- **Statut** : Validé
- **Vérifie** : UC-23, BR-200, BR-205, BR-332

```gherkin
@AC-349
Scenario: A red required check on the update opens a correction lot, starting from that update
  Given a declared delivery that goes up to the merge
    And the update "u1" of the feature branch of "m1" by the forge, with the required check "tests" red on "u1"
  When nunki reads the checks of "m1"
  Then a correction lot starts from "u1", with "tests" as its cause
    And the next judged commit is sent without forcing the branch
    And nothing is merged
```

### AC-350 — Trop de mises à jour d'affilée sont un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-23, BR-205, BR-180

```gherkin
@AC-350
Scenario: A base that keeps moving on beyond the bound of the updates is a major problem
  Given the feature branch of "m1" updated by the forge as many times as the bound allows
  When its base moves on again before the merge
  Then nothing is merged
    And "m1" is handed back to the human arbiter on a major problem that names the bound
    And the feature pull request of "m1" stays open
```

### AC-351 — Après le lot de correction qui intègre la base, tout est vérifié de nouveau

- **Statut** : Validé
- **Vérifie** : UC-23, UC-14, BR-206, BR-91, BR-332

```gherkin
@AC-351
Scenario: Once a correction lot integrated the base, everything is verified again, and what the base brings is not held against the coder
  Given the correction lot "C1" of "m1" that integrated the base "b1" after a conflict, as "c4"
    And "b1" that brings a change on a path refused to "m1"
  When the verification of "m1" runs
  Then every control of "C1" is played on "c4"
    And the QA agent and the full security control of the feature are played again once "C1" is completed
    And the change brought by "b1" does not turn the perimeter gate red
```

### AC-352 — Un conflit avec la base, la borne des lots de correction atteinte, est un problème majeur

- **Statut** : Validé
- **Vérifie** : UC-23, BR-206, BR-333

```gherkin
@AC-352
Scenario: A conflict with the base and the correction lots spent is a major problem
  Given the mission "m1", delivered by nunki up to the merge, with three correction lots completed, the default bound
    And its base "b1" that moved on, in conflict with its judged commit
  When nunki comes to merge "m1"
  Then "m1" is handed back to the human arbiter on a major problem that names the conflict
    And nothing is merged
```

### AC-353 — L'agent arbitre lit le texte avant l'envoi, et le texte part inchangé

- **Statut** : Abandonné (2026-12-23, décideur, 2026-12-22, Q2.85 a : l'agent arbitre ne lit plus le texte des pull requests)
- **Vérifie** : UC-23, BR-207, BR-170

```gherkin
@AC-353
Scenario: The arbiter agent reads the pull request text before nunki sends anything
  Given the mission "m1" verified, whose pull request text describes no finding
  When nunki comes to deliver "m1"
  Then the arbiter agent reads the text before anything is sent to the forge
    And on its opinion "nothing to withhold" the text is published unchanged
```

### AC-354 — Le détail d'un constat tu trouvé dans le texte renvoie la mission au codeur

- **Statut** : Abandonné (2026-12-23, décideur, 2026-12-22, Q2.85 a : l'agent arbitre ne lit plus le texte des pull requests)
- **Vérifie** : UC-23, BR-207, BR-168, BR-192

```gherkin
@AC-354
Scenario: A withheld finding described in the pull request text sends the mission back to the coder
  Given a project that withholds the detail of findings
    And the pull request text of "m1" that describes a lifted finding
    And a volet left
  When the arbiter agent finds that detail in the text
  Then nothing is sent to the forge
    And "m1" goes back to the coder as a volet, with that passage as its cause
```

### AC-355 — Sans avis de l'agent arbitre, nunki ne publie que ce qu'il écrit lui-même

- **Statut** : Remplacé par AC-653 (2026-12-23, *Proposition IA* de l'analyste métier, lot Q, d'après Q2.85 a : le modèle fixe remplace le texte de nunki)
- **Vérifie** : UC-23, BR-207, BR-176

```gherkin
@AC-355
Scenario: Without an opinion on the text, nunki publishes only what it writes itself
  Given the arbiter agent that rendered no opinion on the pull request text of "m1", its attempts spent
  When nunki delivers "m1"
  Then the title and the body of the pull request carry no sentence written by an agent
    And the pull request says that the text of the mission is not published, and why
    And "m1" is not handed back to a human
```

### AC-356 — Un texte changé après l'avis est lu de nouveau

- **Statut** : Abandonné (2026-12-23, décideur, 2026-12-22, Q2.85 a : l'agent arbitre ne lit plus le texte des pull requests)
- **Vérifie** : UC-23, BR-207, BR-178

```gherkin
@AC-356
Scenario: A pull request text changed after the opinion is read again
  Given the opinion "nothing to withhold" of the arbiter agent on the pull request text of "m1"
    And the coder that changed that text in a volet
  When nunki comes to deliver "m1"
  Then the arbiter agent reads the new text before anything is sent to the forge
```

### AC-616 — Un constat tu de plus fait relire un texte inchangé

- **Statut** : Abandonné (2026-12-23, décideur, 2026-12-22, Q2.85 a : l'agent arbitre ne lit plus le texte des pull requests)
- **Vérifie** : UC-23, BR-207, BR-168

```gherkin
@AC-616
Scenario: An unchanged pull request text is read again when one more finding is withheld
  Given the opinion "nothing to withhold" of the arbiter agent on the pull request text of "m1"
    And one more finding of "m1" withheld since, the text unchanged
  When nunki comes to deliver "m1"
  Then the arbiter agent reads the text again, with this finding, before anything is sent to the forge
```

### AC-617 — Une mission vérifiée à sa limite est livrée

- **Statut** : Validé
- **Vérifie** : UC-23, BR-99, BR-192

```gherkin
@AC-617
Scenario: A verified mission at its token budget is still delivered
  Given the mission "m1" verified, and its token budget reached
  When nunki comes to deliver "m1"
  Then the feature pull request of "m1" opens
    And "m1" is not handed back for its token budget
```

### AC-618 — Le plafond de la lecture atteint, nunki ne publie que ce qu'il écrit

- **Statut** : Abandonné (2026-12-23, décideur, 2026-12-22, Q2.85 a : l'agent arbitre ne lit plus le texte des pull requests)
- **Vérifie** : UC-23, BR-207

```gherkin
@AC-618
Scenario: A reading that reaches its own limit leaves only what nunki writes
  Given the mission "m1" verified, its token budget reached
    And the reading of its pull request text in progress
  When this reading reaches its own limit without an opinion
  Then "m1" is sent to the forge with no sentence written by an agent in its pull request
    And the pull request says that the text of the mission is not published, and why
    And no other reading is launched for this delivery
```

### AC-619 — Un détail trouvé au-delà d'une limite rend la mission

- **Statut** : Abandonné (2026-12-23, décideur, 2026-12-22, Q2.85 a : l'agent arbitre ne lit plus le texte des pull requests)
- **Vérifie** : UC-23, UC-14, BR-207, BR-99

```gherkin
@AC-619
Scenario: A withheld detail found past a limit sends nothing and hands the mission back
  Given the mission "m1" verified, its token budget reached, and a volet left
  When the arbiter agent finds the detail of a withheld finding in the pull request text
  Then nothing is sent to the forge
    And no run of the coder is launched
    And "m1" is handed back to the human arbiter on a major problem that names the token budget
```

### AC-357 — Une mission garde son tour pendant la mise à jour de sa branche

- **Statut** : Validé
- **Vérifie** : UC-23, BR-198, BR-205

```gherkin
@AC-357
Scenario: A mission keeps its turn while the forge updates its branch and plays the checks
  Given the branch of "m2" updated by the forge after the merge of "m1" into "b1", its required checks not yet concluded
    And the mission "m4" ready to merge into "b1"
  When nunki waits for the checks of "m2"
  Then "m4" asks for its merge only once "m2" is merged or out of the delivery
```

### AC-358 — Une branche qui exige l'accord d'un humain arrête la livraison déclarée à la pull request

- **Statut** : Validé
- **Vérifie** : UC-23, BR-208, BR-190

```gherkin
@AC-358
Scenario: A target branch that requires a human approval stops the declared delivery at the pull request, said at the declaration
  Given the branch "b1" on which the forge requires the approval of a human
  When the decider declares a delivery up to the merge into "b1"
  Then nunki says that the delivery stops at the pull request, and why
    And a verified mission of base "b1" is sent and its pull request opens, and nunki merges nothing
```

### AC-359 — Le contrôle montre en ambre une branche où nunki ne peut pas fusionner seul

- **Statut** : Validé
- **Vérifie** : UC-25, BR-208, BR-35

```gherkin
@AC-359
Scenario: The check of the project shows amber a target branch where nunki may not merge alone
  Given a declared delivery up to the merge into "b1"
    And the branch "b1" on which the forge does not allow the declared merge method
  When the decider checks the project
  Then the line of the delivery into "b1" is amber
    And it says that the delivery stops at the pull request, and why
```

### AC-360 — Une forge muette ne vaut jamais permission de fusionner

- **Statut** : Validé
- **Vérifie** : UC-25, UC-23, BR-208, BR-34

```gherkin
@AC-360
Scenario: A forge that does not answer is never read as allowing nunki to merge alone
  Given a declared delivery up to the merge into "b1", never established with the forge
    And the forge that does not answer
  When the decider checks the project
  Then the line of the delivery into "b1" is not verified, with its reason
    And nothing is merged into "b1" until the forge has answered
```

### AC-361 — Une branche qui le permet laisse la livraison aller jusqu'à la fusion

- **Statut** : Validé
- **Vérifie** : UC-23, UC-25, BR-208

```gherkin
@AC-361
Scenario: A target branch that lets nunki merge alone keeps the declared delivery up to the merge
  Given the branch "b1", which requires no human approval and allows the declared merge method
  When the decider checks the project
  Then the line of the delivery into "b1" holds
    And the delivery of the project goes up to the merge into "b1"
```

### AC-408 — La pull request nomme une correction non attaquée, sans dire comment elle a été vérifiée

- **Statut** : Validé
- **Vérifie** : UC-22, UC-23, BR-167, BR-168, BR-189

```gherkin
@AC-408
Scenario: The pull request names an unattacked fix and who checked it, and withholds how
  Given a project that withholds the detail of the findings
    And a "MEDIUM" finding of the lot "L1" lifted as fixed by "c6" on the opinion of the arbiter agent
  When the pull request of "L1" is opened
  Then its security section says one "MEDIUM" finding fixed by "c6"
    And it names "c6" as not attacked by the security agent, checked by the arbiter agent
    And neither the reason nor the way the fix was checked is published
```

### AC-436 — Le décideur lit en entier ce qui sera publié, sans rien envoyer

- **Statut** : Validé
- **Vérifie** : UC-22, BR-229

```gherkin
@AC-436
Scenario: The decider can read the whole of what will be published before anything is sent
  Given the mission "m1" verified, with a departure from the rigor, a ruled survivor and a lifted finding
  When the decider asks what a push of "m1" would publish
  Then the remote and the base are shown, then the branch, the commit, the title and the whole body of each pull request
    And the bodies hold the note of departures, the note of decisions and the security section as they would be published
    And nothing is sent to the forge
```

### AC-437 — Un push est refusé quand ce qui partirait a changé depuis la lecture

- **Statut** : Validé
- **Vérifie** : UC-22, BR-229

```gherkin
@AC-437
Scenario: A push is refused when what would leave changed since the decider read it
  Given the decider who read what a push of "m1" would publish
    And a decision taken on "m1" since, which changes the note of decisions
  When the decider orders the push of "m1"
  Then the push is refused before anything is fetched from the slot
    And the refusal says that the note of decisions changed
    And nothing is sent to the forge
```

### AC-487 — Une mission fusionnée qui n'a rien à perdre est archivée sans geste

- **Statut** : Validé
- **Vérifie** : UC-24, BR-268, BR-270

```gherkin
@AC-487
Scenario: A merged mission with nothing to lose is archived without any gesture
  Given "m1" merged by nunki at the commit "f1"
    And a slot of "m1" with no commit missing from the main repository and no uncommitted work
  When nunki reads the merge on the forge
  Then "m1" is archived and its slot is destroyed
    And the report of "m1" still shows its verdicts, its decisions and "f1"
    And no human was asked for anything
```

### AC-488 — nunki ne force jamais une clôture

- **Statut** : Validé
- **Vérifie** : UC-24, BR-268, BR-269

```gherkin
@AC-488
Scenario: nunki never forces a closing
  Given "m1" merged, with an uncommitted file in its slot
  When nunki reads the merge on the forge
  Then "m1" is not archived and its slot is intact
    And the follow-up shows that file and the gesture that archives "m1"
    And nobody is notified
```

### AC-489 — Un abandon arrête le run et laisse les pull requests

- **Statut** : Validé
- **Vérifie** : UC-24, BR-266, BR-267

```gherkin
@AC-489
Scenario: Abandoning a mission stops its run and leaves its pull requests
  Given "m1" with a run of the coder in progress on "L2", and the pull request 12 of "L1" open
  When the decider abandons "m1" with the reason "no longer needed"
  Then the run is stopped and its commits are kept
    And the reason, the author and the date are recorded
    And the pull request 12 is still open and the answer names it
    And no later gesture can resume "m1"
```

### AC-490 — Une mission rendue ne s'archive pas

- **Statut** : Validé
- **Vérifie** : UC-24, BR-265

```gherkin
@AC-490
Scenario: A mission that was handed over cannot be archived
  Given "m1" handed over on a major problem
  When the decider archives "m1"
  Then the archiving is refused, naming the two ways: resume it or abandon it
    And its folder and its slot are unchanged
```

### AC-491 — Une clôture interrompue se finit au rejeu

- **Statut** : Validé
- **Vérifie** : UC-24, BR-269

```gherkin
@AC-491
Scenario: An interrupted closing is finished when it is replayed
  Given "m1" abandoned, with nothing to lose in its slot
    And its closing interrupted after its folder was filed and before its slot was destroyed
  When the closing of "m1" is replayed
  Then the slot of "m1" is destroyed
    And the filed folder is unchanged
```

### AC-512 — Le push du décideur met fin à la livraison par nunki

- **Statut** : Validé
- **Vérifie** : UC-22, UC-23, BR-203, BR-285

```gherkin
@AC-512
Scenario: A push ordered by the decider on a held mission ends the delivery by nunki
  Given "m1" delivered by nunki up to the merge, its pull request open
    And "m1" held by the decider
  When the decider pushes "m1"
    And the hold is lifted and the required checks turn green
  Then nunki does not merge "m1"
    And the follow-up says that the merge belongs to the decider
```

### AC-517 — Une mission jamais démarrée s'archive sans raison

- **Statut** : Validé
- **Vérifie** : UC-24, UC-10, BR-265

```gherkin
@AC-517
Scenario: A mission never started is archived without a reason
  Given the mission "m1" framed and never started
  When the decider archives "m1" without a reason
  Then the folder of "m1" is put away and stays readable
    And no slot is touched
    And the identifier "m1" is free
```

### AC-521 — La fusion d'une pull request ouverte à la main est lue sans geste

- **Statut** : Validé
- **Vérifie** : UC-24, UC-22, BR-287, BR-307, BR-268

```gherkin
@AC-521
Scenario: The merge of a pull request opened by hand is read without any gesture
  Given "m1" pushed by the decider, its pull request opened by hand, and nothing to lose in its slot
    And no monitor watching "m1" and no HQ session open
  When a human merges that pull request on the forge as "f1"
  Then "m1" is merged and its state keeps "f1"
    And "m1" is archived without any gesture
```

### AC-522 — Une forge muette ne conclut rien sur une mission poussée

- **Statut** : Validé
- **Vérifie** : UC-24, BR-309

```gherkin
@AC-522
Scenario: A silent forge concludes nothing about a pushed mission and is no major problem
  Given "m1" whose delivery ended at its open pull request
    And a forge that does not answer
  When nunki asks where the feature pull request of "m1" stands
  Then "m1" is held neither for merged nor for closed
    And "m1" is not handed over
    And the follow-up says since when the forge has been silent
```

### AC-523 — Une mission rendue que quelqu'un fusionne n'attend plus personne

- **Statut** : Validé
- **Vérifie** : UC-24, BR-307

```gherkin
@AC-523
Scenario: A handed-over mission that someone merges waits for nobody any more
  Given "m1" handed over on a major problem, its feature pull request open
  When a human merges that pull request on the forge
  Then "m1" is merged
    And the follow-up says that nobody is expected for "m1"
```

### AC-524 — Arrêtée à la pull request, une mission montre son check rouge sans rien renvoyer

- **Statut** : Validé
- **Vérifie** : UC-23, UC-15, BR-200, BR-308

```gherkin
@AC-524
Scenario: A delivery that ended at the pull request shows a red check and sends nothing back
  Given a declared delivery that stops at the pull request
    And the feature pull request of "m1" open, with the check "tests" red
  When the human asks where "m1" stands
  Then the check "tests" is shown red, with the date it was read
    And no correction lot is opened
    And no notification is sent for that check
```

### AC-540 — Un retrait met à jour les parts de nunki, et elles seules

- **Statut** : Validé
- **Vérifie** : UC-19, UC-23, BR-292, BR-227

```gherkin
@AC-540
Scenario: A withdrawn ruling brings only the parts written by nunki up to date
  Given the open pull request 12 of the lot "L1" of "m1", which says that nunki lifted a "MEDIUM" finding
  When "Alice" withdraws that lift
  Then the security section of the pull request 12 says that the lift was withdrawn, by whom and when
    And the text written by the coder is unchanged
    And no commit is sent and nothing is merged
```

### AC-541 — Une mise à jour qui échoue ne rend pas le push rouge

- **Statut** : Validé
- **Vérifie** : UC-22, BR-292, BR-165

```gherkin
@AC-541
Scenario: A failed update of the text does not turn a done push red
  Given the open feature pull request 12 of "m1"
    And a forge that accepts the commit and refuses the new text
  When the decider orders the push of "m1"
  Then the push is reported as done
    And the answer and the follow-up say that the published text is out of date, with the reason
```

### AC-542 — Les mots d'un humain sur la forge sont gardés

- **Statut** : Validé
- **Vérifie** : UC-22, BR-293

```gherkin
@AC-542
Scenario: Words a human edited on the forge are kept before they are replaced
  Given the open feature pull request 12 of "m1", where a reviewer added a paragraph on the forge
  When the decider orders the push of "m1"
  Then the edited text is kept in the record of "m1"
    And the answer, the follow-up and the pull request say that an edited text was replaced
    And the pull request does not quote it
```

### AC-543 — Un texte publié qui ne se lit pas n'est pas remplacé

- **Statut** : Validé
- **Vérifie** : UC-22, BR-293

```gherkin
@AC-543
Scenario: A published text that cannot be read is not replaced
  Given the open feature pull request 12 of "m1"
    And a forge that accepts the commit and does not give the published text
  When the decider orders the push of "m1"
  Then the published text is not replaced
    And the push is reported as done, and the text as not updated
```

### AC-547 — Rien n'est fusionné sur un texte périmé

- **Statut** : Validé
- **Vérifie** : UC-23, BR-292, BR-195

```gherkin
@AC-547
Scenario: Nothing is merged while the published text is out of date
  Given a declared delivery that goes up to the merge
    And the open feature pull request 12 of "m1", its required checks green
    And an update of its text that failed
  When nunki comes to merge "m1"
  Then no merge is asked for
    And the follow-up says that the published text is out of date, with the reason
```

### AC-593 — Un rapport sans constat n'est pas cité quand un constat de la mission est tu

- **Statut** : Validé
- **Vérifie** : UC-22, UC-23, BR-167, BR-168

```gherkin
@AC-593
Scenario: Once a finding of the mission is withheld, a later clean report is not quoted
  Given a project that withholds the detail of findings
    And the lot "L1" of "m1", whose "MEDIUM" finding was reported on "c4" and fixed in "c5"
    And its last security control that reported nothing on "c5"
  When the pull request of "L1" opens
  Then its security section says "nothing to report" and names "c5"
    And no word of any security report is in what nunki writes
```

### AC-594 — Aucune raison n'est citée quand un constat de la mission est tu

- **Statut** : Validé
- **Vérifie** : UC-23, BR-202, BR-168

```gherkin
@AC-594
Scenario: Once a finding of the mission is withheld, the note of decisions quotes no reason
  Given a project that withholds the detail of findings
    And the mission "m1" with a "MEDIUM" finding reported on its lot "L1"
    And the survivor "m-7" of "L2" judged equivalent on the opinion of the arbiter agent, with a reason
  When the pull request of "L2" opens
  Then its note of decisions names "m-7", the outcome "equivalent" and its author
    And it says that the reason is in the follow-up file, without quoting it
```

### AC-595 — Un lot ne part pas tant que son script de lancement changé n'a pas été attaqué

- **Statut** : Validé
- **Vérifie** : UC-22, BR-158, BR-204

```gherkin
@AC-595
Scenario: A lot whose launch script no security control attacked is not sent
  Given the lot "L1" of "m1", whose security control reported nothing on "c2"
    And its head commit "c3", in which the coder changed the launch script
  When nunki comes to send "L1"
  Then nothing is sent to the forge
    And the refusal names the security control that is due
```

### AC-645 — Un lot part avec sa pull request, posée sur celle du lot d'avant

- **Statut** : Validé
- **Vérifie** : UC-23, BR-338

```gherkin
@AC-645
Scenario: A completed lot is sent with its pull request on top of the one before
  Given a project whose declared delivery goes up to the pull request
    And the lot "L1" of "m1" sent, and the lot "L2" completed
  When nunki sends "L2"
  Then the pull request of "L2" opens toward the branch of "L1"
    And it shows only what "L2" brings
```

### AC-646 — Le premier lot vise la branche de la fonctionnalité

- **Statut** : Validé
- **Vérifie** : UC-23, BR-338

```gherkin
@AC-646
Scenario: The first lot targets the feature branch, put on the forge at the commit the mission starts from
  Given the mission "m1" started from the commit "b1", nothing of it on the forge yet
  When nunki sends its completed lot "L1"
  Then the feature branch is on the forge on "b1"
    And the pull request of "L1" opens toward the feature branch
    And nothing is sent to the base
```

### AC-647 — Un lot resté à envoyer attend tant qu'un constat est ouvert

- **Statut** : Validé
- **Vérifie** : UC-23, BR-338, BR-168

```gherkin
@AC-647
Scenario: A lot still to be sent waits while a finding of the mission is neither fixed nor lifted
  Given the lot "L2" of "m1" completed, which the silent forge did not receive
    And a finding of the full security control of "m1", neither fixed nor lifted
  When the forge answers again
  Then "L2" is not sent
    And no open pull request of "m1" says a word of the finding
```

### AC-648 — Sans check déclaré pour les lots, une forge muette ne retient pas le lot suivant

- **Statut** : Validé
- **Vérifie** : UC-23, UC-14, BR-339, BR-199

```gherkin
@AC-648
Scenario: A silent forge does not hold back the next lot when no check is declared for lots
  Given a project that declares no check for lots
    And the lot "L1" of "m1" completed, and a forge that does not answer
  When the lot "L2" is due
  Then the coder is launched on "L2"
    And nunki asks the forge again for "L1", without holding the slot
```

### AC-649 — Un refus que nunki ne sait pas lever arrête la mission dès le premier lot

- **Statut** : Validé
- **Vérifie** : UC-23, BR-339, BR-192

```gherkin
@AC-649
Scenario: A refusal nunki cannot lift is a major problem at once, not after the last lot
  Given a project that declares no check for lots, the lot "L1" of "m1" completed, and the coder at work on "L2"
  When the forge refuses the project token for "L1"
  Then "m1" is handed back to the human arbiter on a major problem that names the token
    And no lot of "m1" goes on
```

### AC-650 — Une pull request a ses quatre parties, puis les notes de nunki

- **Statut** : Validé
- **Vérifie** : UC-23, BR-340, BR-170

```gherkin
@AC-650
Scenario: A pull request carries its four parts in order, then the notes of nunki
  Given the lot "L1" of "m1" completed, with a decision taken on it
  When the pull request of "L1" opens
  Then its body carries the parts "What", "Why", "Changes" and "Testing", in this order, each filled in
    And the notes written by nunki come after them
```

### AC-651 — Une partie manquante est une tentative échouée du codeur

- **Statut** : Validé
- **Vérifie** : UC-14, BR-340, BR-91

```gherkin
@AC-651
Scenario: A text without its four parts keeps the lot from being finished
  Given the pull request text of the lot "L1", without a "Testing" part
  When the coder says that "L1" is finished
  Then the deliverable gate is red, and its reason names "Testing"
    And it is a failed attempt of the coder, not a volet
```

### AC-652 — Après un constat renvoyé, le texte gardé part avec une phrase fixe

- **Statut** : Validé
- **Vérifie** : UC-23, BR-341, BR-170

```gherkin
@AC-652
Scenario: After a security finding went back to the coder, the text kept before it is published with one fixed sentence
  Given the lot "L1" of "m1", whose text nunki kept when the coder said it was finished
    And a security finding sent back to the coder since, who changed that text
  When the pull request of "L1" opens
  Then its body carries the kept text, unchanged, then the fixed sentence
    And nothing the coder wrote after the finding is published
```

### AC-653 — Un lot de correction né d'un constat de sécurité prend le modèle fixe

- **Statut** : Validé
- **Vérifie** : UC-23, BR-341, BR-340

```gherkin
@AC-653
Scenario: A correction lot opened for a security finding takes its whole text from the fixed template
  Given the correction lot "C1" of "m1", opened for a finding of the full security control, then completed
  When the pull request of "C1" opens
  Then its four parts are filled in from the fixed template
    And no sentence written by the coder is in its title or its body
```

### AC-654 — Après un constat reçu, le message de chaque commit est remplacé avant les contrôles

- **Statut** : Validé
- **Vérifie** : UC-14, BR-341, BR-105, BR-297

```gherkin
@AC-654
Scenario: Once the coder received a finding in a lot, the message of every later commit is replaced before the controls
  Given a project that withholds the detail of findings
    And a finding of the lot "L1" that the coder received and fixed, then a volet of "L1" opened for a survivor
  When the run of that volet ends on the commit "c6", its end-of-run gates green
  Then the message of "c6" is replaced by the fixed sentence, its content unchanged
    And the controls of the lot are played only on the commit that carries the fixed sentence
```

### AC-655 — Une fusion interrompue ne laisse jamais une moitié de fonctionnalité

- **Statut** : Validé
- **Vérifie** : UC-23, BR-342, BR-196

```gherkin
@AC-655
Scenario: An interrupted merge leaves the base with the whole feature or none of it
  Given the mission "m1" of three lots, its merge asked, then nunki stopped before the answer
  When the base is read on the forge
  Then the base holds the three lots, or none of them
    And the delivery resumes by asking the forge where the merge stands
```

### AC-656 — Rien n'est fusionné tant qu'un lot n'est pas parti

- **Statut** : Validé
- **Vérifie** : UC-23, BR-342, BR-339, BR-195

```gherkin
@AC-656
Scenario: Nothing is merged while a lot of the stack has not left
  Given the mission "m1" verified, with its lot "L2" still to be sent to a silent forge
  When nunki comes to merge "m1"
  Then no merge is asked for
    And nunki asks the forge again for "L2"
```

### AC-657 — La fonctionnalité fusionnée ferme son ticket et les pull requests de ses lots

- **Statut** : Validé
- **Vérifie** : UC-23, UC-24, BR-343

```gherkin
@AC-657
Scenario: Once the feature is merged, its ticket and the pull requests left open are closed
  Given the mission "m1", whose framing names the ticket 40, and the pull request of its lot "L2" still open
  When the feature of "m1" is merged into its base
  Then the ticket 40 is closed
    And the pull request of "L2" is closed
```

### AC-658 — Un ticket qui ne se ferme pas ne défait rien

- **Statut** : Validé
- **Vérifie** : UC-23, UC-24, BR-343

```gherkin
@AC-658
Scenario: A ticket the forge does not close undoes nothing and is no major problem
  Given the feature of "m1" merged, and a forge that refuses to close the ticket 40
  When nunki asks to close it
  Then "m1" stays merged, and is not handed back
    And the follow-up says that the ticket 40 is still open
```

### AC-659 — La pull request d'un lot fermée sans fusion met fin à la livraison par nunki

- **Statut** : Validé
- **Vérifie** : UC-23, BR-285

```gherkin
@AC-659
Scenario: A lot pull request closed without a merge ends the delivery by nunki, and the lots go on
  Given the pull request of the lot "L1" of "m1", closed without a merge by someone else while "L2" is in progress
  When "L2" is completed, then "m1" is verified
  Then nothing more was sent to the forge
    And the decider is told that "m1" waits for the order to push
```

### AC-660 — Un commit d'un autre sur la branche d'un lot arrête la mission

- **Statut** : Validé
- **Vérifie** : UC-23, BR-194, BR-180

```gherkin
@AC-660
Scenario: A commit somebody else pushed on the branch of a lot is a major problem, and is not overwritten
  Given the branch of the lot "L1" of "m1" sent on "c1", where someone else pushed "x1"
  When nunki comes to send "L2"
  Then nothing is sent, and "x1" is still on the branch of "L1"
    And "m1" is handed back to the human arbiter on a major problem that names "c1" and "x1"
```

### AC-661 — La pull request d'un lot fusionnée par un humain ne fusionne pas la mission

- **Statut** : Validé
- **Vérifie** : UC-24, BR-197, BR-307

```gherkin
@AC-661
Scenario: A lot pull request merged by a human into the lot below does not make the mission merged
  Given "m1" pushed by the decider, its pull requests open
  When a human merges the pull request of the lot "L2" into the branch of "L1"
  Then "m1" is not held for merged, and its slot is not destroyed
    And the follow-up shows that merge
```

### AC-662 — Un lot de correction né d'un constat attend que le contrôle rejoué ne le rapporte plus

- **Statut** : Validé
- **Vérifie** : UC-23, BR-338, BR-335

```gherkin
@AC-662
Scenario: A correction lot opened for a security finding is sent only once the control played again no longer reports it
  Given the correction lot "C1" of "m1", opened for a finding of the full security control, then completed
    And the full security control not yet played again
  When nunki comes to send "C1"
  Then "C1" is not sent
    And it is sent once the full security control, played again, no longer reports the finding
```

### AC-663 — Un lot sans texte de pull request n'est pas terminé

- **Statut** : Validé
- **Vérifie** : UC-14, BR-340, BR-91

```gherkin
@AC-663
Scenario: A lot said to be finished without any pull request text is not completed
  Given the lot "L1" of "m1", for which the coder wrote no pull request text
  When the coder says that "L1" is finished
  Then the deliverable gate is red, and says that the text is missing
    And "L1" is not completed, and nothing of it is sent to the forge
```

### AC-664 — Une partie vide compte comme une partie manquante

- **Statut** : Validé
- **Vérifie** : UC-14, BR-340

```gherkin
@AC-664
Scenario: A part of the pull request text that is present and empty turns the deliverable gate red
  Given the pull request text of the lot "L1", whose "Why" part is present and empty
  When the coder says that "L1" is finished
  Then the deliverable gate is red, and its reason names "Why"
```

### AC-665 — La stack de la forge lie les pull requests des lots

- **Statut** : Validé
- **Vérifie** : UC-23, BR-344

```gherkin
@AC-665
Scenario: A project that declares the stack of the forge gets the lot pull requests linked in one stack
  Given a project that declares the stack of the forge, and the pull request of the lot "L1" of "m1" open
  When nunki sends "L2", then the correction lot "C1"
  Then the pull requests of "L1", "L2" and "C1" are linked in one stack on the forge
    And the feature pull request is not part of it
```

### AC-666 — Sans la stack de la forge, les mêmes pull requests s'ouvrent

- **Statut** : Validé
- **Vérifie** : UC-22, UC-23, BR-344, BR-342

```gherkin
@AC-666
Scenario: Without the stack of the forge, the pull requests are the same and only the link is missing
  Given the same mission "m1" of two lots in a project that declares the stack of the forge and in one that does not
  When each mission is delivered
  Then both have the same pull requests, with the same targets, commits, texts and order
    And both reach the base in one single merge
    And no pull request of the second project is linked
```

### AC-667 — Une stack que la forge refuse n'arrête rien

- **Statut** : Validé
- **Vérifie** : UC-23, BR-344, BR-192, BR-339

```gherkin
@AC-667
Scenario: A stack the forge refuses leaves the pull requests as they are and holds nothing
  Given a project that declares the stack of the forge, and a forge that refuses to link the pull requests of "m1"
  When the pull request of the lot "L2" opens
  Then it stays open toward the branch of "L1", and the lot "L3" is launched
    And "m1" is not handed back
    And the follow-up says that the stack is not made
```

### AC-668 — Le lot suivant attend les checks déclarés pour les lots

- **Statut** : Validé
- **Vérifie** : UC-23, UC-14, BR-339, BR-328

```gherkin
@AC-668
Scenario: The next lot waits for the checks the project declares for lots
  Given a project that declares the check "lint" for lots, and the pull request of the completed lot "L1" open
    And "lint" not yet concluded on it
  When the lot "L2" is due
  Then the coder is not launched on "L2", and the slot of "m1" is not held
    And the coder is launched on "L2" once "lint" is green
```

### AC-669 — Un check de lot rouge ouvre un lot de correction avant le lot suivant

- **Statut** : Validé
- **Vérifie** : UC-23, UC-14, BR-345, BR-332

```gherkin
@AC-669
Scenario: A red check declared for lots opens a correction lot before the next lot
  Given a project that declares the check "lint" for lots, and the planned lots "L1" and "L2" of "m1"
    And "lint" red on the pull request of "L1"
  When nunki reads the checks of "L1"
  Then the correction lot "C1" opens on top of "L1", with "lint" as its cause, and counts in the bound
    And "L1" stays completed
    And "L2" is launched only once "lint" is green on the pull request of "C1"
```

### AC-670 — Un check de lot qui ne démarre jamais est un problème majeur qui le nomme

- **Statut** : Validé
- **Vérifie** : UC-23, UC-14, BR-199, BR-339

```gherkin
@AC-670
Scenario: A check declared for lots that never starts is a major problem that names it
  Given a project that declares the check "lint" for lots, and a forge that never starts it on the pull request of "L1"
  When the waiting ceiling of "lint" passes
  Then "m1" is handed back to the human arbiter on a major problem that names "lint"
    And the coder is not launched on "L2"
```

### AC-671 — Un constat levé sans renvoi n'est jamais remis au codeur

- **Statut** : Validé
- **Vérifie** : UC-14, BR-346, BR-168

```gherkin
@AC-671
Scenario: A finding lifted without being sent back stays out of what the coder reads in a later volet
  Given a project that withholds the detail of findings
    And a "MEDIUM" finding of the lot "L1" lifted as an accepted risk, never sent back
  When a volet of "L1" opens for a survivor
  Then the coder reads that one "MEDIUM" finding is lifted, by whom and when
    And no word of the report nor of the reason of the lift is handed to it
```

### AC-672 — Le lot suivant ne reçoit rien de la correction d'un constat

- **Statut** : Validé
- **Vérifie** : UC-14, BR-346, BR-341

```gherkin
@AC-672
Scenario: The next lot receives nothing written about a finding fixed in the lot before
  Given a project that withholds the detail of findings
    And a "HIGH" finding of the lot "L1", fixed by the coder, "L1" completed
  When the coder is launched on the lot "L2"
  Then its run starts from a fresh harness session
    And neither the report nor the resume block and journal of the runs that fixed the finding are handed to it
    And the pull request of "L2" carries the text the coder wrote for "L2"
```

### AC-678 — Un lot de correction part du commit que la forge a fait, quelle que soit sa cause

- **Statut** : Validé
- **Vérifie** : UC-23, BR-332, BR-205, BR-206

```gherkin
@AC-678
Scenario: After an update by the forge, a correction lot opened for a conflict starts from the commit of the forge
  Given the feature branch of "m1" updated by the forge on "u1", checked as the judged commit plus the base only
    And the base that moved on again, in conflict with the stack
  When the correction lot "C1" opens
  Then "u1" is brought into the slot first, and the branch of "C1" starts from "u1"
    And the next sending of the feature is a plain advance, never forced
```

### AC-679 — L'agent QA reçoit le constat trouvé dans ses propres commits, et rien de ce qu'il écrit ensuite n'est publié

- **Statut** : Validé
- **Vérifie** : UC-14, BR-346, BR-341, BR-297, BR-105

```gherkin
@AC-679
Scenario: The QA agent receives the finding of its own commit, and the messages of its later commits are replaced
  Given a project that withholds the detail of findings
    And a "HIGH" finding of the mechanical security in the commit "w1" of the QA agent, that an agent can fix
  When the next attempt of the QA agent fixes it in the commit "w2", and reports a deviation on "AC-4"
  Then this attempt received the finding of "w1", and no word of any other withheld finding
    And the message of "w2" is replaced by the fixed sentence before the gates are played again, its content unchanged
    And the verdict of this attempt counts for the commit that carries the fixed sentence
    And the coder of the correction lot receives the failing test and "AC-4", and no other word of the QA agent
```

### AC-680 — Un check rouge sous un lot où il est vert n'ouvre aucun lot de correction

- **Statut** : Validé
- **Vérifie** : UC-23, BR-339, BR-345

```gherkin
@AC-680
Scenario: A check declared for lots, red below a lot where it is green, opens nothing and holds nothing
  Given a project that declares the check "lint" for lots
    And the lot "L2" and the correction lot "C1" on top of it, withheld for a finding, then sent together
    And "lint" red on the pull request of "L2" and green on the pull request of "C1"
  When nunki reads the checks of "m1"
  Then no correction lot opens
    And the pull request of the feature is opened without waiting for "lint" on "L2"
```

### AC-681 — Un test dont l'écart a été écarté n'ouvre plus de lot, et l'agent QA le corrige

- **Statut** : Validé
- **Vérifie** : UC-14, UC-23, BR-345, BR-331

```gherkin
@AC-681
Scenario: A lot check red only for a test whose deviation was set aside opens nothing, and the QA agent corrects that test
  Given the correction lot "C1" of "m1", opened for two deviations of the QA agent, one of them set aside
    And the check "tests", declared for lots, red on the pull request of "C1" for the test of that deviation only
  When nunki reads the checks of "C1"
  Then no correction lot opens, and the verification goes on
    And the QA agent is launched again with the reason, to correct this test
```

### AC-682 — Un check de lot rouge que le code ne cause pas ne retient plus la mission

- **Statut** : Validé
- **Vérifie** : UC-14, UC-23, BR-348, BR-321, BR-332, BR-333, BR-339, BR-292

```gherkin
@AC-682
Scenario: A red check declared for lots whose cause is outside the code no longer holds any lot
  Given a project that declares the check "lint" for lots, red on the pull request of "L1" because the CI is down
    And the correction lot "C1" opened for it, whose coder contests the check with a reason and commits nothing
  When the arbiter agent sets the cause aside
  Then "C1" is closed, adds nothing to the stack, and does not count in the bound of correction lots
    And no attempt of the coder is spent, and "L2" is launched
    And the follow-up and the pull request of "L1" still say "lint" is red, with this decision and its author
    And "lint" red on "L2" for the same cause opens no correction lot
    And no human is awaited
```

### AC-683 — Un check exigé rouge que le code ne cause pas bloque la fusion

- **Statut** : Validé
- **Vérifie** : UC-23, BR-348, BR-200, BR-193, BR-180

```gherkin
@AC-683
Scenario: A required check that is red for a cause outside the code still blocks the merge
  Given a declared delivery that goes to the merge, and the required check "tests" red on the pull request of the feature
    And the coder of the correction lot "C1" that contests it with a reason
  When the arbiter agent sets the cause aside
  Then nothing is merged, and no other correction lot opens
    And "m1" is handed back to the human arbiter on a major problem that names "tests", what the forge says of it, and the reason of the arbiter agent
```

### AC-684 — Une cause nouvelle fait d'un check écarté un rouge neuf

- **Statut** : Validé
- **Vérifie** : UC-23, BR-348, BR-345

```gherkin
@AC-684
Scenario: A check set aside for one cause opens a correction lot when the forge gives another cause
  Given the check "lint", declared for lots, set aside on "L1" because the CI is down
    And "lint" red on the pull request of "L2" for a cause that nunki cannot tell to be the same
  When nunki reads the checks of "L2"
  Then a correction lot opens on top of "L2", with "lint" as its cause
```

### AC-685 — Un check rouge contesté à tort revient au codeur

- **Statut** : Validé
- **Vérifie** : UC-14, BR-321

```gherkin
@AC-685
Scenario: A contested red check whose cause is in the code goes back to the coder
  Given the correction lot "C1" opened for the red check "lint", at its attempt 1
    And the coder that contests the check with a reason and commits nothing
  When the arbiter agent says that the check is founded
  Then "C1" resumes at the attempt 1 with both reasons
```

### AC-686 — Un test écarté que l'agent QA laisse tel quel n'ouvre aucun lot

- **Statut** : Validé
- **Vérifie** : UC-14, BR-332, BR-114

```gherkin
@AC-686
Scenario: A scenario set aside, left as it is, that fails again is a failed attempt of the QA agent
  Given the scenario of "AC-4", whose deviation the arbiter agent set aside, one attempt of the QA agent spent for it
    And the next run of the QA agent that leaves this scenario as it is
  When the scenario of "AC-4" fails again
  Then this is a second failed attempt of the QA agent
    And no correction lot opens
```

### AC-687 — Un même check écarté deux fois sur la même pull request compte dans la borne

- **Statut** : Validé
- **Vérifie** : UC-23, BR-333, BR-348

```gherkin
@AC-687
Scenario: The second correction lot opened for the same check on the same pull request counts, even when its cause is set aside
  Given the check "lint" set aside once on the pull request of "L1", its correction lot closed and not counted
    And "lint", played again on this same pull request, red for another cause, and the correction lot "C2" opened for it
  When the arbiter agent sets this cause aside too
  Then "C2" is closed and adds nothing to the stack
    And "C2" counts in the bound of correction lots
```

### AC-688 — Un check sans conclusion sous le lot parti le plus haut ne retient rien

- **Statut** : Validé
- **Vérifie** : UC-23, BR-339, BR-199

```gherkin
@AC-688
Scenario: A check that never starts below the topmost lot sent holds nothing
  Given a project that declares the check "lint" for lots
    And the lots "L1" and "L2" sent together, "lint" never started on the pull request of "L1" and green on the pull request of "L2"
  When nunki reads the checks of "m1"
  Then the verification goes on without waiting for "lint" on "L1"
    And no waiting ceiling runs for it
```
