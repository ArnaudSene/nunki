# 02 — Exigences fonctionnelles — nunki

| Statut | Version | Date | Gate |
|---|---|---|---|
| Révisé | 1.1 | 2026-12-28 | G2 : validée le 2026-12-28 ; BR-339 précisée le même jour par le décideur (Q2.104 a) |

**Sigles et préfixes**, développés une fois pour tout le fichier : SRC (Source), SH (Stakeholder, partie prenante), BO (Business Objective, objectif métier), C (Constraint, contrainte), OD (Open Decision, décision ouverte), UC (Use Case, cas d'utilisation), BR (Business Rule, règle métier), IR (Interaction Requirement, exigence d'interaction), H (hypothèse), HQ (Headquarters, le poste de commandement), IA (intelligence artificielle), CI (Continuous Integration, intégration continue).

Ce livrable porte les étapes 1 à 9 de l'atelier de la phase 2 : les acteurs, l'inventaire, les scénarios, les règles, les critères d'acceptation, les exigences d'interaction et les compléments (§ 5). Les réponses du décideur à Q2.53 à Q2.63 y sont reportées (2026-12-22). La relecture critique est faite ; ses corrections qui ne dépendent pas du décideur sont reportées (lot M), et les réponses du décideur à Q2.64, Q2.65, Q2.67 à Q2.69 et Q2.71 à Q2.74 aussi (lot N). Ses réponses à Q2.66, Q2.70 et Q2.75 à Q2.77 le sont aussi (lot O) : le contrôle du travail des agents, par des nombres et par un jugement sur le fond, est écrit en BR-316. Le flux par stack, une mission par ticket et une pull request par lot (Q2.80, Q2.83 à Q2.95), y est reporté (lot Q, 2026-12-23). Les réponses à Q2.96 à Q2.100 et à OD-58, avec les corrections de la seconde relecture du flux, le sont aussi (lot R, 2026-12-27), comme les corrections des deux relectures du texte final et la réponse à Q2.103 (lot S, 2026-12-27). Le décideur a validé G2 le 2026-12-28. La marque *Proposition IA* reste dans les éléments pour dire d'où vient un choix : elle ne dit plus qu'il attend une validation. Ce livrable est transposé en mode *Proposition* (principes § 16) depuis SRC-1 (l'existant, gardé par défaut), le périmètre de `01-scoping.md` et les propositions de SRC-2, chacune marquée comme telle. L'inventaire et ses priorités sont acceptés par le décideur le 2026-12-15 (Q2.1 à Q2.6, `STATE.md` § 4).

## 1. Conventions

Cadre Volere pour les exigences, Example Mapping pour les exemples. Chaque règle porte : **Règle**, **Critère de conformité**, **Exemples**, **Source**, **Justification**, **Priorité**.

Un critère de conformité doit produire un test qui échoue de façon déterministe. Ceux qui attendent une valeur du décideur sont marqués **[seuil à fixer]** et rattachés à une OD (décision ouverte).

Priorité : *Must* si le relâchement produit une erreur irrattrapable ou silencieuse ; *Should* s'il produit une erreur coûteuse mais visible ; *Could* pour le confort ; *Won't* pour l'exclu de cette version.

<!-- Un outil lit ce fichier (contrat de spec, docs/spec-contract.md du guide). Chaque élément est un
     titre « ### X-n — Titre » suivi de ses champs « - **Libellé** : valeur » ; garder les libellés.
     Chaque élément a un Statut : Proposé, Validé, Abandonné ou Remplacé par X-n.
     Un lien s'écrit dans l'élément qui dépend de l'autre : une règle cite ses cas d'utilisation,
     un critère cite ce qu'il vérifie ; les liens inverses sont calculés dans traceability.md. -->

<!-- Un livrable long peut se découper en parties (contrat de spec § 3.1) : placer des blocs dans
     des fichiers `02-functional-requirements/<partie>.md`, lus dans l'ordre alphabétique, et lister
     chaque partie dans ce fichier avec un lien. Ce fichier garde son en-tête et l'inventaire des
     cas d'utilisation ; une partie contient des blocs et n'a pas d'en-tête. -->

## 2. Acteurs

| Acteur | Partie prenante | Description |
|---|---|---|
| Décideur | SH-1 | Le propriétaire des dépôts orchestrés. Son nom est déclaré à la préparation du projet (BR-289 ; décideur, 2026-12-22, Q2.62 a). Il prépare un projet, rédige et découpe la spécification, cadre les missions, tranche ce qui lui revient et ordonne le push. Dans la version cible, il pose d'avance les règles sous lesquelles nunki tranche et livre seul. Acteur principal de la plupart des cas |
| Développeur extérieur | SH-11 | Tient, sur ses propres dépôts et avec sa propre session HQ, les cas d'utilisation du décideur. Aucun cas ne lui est propre (H-10) |
| Arbitre humain | SH-1, SH-4 | La personne que le cadre d'une mission désigne pour trancher ce qui en revient : par défaut celle qui l'a cadrée, sinon un humain désigné (SRC-1 § 4.3), qui a accès au HQ (BR-291 ; décideur, 2026-12-22, Q2.53 a). Sur les projets du décideur, c'est lui. Dans la version cible, il n'est appelé que sur un problème majeur ; l'agent arbitre donne son avis sur le reste (décideur, 2026-12-21, Q2.34 ; 2026-12-22, Q2.37 a) |
| Session HQ | SH-2 | L'assistant IA interactif qui tient le HQ pour le décideur. Il lance la vérification, suit les missions et intervient sur les agents. Il n'orchestre pas, ne juge pas le fond du travail, et ne pousse, ne retient, ne freine et ne reprend que sur l'ordre de l'humain (SRC-1 § 2, § 4.2 ; BR-288 ; décideur, 2026-12-22, Q2.77 a). Un geste qu'il fait sur l'ordre du décideur compte comme une intervention du décideur (décideur, 2026-12-15, Q2.5 a) |
| Agents | SH-3 | Dans la version cible : l'agent codeur ; l'agent code reviewer, qui juge chaque lot (BR-115), et le travail en cours sur un signal (BR-317) ; l'agent QA, qui juge la fonctionnalité finie (BR-331) ; l'agent security (BR-334, BR-335) ; l'agent arbitre ; ainsi que l'aide à la spécification et le découpage si nunki les lance (Q1.22). L'intégrateur de l'existant et l'agent d'évaluation disparaissent (décideur, 2026-12-22, Q2.87, Q2.89). Acteurs secondaires de la vérification d'une mission ; aucun cas ne les a pour acteur principal (décideur, 2026-12-15, Q2.1 a) |
| Agent arbitre | SH-3 | Un agent que nunki lance, distinct de ceux dont il départage le travail, pour donner son avis, sur appel seulement, sur ce qui reste à trancher en cours de mission : les survivants de mutation, les constats de sécurité que le codeur n'a pas corrigés, une campagne incomplète, une correction que des tests seuls apportent (Q2.49 b), un écart de conformité qui ne repart pas seul (BR-314), un jugement, un écart ou un check rouge que le codeur conteste (BR-321), une mission jugée impossible (Q2.80). Il ne lit pas le texte des pull requests d'office (Q2.85 a). Son avis n'est pas une décision : nunki décide d'après lui, par les règles que le décideur a posées (C-10) ; une équivalence n'en demande pas (BR-174). Chaque décision est gardée dans l'état de la mission et écrite dans le fichier de suivi ; ce que la pull request en publie suit BR-167, BR-168 et BR-202. Acteur secondaire, comme les autres agents (Q2.1 a) (décideur, 2026-12-21, Q2.34 ; 2026-12-22, Q2.35 a, Q2.40 a, Q2.85 a, Q2.93 e) |
| Relecteur humain d'une pull request | SH-4 | Relit sur la forge une pull request que nunki a ouverte. Il n'agit pas sur nunki, et aucun cas ne l'a pour acteur principal |
| Forge et CI | SH-7 | Système externe, acteur secondaire. Il reçoit le push et la pull request ; dans la version cible, il joue ses checks sur la branche et reçoit la fusion. Sa protection de branche tient l'une des restrictions (SRC-1 § 3.2) |
| Harnais et abonnement | SH-6 | Système externe, acteur secondaire. Il exécute un agent pour nunki ; ses fenêtres de consommation et ses pannes s'imposent aux missions (SRC-1 § 4.3) |
| Fournisseurs tiers | SH-8 | Systèmes externes, acteurs secondaires : les services réels qu'une mission déclare, que seul l'agent QA atteint (BR-116), dont un palier de test que deux missions peuvent partager (SRC-1 § 2, § 7) |

SH-5 (les projets orchestrés) est le sujet des missions, pas un acteur. SH-9 (les lecteurs des pull requests publiées) n'agit pas sur nunki. SH-10 (les acteurs hostiles) n'a pas de cas d'utilisation : ce qu'il menace se traite en phase 9.

## 3. Inventaire des cas d'utilisation

<!-- Identifiant et titre de chaque cas d'utilisation, dans l'ordre de la section 4. L'outil vérifie que
     cette liste correspond aux cas d'utilisation définis plus bas. -->

| Id | Titre |
|---|---|
| UC-1 | Rendre un dépôt existant orchestrable |
| UC-2 | Donner à chaque mission un slot neuf, détruit à son archivage |
| UC-3 | Construire l'environnement d'un slot aux versions du projet |
| UC-4 | Changer la version épinglée d'une branche sans bloquer les autres slots |
| UC-5 | Répartir les missions entre ses abonnements |
| UC-6 | Déclarer d'avance ce que nunki peut trancher et livrer seul |
| UC-7 | Rédiger la spécification d'une fonctionnalité avec l'aide |
| UC-8 | Valider une spécification avant toute mission |
| UC-9 | Découper une mission en lots et faire relire le découpage |
| UC-10 | Cadrer une mission et faire valider son cadre |
| UC-11 | Recadrer une mission |
| UC-12 | Approuver les services d'un projet |
| UC-13 | Faire exécuter un plan de missions selon leurs dépendances |
| UC-14 | Faire vérifier une mission jusqu'à son verdict |
| UC-15 | Suivre une mission |
| UC-16 | Être prévenu de chaque arrêt qui attend quelqu'un |
| UC-17 | Intervenir sur un agent en cours |
| UC-18 | Trancher les survivants qu'une mission rend |
| UC-19 | Trancher les constats de sécurité d'une mission |
| UC-20 | Reprendre une mission rendue à l'humain |
| UC-21 | Relire une mission vérifiée et renvoyer au codeur ce qui est refusé |
| UC-22 | Pousser une mission vérifiée et ouvrir ses pull requests |
| UC-23 | Livrer une mission lot par lot, jusqu'à la fusion, sans geste du décideur |
| UC-24 | Clore une mission |
| UC-25 | Contrôler l'état d'un dépôt et de ses garde-fous |
| UC-26 | Mesurer la dette de mutation du projet hors mission |
| UC-27 | Solder la dette de mutation du projet |
| UC-28 | Déclarer les faux positifs de secrets et les dépendances à conserver |
| UC-29 | Enchaîner une mission dépendante sans attendre la fusion |
| UC-30 | Mettre à jour une base d'avis depuis nunki |

## 4. Parties

Les cas d'utilisation, leurs règles, leurs critères et leurs exigences d'interaction sont rangés par parties (contrat de spec § 3.1), lues dans l'ordre ci-dessous. Une règle commune à plusieurs parties est écrite dans la partie de son premier cas. Chaque cas retenu porte tous ses champs ; « — » marque un champ laissé vide dans un cas écarté de cette version (*Won't*). La source de chaque cas suit son bloc : SRC-1 pour l'existant, un point du périmètre de `01-scoping.md` pour une amélioration, et une section de SRC-2 avec ses OD pour une proposition.

- [Projet, slots et environnement : UC-1 à UC-5](02-functional-requirements/01-project.md)
- [Règles posées d'avance, spécification et découpage : UC-6 à UC-9](02-functional-requirements/02-specification.md)
- [Cadrer, lancer, suivre et piloter une mission : UC-10 à UC-17, UC-13 étant mis de côté](02-functional-requirements/03-mission.md)
- [Trancher, reprendre et relire : UC-18 à UC-21](02-functional-requirements/04-rulings.md)
- [Livrer et clore : UC-22 à UC-24](02-functional-requirements/05-delivery.md)
- [Garde-fous et dette du projet : UC-25 à UC-30](02-functional-requirements/06-guards.md)

## 5. Compléments

Écrits à l'étape 7 de l'atelier (guide, phase 2, § 2.6), le 2026-12-22, à partir des règles. Ils citent les cas et les règles, et n'en ajoutent aucune : s'ils s'en écartent, la règle l'emporte. « Non dit » marque un point qu'aucune règle ne fixe.

### 5.1 Cycle de vie d'une mission

```mermaid
stateDiagram-v2
    state "Non démarrée" as NotStarted
    state "En cours" as Running
    state "Rendue à l'arbitre humain" as HandedBack
    state "Vérifiée" as Verified
    state "En livraison par nunki" as Delivering
    state "Livraison finie avant la fusion" as DeliveredUnmerged
    state "Pull request fermée sans fusion" as ClosedUnmerged
    state "Fusionnée" as Merged
    state "Abandonnée" as Abandoned
    state "Archivée" as Archived
    [*] --> NotStarted : cadrer
    NotStarted --> Running : démarrer
    NotStarted --> Archived : archiver
    Running --> Running : lot suivant, volet ou lot de correction
    Running --> Verified : tout ce qui est dû est vert
    Running --> HandedBack : problème majeur
    HandedBack --> Running : reprendre
    HandedBack --> Delivering : reprendre une livraison
    HandedBack --> Merged : fusion par un humain
    HandedBack --> ClosedUnmerged : fermée sur la forge
    Verified --> Delivering : livraison déclarée
    Verified --> DeliveredUnmerged : aucune livraison déclarée
    Verified --> Running : lot de correction, retrait ou recadrage
    Verified --> HandedBack : problème majeur
    Delivering --> Merged : fusion par nunki ou par un autre
    Delivering --> DeliveredUnmerged : arrêt à la pull request, ou push du décideur
    Delivering --> ClosedUnmerged : fermée sur la forge
    Delivering --> Running : lot de correction, retrait ou recadrage
    Delivering --> HandedBack : problème majeur
    DeliveredUnmerged --> Merged : fusion par un humain
    DeliveredUnmerged --> Running : renvoi, retrait ou recadrage
    DeliveredUnmerged --> ClosedUnmerged : fermée sur la forge
    DeliveredUnmerged --> Archived : archiver
    ClosedUnmerged --> Running : renvoi, retrait ou recadrage
    ClosedUnmerged --> Merged : rouverte et fusionnée par un humain
    ClosedUnmerged --> Archived : archiver
    Running --> Merged : la forge la dit déjà fusionnée
    Running --> Abandoned : abandonner
    HandedBack --> Abandoned : abandonner
    Verified --> Abandoned : abandonner
    Delivering --> Abandoned : abandonner
    DeliveredUnmerged --> Abandoned : abandonner
    ClosedUnmerged --> Abandoned : abandonner
    Abandoned --> Merged : la forge la dit déjà fusionnée
    Abandoned --> Archived : archiver
    Merged --> Archived : archiver
    Archived --> [*]
```

« En cours » réunit tous les lots, puis la fin de la fonctionnalité. Les étapes d'un lot (codage, portes, mutation, code review, sécurité, contre-épreuve), puis celles de la fin (intégration de la base, QA, contrôle complet de la fonctionnalité, contre-épreuve), suivent l'ordre de BR-92. Un lot terminé peut déjà partir vers la forge, alors que la mission est encore en cours (BR-90). Pendant le codage, l'agent code reviewer n'est appelé que sur un signal, sans changer l'état de la mission (BR-317 ; Q2.84).

| État | Comment on y entre | Comment on en sort, et par qui |
|---|---|---|
| Non démarrée | Le décideur cadre la mission et la découpe en lots (UC-10, UC-9 ; BR-63). Un démarrage refusé ou interrompu l'y laisse (BR-86) | Démarrée par le décideur (BR-68). Archivée par le décideur, sans raison à donner (BR-265) |
| En cours | Un démarrage fait en entier (BR-86), une reprise (BR-259), un volet (BR-109), un lot de correction (BR-332), un retrait (BR-305) ou un recadrage qui rend une étape due (BR-249) | Vérifiée, par nunki, quand chaque lot est terminé et que tout ce qui est dû à la fin est vert (UC-14). Rendue, par nunki, sur un problème majeur (BR-181). Abandonnée par un humain nommé (BR-266). Tenue pour fusionnée, si la forge révèle qu'un humain a fusionné une pull request déjà ouverte (BR-264, BR-306, BR-307) |
| Rendue à l'arbitre humain | Un problème majeur, dans l'un de ses quatre cas (BR-180), dont une limite de la mission atteinte (BR-99), les volets d'un lot ou les lots de correction épuisés (BR-109, BR-333), une mission jugée impossible telle que cadrée (BR-319), un moteur de conteneurs muet au-delà du plafond (BR-283), un moniteur arrêté sur une erreur (BR-225) et un état de mission illisible, qui attend le décideur (BR-294) | Reprise par un humain nommé, une fois la cause levée (BR-256, BR-257) : elle repart où elle s'était arrêtée (BR-259). Abandonnée (BR-266) ; quand son état ne se lit pas, le décideur le met d'abord de côté (BR-295). Un recadrage ou un retrait n'en fait pas sortir (BR-248, BR-305). Si un humain fusionne ou ferme entre-temps la pull request restée ouverte (BR-181), nunki le lit seul (BR-287) |
| Vérifiée | Chaque lot est terminé, et tout ce qui est dû à la fin est vert sur le commit de tête de la stack (UC-14) | nunki la livre (BR-190), ou elle attend l'ordre du décideur (UC-22), comme toute mission que nunki ne livre plus seul (BR-285). Un renvoi, un retrait ou un recadrage la remet en cours (BR-263, BR-305, BR-249) |
| En livraison par nunki | La mission est vérifiée, rien ne la tient, et la livraison déclarée l'envoie (BR-190). La livraison a commencé plus tôt, au premier lot terminé : les lots partent pendant que la mission est en cours, et le suivant peut attendre leurs checks (BR-203, BR-338, BR-339) | Fusionnée (BR-197). Arrêtée à la pull request (BR-190). Retenue, puis poussée par le décideur : la livraison par nunki finit là (BR-203, BR-285). Une pull request de la stack fermée par un humain (BR-196). Remise en cours par un lot de correction (BR-332), un renvoi (BR-264), un retrait (BR-305) ou un recadrage (BR-246). Rendue (BR-192, BR-194, BR-199, BR-201, BR-205) |
| Livraison finie avant la fusion | La livraison déclarée s'arrête là, ou aucune n'est déclarée (BR-190), ou le décideur a poussé lui-même (BR-285). Un push qu'il ordonne ensuite ne l'en fait pas sortir (BR-157) | Fusionnée par un humain sur la forge, ou fermée sans fusion : nunki le lit seul, qui que ce soit qui ait ouvert la pull request (BR-287), et le décideur est prévenu d'une fermeture (UC-16). Un conflit ou un check rouge se lit au suivi, et n'est pas renvoyé seul au codeur (BR-308). Archivée par le décideur (BR-265). Renvoyée, recadrée ou abandonnée (BR-264, BR-249, BR-266) |
| Pull request fermée sans fusion | Un humain ferme l'une des pull requests de la mission vérifiée, et nunki le lit (BR-196, BR-307). Fermée pendant les lots, la mission reste en cours, puis attend l'ordre du décideur (BR-285) | Archivée par le décideur (BR-265), ou abandonnée (BR-266). Un renvoi la remet en cours (BR-264), mais nunki ne rouvre pas la pull request et ne pousse plus rien seul : le décideur ordonne le push, qui ouvre celles qui manquent (BR-285). Si un humain la rouvre et la fusionne, nunki le lit (BR-287) |
| Fusionnée | La forge le dit, que la fusion soit de nunki ou d'un autre (BR-197) | Archivée par nunki quand il n'y a rien à perdre et que rien ne la retient (BR-268), sinon par le décideur, qui force (BR-228) |
| Abandonnée | Un humain nommé, avec sa raison (BR-266) | Archivée par le décideur (BR-265). Tenue pour fusionnée si la forge le révèle ensuite (BR-266). Jamais reprise (BR-260) |
| Archivée | Le décideur, ou nunki seul (BR-265, BR-268). Une mission jamais démarrée aussi | Aucune sortie. Son compte rendu se lit toujours (BR-270), et son identifiant est libre (BR-63) |

**Ce qui se superpose à un état.** La retenue et le gel ne sont pas des étapes : le flux reste où il était (BR-119, BR-134).

| Superposé | Posé par | Levé par | Effet |
|---|---|---|---|
| Retenue | Un humain, avec sa raison (BR-130), ou la session HQ sur son ordre et à son nom (BR-288) ; le frein d'urgence, serré de même, la pose aussi (BR-135) | La reprise d'UC-17, qu'un humain fait ou ordonne (BR-136, BR-288), jamais celle d'UC-20 (BR-260) | Aucun run ni aucune campagne ne part (BR-119), et nunki ne fusionne rien (BR-195). Le décideur peut pousser pendant ce temps, et la livraison par nunki finit alors (BR-203, BR-261, BR-285) |
| Gel | Un humain, ou la session HQ sur son ordre, quand un run existe (BR-134, BR-128, BR-288) | La reprise d'UC-17, qu'un humain fait ou ordonne (BR-136, BR-288) | Les conteneurs sont suspendus tels quels. Un fournisseur réel que le run tenait reste pris (BR-116) |
| Attente | nunki : une fenêtre du compte (BR-98), un harnais (BR-97), un moteur de conteneurs (BR-283), un fournisseur réel (BR-116), la forge ou un check (BR-199), un tour de fusion (BR-198) | nunki seul. Celles d'un harnais, du moteur, de la forge et d'un check ont un plafond, puis deviennent un problème majeur ; celui de la forge et d'un check court dès qu'elle seule empêche la mission d'avancer (BR-199) | Personne n'est attendu, et rien n'est notifié (BR-210) |
| État illisible | Une lecture qui échoue (BR-123) | L'état réparé hors de nunki, puis une reprise (BR-257, BR-294) ; ou le décideur, qui le met de côté après avoir vu la perte (BR-295) | Problème majeur, notifié ; rien n'est conclu, lancé ni reconstruit (BR-294). La reprise, l'archivage et toute décision sont refusés tant qu'il dure (BR-260, BR-265, BR-140) |
| État mis de côté | Le décideur (BR-295) | Rien ne le lève : la mission s'abandonne, puis s'archive (BR-266, BR-265), et une nouvelle la refait. Fusionnée sur la forge, elle s'archive sans abandon (BR-295) | La mission n'est jamais dite « pas démarrée ». L'état abîmé est gardé (BR-270) |

Deux autres objets ont un état.

```mermaid
stateDiagram-v2
    state "Notification due" as Due
    state "Acceptée par le canal" as Accepted
    state "Abandonnée" as GivenUp
    state "Sans objet" as Moot
    [*] --> Due : arrêt à notifier
    Due --> Due : essai échoué
    Due --> Accepted : le canal accepte
    Due --> GivenUp : plafond d'essais atteint
    Due --> Moot : arrêt levé avant l'envoi
    Accepted --> [*]
    GivenUp --> [*]
    Moot --> [*]
```

La notification suit BR-215, BR-217, BR-218 et BR-220 ; son sort ne change rien à la mission (BR-219).

```mermaid
stateDiagram-v2
    state "À venir" as Planned
    state "En cours" as InProgress
    state "Fini par le codeur" as Finished
    state "Terminé" as Completed
    state "Fermé sans suite" as Closed
    [*] --> Planned : découper, ou un rouge qui n'est celui d'aucun lot en cours
    Planned --> InProgress : le lot précédent est terminé, les checks déclarés pour les lots verts ou écartés
    InProgress --> InProgress : tentative échouée
    InProgress --> Finished : le codeur le dit, portes de fin de run vertes
    Finished --> InProgress : contrôle rouge, un volet
    Finished --> Completed : tous ses contrôles sont verts
    InProgress --> Closed : lot de correction sans plus aucune cause
    Finished --> Closed : de même
    Completed --> [*]
    Closed --> [*]
```

Un lot suit BR-94, BR-108, BR-109, BR-328 et BR-329. Un lot de correction naît d'un rouge qui n'est celui d'aucun lot en cours, et suit le même chemin (BR-332, BR-333, BR-345) ; sans plus aucune cause, il est fermé sans suite, et ne pose rien. Un lot terminé ne revient jamais en arrière. Le plan de missions, qui avait son propre cycle, est mis de côté avec UC-13 (décideur, 2026-12-23, Q2.94 a).

### 5.2 Matrice rôle × action

Le développeur extérieur (SH-11) tient la colonne du décideur, sur ses propres dépôts : aucune ligne ne lui est propre (H-10). L'arbitre humain est celui que le cadre nomme ; sur les projets du décideur, c'est lui. « Humain nommé » est tout autre humain que le système sait nommer (BR-171). Pour les gestes que BR-289 réserve, le système vérifie que celui qui demande porte le nom déclaré du décideur.

**oui** : le rôle fait le geste de lui-même. **ordre** : il le fait sur l'ordre d'un humain, et ce geste compte comme celui de cet humain (Q2.5 a). **seul** : nunki le fait sans geste d'un humain, par une règle. **—** : aucune règle ne le lui donne.

| Action | Décideur | Arbitre humain | Humain nommé | Session HQ | nunki | Agents | Règles |
|---|---|---|---|---|---|---|---|
| Préparer un dépôt, rafraîchir ses fragments | oui | — | — | ordre | — | — | UC-1 ; BR-1, BR-3, BR-7 |
| Construire l'environnement | oui | oui | oui | ordre | seul, quand un lancement le demande | — | UC-3 ; BR-223 ; le nom du décideur n'est pas demandé (BR-289) |
| Contrôler le projet | oui | oui | oui | ordre | — | — | UC-25 ; le nom du décideur n'est pas demandé (BR-289) |
| Déclarer les règles d'avance et la livraison | oui | — | — | ordre | — | — | UC-6 ; BR-235 |
| Déclarer un compte | oui | — | — | ordre | — | — | UC-1, UC-5 ; BR-233 |
| Déclarer ou changer le nom du décideur | oui | — | — | ordre | — | — | UC-1 ; BR-289, BR-290 |
| Poser un jeton ou un secret | oui | — | — | — | dit où, et s'il est là, sans le montrer | — | UC-1 ; BR-36, BR-234 |
| Déclarer le canal de notification | oui | — | — | ordre | — | — | UC-1 ; BR-213, BR-214 |
| Valider la spécification | oui | — | — | ordre | contrôle sa forme | l'aide propose | UC-7, UC-8 ; BR-239, BR-289 |
| Découper une mission en lots | oui | — | — | ordre | — | une IA propose, l'agent code reviewer relit | UC-9 ; BR-241, BR-326, BR-327 ; le décideur valide le découpage avec le cadre (BR-68) |
| Approuver les services, ou retirer l'approbation | oui | — | — | ordre | — | — | UC-12 ; BR-77, BR-87, BR-88 ; une mission rendue pour cette cause attend le décideur (BR-75, BR-121) |
| Déclarer un service partagé | oui | — | — | ordre | — | — | BR-54, BR-117, BR-121, BR-257 |
| Cadrer et démarrer une mission | oui | — | — | ordre | — | — | UC-10 ; BR-68 |
| Recadrer | oui | oui, pour lever un problème majeur, sans toucher ni à la politique de risque, ni à la livraison, ni au niveau d'exigence, ni laisser un critère dehors | — | ordre | — | — | UC-11 ; BR-171, BR-245, BR-286 |
| Faire avancer la vérification | oui | — | — | oui | seul, par le moniteur | — | UC-14 ; BR-118 |
| Suivre | oui | oui | oui | oui | — | — | UC-15 ; BR-120, BR-289 ; l'arbitre humain a accès au HQ (BR-291) |
| Laisser ou retirer une consigne | oui | — | — | oui | — | — | UC-17 ; BR-128, BR-129, BR-226, BR-289 |
| Retenir, geler, freiner, puis reprendre (UC-17) | oui | oui | oui | ordre | — : ses arrêts automatiques sont des règles, et ne sont aucun de ces gestes (BR-99, BR-100, BR-318) | — | UC-17 ; BR-119, BR-128, BR-130, BR-134 à BR-136, BR-288 |
| Couper le moniteur, ou lever la coupure | oui | — | — | ordre | — | — | BR-118 |
| Trancher un survivant | oui | oui | oui | ordre | seul, sur avis, dans la limite déclarée | l'agent arbitre donne son avis | UC-18 ; BR-171, BR-173, BR-174, BR-182 |
| Lever un constat | oui | oui | oui | ordre | seul : `LOW` et `INFO` ; sur avis, faux positif compris, jusqu'au niveau déclaré | l'agent arbitre donne son avis | UC-19 ; BR-150, BR-151, BR-187, BR-189 |
| Accepter le risque d'un avis de vulnérabilité sans correctif | oui | — | — | ordre | — | — | UC-28 ; BR-257, BR-280, BR-296, BR-311, BR-312 ; gardé dans le home du projet |
| Renvoyer au codeur | oui | oui, sur des constats ou des survivants | oui, de même | ordre | seul, sur un rouge ou sur avis : un volet dans le lot en cours, sinon un lot de correction | — | BR-108, BR-148, BR-171, BR-188, BR-189, BR-332 |
| Renvoyer après relecture | oui | oui | oui | ordre | — | — | UC-21 ; BR-171, BR-263 |
| Retirer une décision avant la fusion | oui | oui | oui | ordre | — | — | BR-139, BR-145, BR-171, BR-227, BR-306 |
| Reprendre une mission rendue | oui | oui | oui | ordre | — | — | UC-20 ; BR-171, BR-256 |
| Déclarer un faux positif de secret | oui | oui, si la mission est arrêtée sur lui, et pour elle seule | — | ordre | — | — | UC-28 ; BR-278, BR-279 |
| Déclarer une dépendance à conserver | oui | — | — | ordre | — | — | UC-28 ; BR-278 |
| Pousser et ouvrir les pull requests | oui, toute la stack | — | — | ordre | seul, par la livraison déclarée : chaque lot, puis la fonctionnalité | — | UC-22, UC-23 ; BR-157, BR-190, BR-203, BR-338 ; la stack de la forge, si le projet la déclare (BR-344) |
| Fusionner | sur la forge | sur la forge | sur la forge | — | seul, par la livraison déclarée | — | UC-23 ; BR-157, BR-190, BR-197, BR-342 ; hors de nunki, la forge dit qui peut fusionner ; nunki lit cette fusion, de qui qu'elle vienne (BR-287) |
| Abandonner une mission démarrée | oui | oui | oui | ordre | — | — | UC-24 ; BR-171, BR-266 |
| Mettre de côté l'état illisible d'une mission | oui | — | — | ordre | — | — | UC-24 ; BR-294, BR-295 |
| Mettre à jour le texte d'une pull request ouverte | — | — | — | — | seul, après un push, ou une décision prise ou retirée | — | UC-22, UC-23 ; BR-292, BR-293 |
| Fermer le ticket et les pull requests des lots | sur la forge | sur la forge | sur la forge | — | seul, une fois la fonctionnalité fusionnée | — | UC-23, UC-24 ; BR-343 |
| Archiver | oui | — | — | ordre | seul, une mission fusionnée sans rien à perdre | — | UC-24 ; BR-265, BR-268 ; une mission jamais démarrée aussi |
| Forcer la perte d'un slot | oui | — | — | ordre | — | — | BR-13, BR-55, BR-228, BR-268 |
| Mesurer la dette de mutation | oui | — | — | ordre | — | — | UC-26 ; BR-271 ; seul, OD-50 |
| Juger équivalent un survivant de la dette | oui | sans objet : pas de mission | oui | ordre | — | — | UC-27 ; BR-274 |

Ce que fait chaque agent, et ce qu'aucun ne fait :

| Agent | Ce qu'il fait | Ce qu'il ne fait pas | Règles |
|---|---|---|---|
| Agent codeur | Code et commite les lots, avec leurs tests unitaires et d'intégration et leur raccordement aux services approuvés, donne une issue de code aux survivants, propose une équivalence, demande une décision, conteste un jugement, un écart ou un check rouge, écrit le texte de la pull request de son lot, résout un conflit avec la base, retire un commit interdit qui n'a pas quitté le slot | Ne tranche aucune équivalence, ne rebase pas, ne touche ni le fichier de services, ni la spécification, ni les tests de l'agent QA, n'atteint aucun fournisseur réel | BR-94, BR-102 à BR-104, BR-147, BR-169, BR-173, BR-297, BR-321, BR-330, BR-336, BR-340, BR-341 |
| Agent code reviewer | Sauf pour un prototype, juge chaque lot face à la spécification figée, peut faire exécuter du code, lit une fois le découpage avant sa validation, et juge le travail en cours sur un signal | Ne change rien, ne prolonge aucune limite, ne tranche aucun désaccord ; seul un écart `HIGH` repart au codeur, le reste va à l'agent arbitre | BR-115, BR-314, BR-316 à BR-323, BR-327 |
| Agent QA | Sauf pour un prototype, une fois tous les lots terminés, écrit et commite les tests fonctionnels et de bout en bout, étapes des critères comprises, atteint seul un fournisseur réel déclaré, et rend un verdict | N'a écrit aucun code de la mission, n'en corrige aucun, ne commite rien hors de la zone des tests fonctionnels | BR-104, BR-114, BR-116, BR-331 |
| Agent security | Contrôle ce que chaque lot change, puis, une fois le QA vert, toute la fonctionnalité, et rend un verdict | Ne corrige rien, ne lève rien, n'écrit pas le texte de la pull request | BR-108, BR-150, BR-167, BR-204, BR-334, BR-335 |
| Agent arbitre | Sur appel, donne un avis sur chaque point soumis, désaccord entre le codeur et un agent qui juge compris | Ne décide rien, n'est pas interrogé sur un secret, n'a jamais écrit le jugement qu'il départage | BR-174, BR-280, BR-314, BR-319, BR-321, BR-348 |
| Tous | Rendent la main par un verdict, un avis ou un bloc de reprise | N'atteignent pas la forge, ne poussent pas, ne fusionnent pas, n'acceptent aucun risque et n'écrivent aucune déclaration | C-10 ; BR-157, BR-235, BR-278 |

Quand deux rôles tiennent la même action, une règle dit qui l'emporte : une décision d'humain sur l'avis de l'agent arbitre (BR-178), la livraison en cours sur le push du décideur (BR-203), le premier geste qui tient le slot sur le second (BR-17), et un seul démarrage par mission (BR-70).

### 5.3 Parcours utilisateur

| Groupe d'utilisateurs | Activités, dans l'ordre | Cas d'utilisation (UC) |
|---|---|---|
| Décideur : préparer un dépôt | Préparer, déclarer, construire, contrôler | UC-1, UC-5, UC-6, UC-3, UC-28, UC-25 |
| Décideur : de la spécification à la fusion, sans rien lui demander | Rédiger, valider, découper en lots, valider le cadre ; nunki fait le reste | UC-7, UC-8, UC-12, UC-10, UC-9, UC-14, UC-18, UC-19, UC-23, UC-24 |
| Arbitre humain : un problème majeur | Être prévenu, lire la remise, lever la cause, reprendre | UC-16, UC-15, UC-18, UC-19, UC-11, UC-12, UC-28, UC-20, UC-24 |
| Développeur extérieur dont le projet s'arrête à la pull request | Préparer, cadrer, être prévenu, relire, fusionner sur la forge | UC-1, UC-6, UC-10, UC-9, UC-14, UC-16, UC-21, UC-22, UC-24 |

**Préparer un dépôt.**

1. Le décideur rend son dépôt orchestrable. Il déclare son nom, sans lequel aucune mission ne démarre (BR-289). Il confirme ce que le système propose, et accepte ou refuse chaque changement d'un fichier existant (UC-1 ; BR-1, BR-3).
2. Pendant la préparation ou après, il déclare ce sans quoi rien n'avance (UC-1, 1g, 2d et 2e) : un canal de notification, sinon aucune mission ne démarre (BR-214) ; un compte qui peut servir (UC-5 ; BR-233) ; un jeton du projet, sinon rien ne part vers la forge (BR-36, BR-161). Il pose lui-même les jetons, que nunki ne montre jamais (BR-234). Le résumé dit ce qui manque encore (IR-6).
3. Il déclare ses règles d'avance et sa livraison. Il lit les branches où la forge arrêtera nunki à la pull request (UC-6 ; BR-208).
4. Il construit l'environnement, ou laisse nunki le faire au premier lancement (UC-3 ; BR-223).
5. Il déclare, s'il en connaît, les faux positifs et les dépendances à conserver (UC-28). Les listes partent vides (BR-278).
6. Il contrôle le projet, et fait le geste que nomme chaque ligne rouge (UC-25 ; IR-23).

**De la spécification à la fusion, sans rien demander au décideur.** Ce parcours suppose un canal, une livraison déclarée jusqu'à la fusion avec sa méthode et ses branches cibles, une forge qui laisse nunki fusionner seul (BR-190, BR-208), et OD-15 et OD-17 tranchées (UC-23). Une mission est un ticket entier, découpé en lots qui se posent l'un sur l'autre, une pull request par lot (décideur, 2026-12-22, Q2.91, et 2026-12-23, Q2.94 a). Plusieurs tickets peuvent avancer côte à côte, chacun lancé par le décideur.

1. Le décideur écrit la spécification avec l'aide, valide chaque élément et la gate G2, puis la commite (UC-7, UC-8 ; BR-59, BR-239, BR-313, BR-83).
2. Il approuve les services que la mission lèvera (UC-12 ; BR-75).
3. Il cadre la mission. Une IA propose le découpage en lots, l'agent code reviewer le lit une fois, et le décideur le corrige (UC-10, UC-9 ; BR-326, BR-327 ; IR-25). Il lit aussi les limites de la mission (BR-67). Il valide le cadre et le découpage en une fois, en démarrant : c'est son dernier geste (BR-68).
4. Le moniteur fait avancer la mission lot par lot, sans la session HQ : codage, portes, mutation, code review, sécurité, contre-épreuve. Chaque lot terminé part avec sa pull request, et le suivant se pose dessus (UC-14, UC-23 ; BR-90, BR-92, BR-118, BR-328, BR-329, BR-338).
5. Tous les lots terminés, nunki intègre la base, puis l'agent QA et le contrôle complet de la fonctionnalité jugent le tout. Un rouge ouvre un lot de correction, trois au plus (BR-330 à BR-335). Les limites et les agents contrôlent le travail sans appeler le décideur (BR-316).
6. Ce qui reste à trancher va à l'agent arbitre, et nunki décide par les règles déclarées (UC-18, UC-19 ; BR-174, BR-179).
7. La mission vérifiée, nunki ouvre la pull request de la fonctionnalité, attend les checks exigés et fusionne : la base reçoit toute la fonctionnalité, ou rien (UC-23 ; BR-193, BR-198, BR-205, BR-342).
8. nunki ferme le ticket, puis archive la mission (UC-24 ; BR-343, BR-268).
9. Le décideur lit, quand il le veut, ce qui a été décidé sans lui (UC-15 ; IR-16).

**Un problème majeur, du message à la reprise.**

1. nunki arrête la mission sans rien fusionner, et enregistre l'arrêt avec la notification due (BR-181, BR-215). Les autres missions du projet continuent.
2. L'humain attendu reçoit un message : la mission, le cas, la cause, les gestes possibles et où les faire (UC-16 ; BR-211 ; IR-15). Y répondre n'est pas un geste (BR-219).
3. Il lit la remise en un seul endroit (UC-15 ; IR-14). Sur une limite atteinte, elle porte une évaluation du travail (BR-322). L'arbitre humain a accès au HQ, le cadrage l'a vérifié (BR-291).
4. Il lève la cause, selon le cas (BR-257) : trancher un survivant ou un constat (UC-18, UC-19), relever une limite ou recadrer la mission (UC-11), approuver des services (UC-12), déclarer un faux positif (UC-28), ou réparer la panne. S'il n'est pas le décideur, il n'approuve pas les services, n'accepte pas le risque d'un avis sans correctif, ne laisse aucun critère dehors en recadrant, et ne change ni la politique de risque, ni la livraison, ni le niveau d'exigence (BR-77, BR-286, BR-296). Un faux positif qu'il déclare ne vaut que pour cette mission (BR-279). Un état de mission illisible attend le décideur (BR-294).
5. Il reprend la mission, en disant ce qui a changé (UC-20 ; BR-256). La réponse dit ce qui est rendu et ce qui reste (BR-258 ; IR-20).
6. La mission repart où elle s'était arrêtée (BR-259). Si la cause dure, elle est rendue de nouveau. Si elle ne mérite pas de repartir, il l'abandonne (UC-24 ; BR-266).

**Un développeur extérieur dont le projet s'arrête à la pull request.**

1. Il prépare son dépôt comme plus haut, avec sa propre session HQ, son propre compte et son propre jeton (UC-1, UC-5 ; H-10). Il déclare une livraison qui s'arrête à la pull request (UC-6 ; BR-190).
2. Il cadre une mission, la découpe en lots, nomme l'arbitre humain si ce n'est pas lui, qui doit avoir accès au HQ (BR-291), relit le cadre et la démarre (UC-10, UC-9 ; BR-64, BR-68). Sans spécification, la mission démarre et le dit (BR-84).
3. nunki la vérifie, et ouvre la pull request de chaque lot, puis celle de la fonctionnalité, sans autre geste (UC-14, UC-23). Sans livraison déclarée, c'est lui qui ordonne le push, après avoir lu ce qui partira (UC-22 ; IR-21).
4. Il est prévenu une fois, quand la livraison finit (BR-209).
5. Lui ou un relecteur humain relit. Il renvoie au codeur ce qu'il refuse, avec sa raison (UC-21 ; BR-263, BR-264). La correction part dans un lot de correction, avec sa pull request, et celle de la fonctionnalité est mise à jour (BR-292) ; un texte modifié sur la forge est gardé, et son remplacement est dit (BR-293).
6. Un humain fusionne sur la forge (BR-157). Un conflit ou un check rouge se lit au suivi. Celui qui fusionne le règle, ou renvoie la mission au codeur (BR-169, BR-308 ; UC-21).
7. nunki lit la fusion, sans aucun geste, ferme le ticket, et archive la mission (BR-287, BR-307, BR-343, BR-268).

### 5.4 Compléments écartés

- **Processus métier transverses** : les parcours (§ 5.3) et le cycle de vie (§ 5.1) les montrent déjà ; un diagramme de plus les répéterait.
- **Notifications** : BR-209 et BR-210 disent ce qui est notifié ou non, BR-211 et BR-212 le contenu, BR-213 le canal ; un tableau recopierait ces règles.
- **Éditions et rapports** : aucun n'est périodique. Le résumé de la vérification, la pull request et le compte rendu ont leurs règles (BR-111, BR-340, BR-202, BR-270).
- **Reprise de données** : ce que la version cible doit relire des homes et des états existants est H-7, vérifiée en phase 8.
- **Cycle de vie d'un slot, d'une approbation, d'un survivant et d'un constat** : le slot suit sa mission (BR-47, BR-49), l'approbation est donnée ou retirée (BR-77, BR-87), et les issues d'un survivant ou d'un constat sont dans BR-141, BR-150, BR-173, BR-182 et BR-227.
