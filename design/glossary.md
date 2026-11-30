# Glossaire du projet — nunki

<!-- Langage omniprésent du projet (phase 4 du guide), amorcé dès la phase 1.
     - Un terme = un sens par contexte délimité.
     - « Nom dans le code » : nom anglais utilisé dans le code, les contrats et les schémas.
     - « Synonymes proscrits » : mots à ne plus employer pour ce concept. -->

**Sigles et préfixes**, développés une fois pour tout le fichier : SRC (Source), SH (Stakeholder), BO (Business Objective, objectif métier), OD (Open Decision, décision ouverte), UC (Use Case, cas d'utilisation), AC (Acceptance Criterion, critère d'acceptation), BC (Bounded Context, contexte délimité), HQ (Headquarters, le poste de commandement), IA (intelligence artificielle), BDD (Behavior-Driven Development).

Amorcé en phase 1 (2026-11-28) depuis SRC-1 (`SPEC.md`, commit `f97749a`)
et SRC-2 (discussion « livraison autonome » du HQ (Headquarters), le poste de
commandement), puis complété par SRC-3 (`AGENTS.md`, commit `f97749a`) et
par les réponses du décideur. La colonne « Contexte »
reste « — » jusqu'aux contextes délimités de la phase 4.

« Nom dans le code » donne le nom réel lu dans `src/` au commit `f97749a`,
qualifié par son module quand le même nom existe ailleurs avec un autre
sens. Il est vide quand le code n'a pas encore ce concept : ce sont les
termes des axes du décideur (2026-11-22) et des propositions de SRC-2. Aucun
nom n'y est inventé. SRC-2 n'est pas une source de vérité (décideur,
2026-11-28) : un terme qui n'existe que par elle est défini comme une
*proposition*, à revalider en phase 2. Les synonymes proscrits viennent
des refus de SRC-1 lui-même ; les autres sont marqués *proposition IA*
(intelligence artificielle).

Trois collisions sont à garder en tête :

- **« porte »** est la vérification de nunki ; **« gate »** est l'approbation
  d'une phase de conception (G1 à G12) ;
- **« profil »** (mission, système) est celui d'un agent ; le **profil du
  projet** (Prototype, Produit, Critique) est celui du guide ;
- **« acceptation »** et **« relecteur »** ont plusieurs sens dans les
  sources (OD-22).

## 1. Termes métier

### Mission et travail

| Terme | Contexte | Définition | Nom dans le code | Synonymes proscrits | Source |
|---|---|---|---|---|---|
| Mission | — | Unité de travail qu'un humain cadre et que les agents exécutent dans un lieu de travail isolé, du cadrage à la livraison. Elle est autoportante : cadre, journal, livrable, canal de suivi. Elle survit à la perte de contexte | `state::MissionState` (son état), module `mission` | — | SRC-1 § 1, § 4.1 |
| Cadre (d'une mission) | — | L'en-tête structuré de `MISSION.md`. L'humain le valide, et nunki le fige à ce moment : forme, branche, base, lots, bornes, niveau d'exigence, seuil de mutation, arbitre, compte. L'agent ne peut pas l'écrire | `mission::Header` | — | SRC-1 § 4.1 |
| Recadrage | — | Changement du cadre d'une mission en cours, par un verbe qui remet le cadrage devant l'humain, jamais par une édition du fichier | `lifecycle::Reframed` | — | SRC-1 § 4.1, point 3 |
| Lot | — | Petite unité d'une mission, avec sa preuve, commitée en commits qui tiennent seuls. Un run par lot. SRC-2 propose que les lots d'une mission soient ses critères `AC-n` (à revalider en phase 2) | `mission::Lot` | — | SRC-1 § 4.3 ; SRC-2 « En bref » 2 (proposition) |
| Tâche | — | Le mot du décideur pour ce que l'agent de pré-traitement produit en découpant une mission : « des petites tâches ». Une tâche est-elle une petite mission, ou un lot ? C'est à fixer (OD-24) | — | — | décideur, 2026-11-22 (axe 2) |
| Spécification (écrite en amont) | — | Ce que l'humain écrit, avec une aide, avant une mission, et contre quoi le travail livré est évalué. Elle est écrite avec le guide `ai-driven-software-design`, proportionné à la mission : les phases 1 à 12 pour un projet neuf, la phase 13 pour une évolution. Ses critères `AC-n` sont en Gherkin anglais. Elle suit le contrat de spec, que nunki valide | — | — | décideur, 2026-11-22 (axes 1 et 4) ; décideur, 2026-11-29 (Q1.21, Q1.25) |
| Fonctionnalité | — | Un `UC-n`, un cas d'utilisation (Use Case) au sens du guide. C'est l'unité de BO-1 et de BO-9. Son délai court, selon le décideur, de sa spécification validée à sa fusion ; son point de départ exact reste ouvert (OD-26) | — | « mission » : une fonctionnalité peut demander plusieurs missions, et l'inverse reste à voir (OD-24) (*proposition IA*) | décideur, 2026-11-29 (Q1.7) |
| Intervention (du décideur) | — | Un geste du décideur qu'une fonctionnalité attend pendant son délai (BO-1). Un incident technique n'en est pas une. Relire le code avant la fusion en est une (décideur, 2026-11-29, Q1.27 a), comme un risque ou une équivalence que la politique de risque déclarée ne couvre pas (Q1.31 a, Q1.35 a). Où ce délai commence, et si les validations en amont en sont, reste ouvert (OD-26). La cible expérimentale est 0 par fonctionnalité | — | — | décideur, 2026-11-29 (Q1.7) |
| Politique de risque | — | La règle que le décideur déclare d'avance : ce que nunki peut trancher en son nom, c'est-à-dire accepter un risque au-dessus de `LOW` et déclarer une équivalence. Un cas qu'elle ne couvre pas revient au décideur, et compte pour une intervention. Sa forme est à fixer (OD-27) | — | — | décideur, 2026-11-29 (Q1.31 a, Q1.35 a) ; OD-27 |
| Incident technique | — | Une panne du cadre d'exécution, et non de la mission. En ses mots : « manque d'espace disque, docker down, plus de crédit IA, etc. ». Il ne compte pas comme une intervention | — | — | décideur, 2026-11-29 (Q1.7) |
| Contrat de spec | — | Le format déterministe des livrables du guide que nunki lit et valide : identifiants stables, statuts, liens, critères `AC-n` en Gherkin exécutables, et un validateur. Il est défini dans le dépôt du guide, et nunki en est le premier consommateur | — | — | décideur, 2026-11-29 (Q1.25) ; OD-25 |
| Run | — | Une invocation du harnais pour un lot. Il n'a pas de durée maximale : il finit quand le lot est fini et prouvé, ou quand un blocage est constaté | `harness::RunHandle`. Ce n'est pas `logs::Run`, qui est une ligne de journal | — | SRC-1 § 4.3 |
| Contrat de run | — | Ce qu'un run doit avoir produit avant de sortir : le lot commité et prouvé, ou l'échec dit ; un arbre commitable ; le bloc « ÉTAT DE REPRISE » ; pour le codeur, la ligne `Lot:` ; pour le dernier lot, le verdict | — | — | SRC-1 § 4.1, § 4.3 |
| Bloc « ÉTAT DE REPRISE » | — | Le bloc en tête du journal de mission qui nomme `HEAD`, le lot et la prochaine action. Il est écrit à la fin d'un run et à chaque point de contrôle | — (sa porte : `gate::Gate::ResumeNamesHead`) | — | SRC-1 § 4.1, § 4.3 ; § 4.4, porte 3 |
| Tentative | — | Un essai d'un lot, ou d'un rôle. Un lot a droit à N tentatives, trois par défaut | `attempt` (`mission::Bounds::attempts_per_lot`) | — | SRC-1 § 4.3 |
| Volet | — | Un retour au codeur après un rouge final : porte finale, intégrateur, sécurité ou revue du HQ. Les volets sont comptés dans une borne qui vaut pour toute la vie de la mission | `volet` (`mission::Bounds::max_volets`, `mission::flow::Handover::VoletsExhausted`). C'est un mot français dans le code (OD-23) | « itération » pour un seul retour : le mot désigne la boucle (*proposition IA*) | SRC-1 § 4.5 |
| Forme (d'une mission) | — | Ce que la mission appelle : code seul ; code plus agent sécurité ; ou code, intégration et sécurité (le flux complet). Elle est déclarée au cadrage par `integration` et `security` | `mission::Shape` (`CodeOnly`, `CodeAndSecurity`, `Full`) ; `mission::Integration`, `mission::Security` | — | SRC-1 § 2 |
| Niveau d'exigence | — | `prototype`, `standard` ou `critical`, et `critical` en son absence. Il règle la porte 7 et le nombre de tours de sécurité | `mission::Rigor` | « rigueur » en français (*proposition IA* : le terme de SRC-1 est « niveau d'exigence ») | SRC-1 § 2, § 4.4, § 4.5 |
| Étape (d'une mission) | — | Où en est le flux : codage, portes, intégration, agent sécurité, constats, contre-épreuve finale, remise à l'humain, vérifiée. `mission list` la dit en un mot | `mission::flow::Stage` | — | SRC-1 § 4.2, « Ce que les listes disent » ; § 4.5 |
| Vérification | — | Toute la phase qui suit le codage : portes, intégration, sécurité, itérations, jusqu'à la validation humaine. C'est le verbe `verify`, et son résultat est « vérifiée » ou l'échec nommé | module `verify` | « close », « clôturer » : ce mot est réservé à l'archivage (SRC-1 § 4.2, « Le verbe s'appelle `verify`, pas `close` ») | SRC-1 § 4.2 |
| Remise à l'humain | — | L'étape où nunki rend la main : une borne épuisée, un abandon, une décision attendue, des services non approuvés | `mission::flow::Stage::AwaitingHuman`, `mission::flow::Handover` | — | SRC-1 § 4.2, § 4.5 |
| Décision attendue | — | La remise à l'humain où le codeur a fini son lot, sauf des survivants dont il ne peut donner l'issue. Elle ne consomme aucune tentative | `mission::flow::Handover::AwaitingRuling` | « borne épuisée » (SRC-1 § 4.5 : « Une décision attendue n'est pas une borne épuisée ») | SRC-1 § 4.3, § 4.5 |
| Retenue | — | L'état où nunki ne lance plus aucun run ni aucune campagne pour une mission. Il est posé par `stop --because`, ou par nunki à un plafond, et porte sa raison. Ce n'est pas une étape : `resume` la lève | `state::MissionState::stopped` (`state::Stopped`) | « étape », « abandon » (SRC-1 § 4.3 : « La retenue n'est pas une étape du flux : une mission retenue n'est ni abandonnée […] ni finie ») | SRC-1 § 4.3 ; § 7 |
| Gel | — | Le geste `pause` : l'agent est suspendu tel quel, au milieu de ce qu'il fait, et `resume` le reprend exactement là | `engine::Liveness::Paused`, `harness::RunState::Paused` | — | SRC-1 § 4.3, « Les trois gestes de l'humain sur un agent » |
| Abandon | — | Le geste `mission end --because` : l'humain déclare la mission abandonnée, avec sa raison | `mission::flow::Handover::Abandoned` | — | SRC-1 § 4.2, « `end` » |
| Archivage | — | Le geste `mission archive` : il déplace une mission finie et n'efface jamais rien | `lifecycle::Archived` | — | SRC-1 § 4.2 |
| Moniteur (de mission) | — | Un processus à part, un par mission. Il surveille un run, arrête le run au seuil de la fenêtre, et relance la vérification après une attente | module `monitor` | — | SRC-1 § 4.3, « Chaque mission a son moniteur » |
| Cause du harnais, cause de la mission | — | Le classement de la fin d'un run. Un run tombé pour une cause du harnais (quota, jeton, réseau, plantage) est rejoué sans consommer de tentative ni de volet | `harness::Outcome` (`Finished`, `HarnessFailure`, `MissionFailure`) | — | SRC-1 § 4.3, § 4.5 |
| Tour épargné | — | Un tour d'agent que nunki a fini proprement parce que la fenêtre du compte avait passé son seuil. Il ne coûte aucune tentative | `state::Spared` | — | SRC-1 § 4.3 |
| Plan (de missions) | — | *Proposition de SRC-2*, à revalider en phase 2 : la liste des missions tirées d'une spécification, avec leurs dépendances, les modules qu'elles prévoient de toucher et leurs questions bloquantes. L'humain le validerait en une fois | — (`compose::Plan` est un autre concept) | — | SRC-2 « En bref » 7, § 4.4 (proposition) |
| Découpeur (agent de pré-traitement) | — | La capacité qui analyse une mission pour la découper en petites tâches, en se fondant sur la spécification. Le décideur valide le plan qu'elle produit. C'est une capacité distincte de l'aide à la spécification. Où elle tourne, dans la session HQ ou dans un agent que nunki lance, se décide en phase 6 (Q1.22). SRC-2 propose d'en faire une procédure du HQ | — | — | décideur, 2026-11-22 (axe 2) ; décideur, 2026-11-29 (Q1.22) ; SRC-2 « En bref » 2, § 3, § 6 (proposition) |
| Livraison (niveau de) | — | *Proposition de SRC-2*, à revalider en phase 2 : jusqu'où nunki livrerait seul, `none`, `push`, `pull_request` ou `merge`. Dans l'existant, nunki pousse et ouvre la pull request sur l'ordre de l'humain, et l'humain fusionne | — | — | SRC-1 § 4.2 ; SRC-2 « En bref » 5, § 4.3 (proposition) |
| Arrêt et `notify` | — | *Proposition de SRC-2*, à revalider en phase 2 : chaque arrêt qui attend quelqu'un lancerait la commande `notify` du projet, sur l'hôte. Dans l'existant, `mission wait` prévient d'un arrêt | — | — | SRC-1 § 4.5 ; SRC-2 « En bref » 11, § 4.7 (proposition) ; OD-2 |

### Rôles et acteurs

| Terme | Contexte | Définition | Nom dans le code | Synonymes proscrits | Source |
|---|---|---|---|---|---|
| Humain (rôle) | — | Celui qui valide le cadre, arbitre ce qui sort du cadre, accepte un risque, valide le push et fusionne. Sur les projets du décideur, c'est lui ; sur ceux des développeurs extérieurs, ce sont eux (SH-11) ; un arbitre désigné peut en tenir une part (SH-4) | `human::Human` (son identité) | — | SRC-1 § 2 |
| Arbitre | — | La personne qui tranche quand une mission revient avec une question. Par défaut, c'est celle qui a cadré la mission. Le choix est figé avec le cadre | `arbiter` (`mission::Header::arbiter`) | « l'humain » quand ils sont deux (SRC-1 § 4.3 : « en attente de l'humain cesse de suffire dès qu'ils sont deux ») | SRC-1 § 4.3 |
| HQ | — | Le poste de commandement : le lieu de décision, tenu par l'humain et sa session d'assistant. C'est aussi le répertoire `~/.nunki/<id>/hq/` : journal, tableau de bord, discussions, état de nunki | répertoire `hq` (`wait::Hq` est une structure d'affichage, pas ce concept) | « QG » (quartier général), employé par SRC-2 (*proposition IA*) ; « superviseur » comme second nom (*proposition IA*) | SRC-1 § 1, § 2, § 4.1 |
| Session HQ | — | L'assistant interactif qui tient le HQ pour l'humain. Il lance nunki et n'orchestre pas lui-même | — | — | SRC-1 § 2 ; § 4.3, « Il y a deux harnais dans ce flux » |
| Agent | — | Un exécutant que nunki lance sans interaction, dans un conteneur, pour un rôle : aujourd'hui le codeur, l'intégrateur et l'agent sécurité. Aucun agent ne pousse, ne fusionne, n'accepte un risque ni n'atteint la forge. La session HQ n'est pas un agent : nunki ne la lance pas, et « Aucun agent ne tourne jamais en interactif ». L'aide à la spécification et le découpage ne seront des agents que si nunki les lance (phase 6, Q1.22) | — | « agent » pour la session HQ (*proposition IA*) | SRC-1 § 2 ; § 3.1 ; § 4.1 (« Aucun agent ne tourne jamais en interactif ») ; SRC-3 § 8 |
| Harnais | — | L'outil d'agent de code : Claude Code aujourd'hui, OpenCode, Codex ou un autre demain. C'est un exécutant interchangeable | trait `harness::Harness` ; `ClaudeCode` | — | SRC-1 § 1, § 4.3 |
| Adaptateur | — | La plomberie propre à un harnais, à un moteur d'exécution ou à une forge, rassemblée derrière une frontière. Rien au-dessus ne la connaît | traits `Harness`, `Engine`, `Forge` | — | SRC-1 § 4.2, § 4.3 |
| Rôle | — | La part d'un agent dans une mission : codeur, intégrateur ou agent sécurité. Chacun a une seule source de vérité | `harness::Role` (`Coder`, `Integrator`, `Security`) | — | SRC-1 § 2 |
| Codeur | — | L'agent qui exécute la mission lot par lot, commite, et écrit les tests unitaires et d'intégration. Il ne voit aucun service externe | `harness::Role::Coder` | — | SRC-1 § 2 |
| Intégrateur | — | L'agent qui connecte le livrable à ses services réels, écrit et lance les tests système, et commite ce câblage. Il rend `INTEGRATED` ou `BROKEN` | `harness::Role::Integrator` | — | SRC-1 § 2 |
| Agent sécurité | — | L'agent qui attaque le livrable intégré, sans corriger ni commiter. Il rend `CLEAR` ou `FINDINGS` | `harness::Role::Security` | — | SRC-1 § 2 |
| Agent d'aide à la spécification | — | La capacité qui aide l'humain à rédiger la spécification, en amont et en dialogue avec lui, selon le guide. Elle est distincte du découpage. Où elle tourne se décide en phase 6 (Q1.22). SRC-2 propose de la placer dans la session HQ | — | — | décideur, 2026-11-22 (axe 1) ; décideur, 2026-11-29 (Q1.21, Q1.22) ; SRC-2 § 3 (proposition) |
| Agent d'évaluation (post-traitement) | — | L'agent qui évalue le code produit face à la spécification, et agit « comme reviewer technique et qualité ». SRC-2 propose de l'appeler « relecteur », de le rendre bloquant, et de lui faire juger les équivalences | — | — | décideur, 2026-11-22 (axe 4) ; SRC-2 « En bref » 4 et 10 (proposition) |
| Relecteur | — | *Proposition de SRC-2*, à revalider en phase 2 : le nom et la forme de l'agent d'évaluation. Ce serait un agent bloquant qui rend `CONFORMS` ou `DEVIATIONS`. Ce n'est pas un des « relecteurs que le HQ lance à la demande » de SRC-1 § 2 (OD-22) | — | — | SRC-2 « En bref » 4, § 4.2 (proposition) |
| Profil (d'un agent) | — | L'environnement d'un agent. Le profil **mission** (le codeur) n'a aucun service externe. Le profil **système** (l'intégrateur, et l'agent sécurité quand il y a des services) a les services déclarés et les identifiants de test. Le profil **interactif** ne sert qu'au HQ. Ce n'est pas le profil du projet du guide | `perimeter::Profile` (`Mission`, `System`) | — | SRC-1 § 2, § 4.1 |

### Lieu de travail et périmètre

| Terme | Contexte | Définition | Nom dans le code | Synonymes proscrits | Source |
|---|---|---|---|---|---|
| Slot | — | Le lieu de travail isolé d'une mission : un clone local du dépôt, où les rôles se succèdent sur la même branche, un agent à la fois. Une mission démarrée l'occupe jusqu'à son archivage | `slot::Slot` | — | SRC-1 § 4.2, « Slots et branches » |
| Miroir (d'un slot) | — | La copie git d'un slot que l'hôte seul écrit, et que tout git lancé par nunki à propos du slot lit | `mirror` | — | SRC-1 § 4.2, « Un slot est un clone et un miroir » |
| Copie propre de `HEAD` | — | La copie git de l'arbre où jouent les portes et les campagnes, plutôt que l'arbre que l'agent a habité | `exec::On::Proof` | — | SRC-1 § 4.2 `nunki exec` ; § 4.4, porte 7 |
| Home du projet | — | `~/.nunki/<id>/` : la configuration du projet, son HQ et ses fragments de stack. Il est hors du dépôt, nommé d'après l'identifiant de session | `project::Project` ; module `sessions` | — | SRC-1 § 4.1 |
| Périmètre | — | Ce qu'un rôle a le droit de toucher : les chemins protégés, la zone de tests, le câblage. La porte 4 le juge | `perimeter::Perimeter` ; `gate::Gate::Perimeter` | — | SRC-1 § 4.4, porte 4 |
| Chemins protégés | — | La liste déclarative d'un projet, en deux modes : refuser, ou refuser seulement si le fichier existe déjà sur la base | `project::ProtectedPaths` | — | SRC-1 § 3.1.4, § 4.1 |
| Câblage | — | Ce que l'intégrateur écrit et commite : tests système, configuration de test, fixtures, ordre des migrations. Il est défini comme la liste de chemins que déclare sa mission, sans source de production | `wiring` | — | SRC-1 § 2 ; § 4.4, porte 4 |
| Liste blanche | — | Les domaines qu'un rôle peut joindre, par rôle, par stack et par mission. Elle est vide par défaut, et tout le reste est refusé | `allowlist` | — | SRC-1 § 3.1.6, § 4.1 bis |
| Pare-feu | — | La garde réseau d'un agent, que l'agent ne peut pas atteindre | module `firewall` | — | SRC-1 § 4.1 bis |
| Fichier de services | — | Le fichier où le projet décrit ses services. Il appartient à l'humain, aucun agent ne l'amende, et l'humain en approuve le rendu par son empreinte | `compose::services::ServicesFile` ; `services::Approval` | — | SRC-1 § 3.2 ; § 4.2, règle 1 |
| Stack, fragment de stack | — | Une stack est l'écosystème d'un projet (aujourd'hui Rust, Python ou Next.js). Ses fragments sont les scripts et fichiers plats que l'initialisation écrit pour le projet, dans son home. Ils appartiennent au projet | `project::Stack` ; `init::Fragments` | — | SRC-1 § 1 ; § 4.2, « Les fragments de stack » |
| Batterie | — | Le script de tests d'un projet, cousu depuis un fragment par stack. C'est la porte 6 | `battery` ; `gate::Gate::Battery` | — | SRC-1 § 4.1, § 4.4 |

### Portes et preuves

| Terme | Contexte | Définition | Nom dans le code | Synonymes proscrits | Source |
|---|---|---|---|---|---|
| Porte (de vérification) | — | Une vérification déterministe que nunki joue. L'existant a les portes 1 à 8, et SRC-2 propose une porte 9. La première rouge arrête tout, et une porte qui ne peut pas s'exécuter échoue | `gate::Gate` (`CleanTree`, `BranchAhead`, `ResumeNamesHead`, `Perimeter`, `Deliverable`, `Battery`, `Mutation`, `MechanicalSecurity`) | « gate », réservé aux approbations de la conception (*proposition IA*) | SRC-1 § 4.4 |
| Livrable | — | Le texte de la pull request (`PR.md`) pour le codeur et l'intégrateur ; le rapport, dans le verdict, pour l'agent sécurité. C'est la porte 5 | `gate::Gate::Deliverable` | — | SRC-1 § 4.4 |
| Sécurité mécanique | — | La porte 8 : audit des dépendances, scan de secrets, analyse statique, par stack, sans agent | `gate::Gate::MechanicalSecurity` | — | SRC-1 § 2 ; § 4.4, porte 8 |
| Base d'avis | — | La base des vulnérabilités connues d'un écosystème. Elle est remplie sur l'hôte et lue par la porte 8, qui en dit la date | `advisories` | — | SRC-1 § 4.4, porte 8 |
| Porte d'acceptation (porte 9) | — | *Proposition de SRC-2*, à revalider en phase 2 : une porte qui vérifierait que chaque `AC-n` des lots a son scénario, au texte figé, exécuté et passé | — | — | SRC-2 « En bref » 4, § 4.2 (proposition) |
| Critère d'acceptation (`AC-n`) | — | Un critère de la spécification, écrit en Gherkin anglais (règle d'or 13 du guide). Le contrat de spec le rend exécutable, et nunki l'exécute (BO-11). SRC-2 propose qu'il serve de lot à une mission, et que l'outil BDD (Behavior-Driven Development) du projet l'exécute | — | — | décideur, 2026-11-22 (axe 1) ; décideur, 2026-11-29 (Q1.21, Q1.25) ; SRC-2 « En bref » 1 à 3 (proposition) |
| Campagne de mutation | — | La mesure des tests par des mutants, sur ce que la branche a changé. Il y en a une par mission, suivie d'une contre-épreuve | `mutants::Campaign` | — | SRC-1 § 4.4, porte 7 |
| Contre-épreuve | — | La seconde mesure, au `HEAD` final, qui repart de la campagne au lieu de la refaire | `recheck` (`mutants::RecheckPlan`) ; étape `mission::flow::Stage::FinalCampaign` | — | SRC-1 § 4.4, « Une campagne, puis une contre-épreuve » |
| Survivant | — | Un mutant qu'aucun test n'a tué. Il doit recevoir une issue | `mutants::Survivor` | — | SRC-1 § 2 ; § 4.4, porte 7 |
| Issue (d'un survivant) | — | Ce qui répond à un survivant : tué par un test nommé ; reconnu comme bug et figé dans un test ; démontré équivalent, de la main du HQ ou de l'humain. Une proposition d'équivalence compte pour que la mission continue | `mutants::Triage` (`Killed`, `Bug`, `Equivalent`, `EquivalentProposed`, `ProposedByNunki`, `EquivalentRegistered`) | — | SRC-1 § 4.4, « Qui écrit quoi » |
| Proposition d'équivalence | — | Ce que le codeur, ou nunki par report, propose pour un survivant. C'est une proposition, jamais un avis : elle bloque le push, pas la mission | `mutants::Triage::EquivalentProposed` ; `mutants::Proposal` | « avis » pour une proposition (SRC-1 § 4.4 : « une proposition d'équivalence, jamais un avis ») | SRC-1 § 4.4 ; § 4.5 |
| Registre des équivalences | — | Les avis d'équivalence du HQ, qui valent pour le projet et pas seulement pour une mission. Il propose, il ne tranche jamais | `equivalences::Registry` | — | SRC-1 § 4.4, « Le registre des équivalences du projet » |
| Dette de mutation | — | Les survivants que les campagnes hors mission ont trouvés sur la base du projet | `offmission::Debt` | — | SRC-1 § 4.4, « Des campagnes hors mission » |
| Campagne hors mission | — | Une campagne que l'humain lance sur la base, dans un slot qu'aucune mission ne tient | `mutants::OffMission` | — | SRC-1 § 4.4 |
| Mission de durcissement | — | Une mission au niveau `standard`, code seul, dont le seul but est de tuer des survivants de la dette, figés dans son cadre | `hardening` (`mission::Header::hardening`, `mission::Hardened`) | — | SRC-1 § 4.4, « Ce qui solde le reste de la dette » |
| Verdict | — | La conclusion d'un rôle sur un `HEAD` : `INTEGRATED` ou `BROKEN`, `CLEAR` ou `FINDINGS`. Celui du codeur est implicite : ses portes étaient vertes. SRC-2 propose pour le relecteur `CONFORMS` ou `DEVIATIONS` | `mission::Verdict` (`Integrated`, `Broken`, `Clear`, `Findings`) ; `mission::VerdictFile`. Ce n'est pas `check::Verdict`, la réponse de `nunki check` | — | SRC-1 § 4.1, § 4.4, § 4.5 ; SRC-2 § 4.2 |
| Constat | — | Ce qu'un agent sécurité rapporte, ou ce que la sécurité mécanique trouve, avec une sévérité | `security::Finding` (sécurité mécanique) ; liste `findings` de `mission::VerdictFile` | — | SRC-1 § 4.4, porte 8 ; § 4.5 |
| Sévérité | — | Ce qu'un constat permet à un attaquant : `HIGH`, `MEDIUM`, `LOW` ou `INFO` | `mission::Severity` | — | SRC-1 § 4.5 |
| Levée (d'un constat) | — | L'acceptation d'un constat comme risque, par l'humain avec sa raison, ou par la règle de nunki sur les seuls `LOW` et `INFO`. Elle peut aussi être « comme corrigé », vérifiée par le HQ. Elle vaut pour un `HEAD` | `findings::Lift` ; `state::MissionState::accepted` | « corrigé » pour un constat accepté (SRC-1 § 4.5 : « Un constat accepté n'est pas un constat corrigé ») | SRC-1 § 4.5 |
| Tour de sécurité | — | Un verdict que l'agent sécurité conclut. Il y en a 0, 1 ou 3 selon le niveau d'exigence | `security_rounds` (`mission::flow::Flow::security_rounds`) ; `mission::flow::SecurityCap` | — | SRC-1 § 4.5 |
| Écart au niveau d'exigence | — | Un renvoi au codeur que le niveau d'exigence refuserait, forcé avec sa raison. La pull request le liste | `mission::flow::Departure` | — | SRC-1 § 4.5, « Le niveau d'exigence lie aussi le HQ » |
| Acceptation (terme ambigu) | — | Quatre sens dans les sources, à séparer en phase 4 (OD-22) : l'étape du pipeline de Humble et Farley, et non le niveau ISTQB (International Software Testing Qualifications Board) du même nom (SRC-1 § 2) ; la porte 9 (SRC-2) ; le critère `AC-n` ; l'acceptation d'un risque (`mission accept`, SRC-1 § 4.5) | — | à décider (OD-22) | SRC-1 § 2, § 4.5 ; SRC-2 § 4.2 |

### Comptes, forge et livraison

| Terme | Contexte | Définition | Nom dans le code | Synonymes proscrits | Source |
|---|---|---|---|---|---|
| Compte | — | Un abonnement de l'humain, qui authentifie un harnais précis. Il appartient à l'humain, pas à un projet, et une mission choisit le sien | `account::Account` | — | SRC-1 § 4.3, « Plusieurs comptes » |
| Fenêtre (d'abonnement) | — | L'une des deux bornes d'un abonnement, cinq heures ou la semaine, avec leur heure de remise à zéro | `consumption::Window` | — | SRC-1 § 4.3 |
| Forge | — | L'hôte du dépôt distant, aujourd'hui GitHub. Seul `nunki push` l'atteint en écriture | trait `forge::Forge` ; `GitHub` | — | SRC-1 § 4.2 |
| Jeton du projet | — | Le jeton de forge propre à un projet, à portée fine, que seul son propriétaire peut lire. C'est le seul credential que nunki utilise pour la forge | `forge::Token` | « jeton de l'humain » (SRC-1 § 4.2 : « Les credentials personnels de l'humain ne servent jamais » ; contradiction n° 3 de `01-scoping.md` § 10 ; Q1.11, tranchée) | SRC-1 § 4.2 `nunki push` |
| Pull request | — | La demande de fusion qu'ouvre `nunki push`, avec le texte de `PR.md`, la note des écarts et la section « Security » écrite par nunki | `forge::PullRequest` | — | SRC-1 § 4.2, § 4.5 |

## 2. Acronymes du projet

<!-- Acronymes propres au métier ou à l'organisation. Les acronymes de méthode
     (ADR (Architecture Decision Record), QS (Quality Scenario)…) sont définis
     dans le glossaire du guide. -->

| Acronyme | Forme développée | Définition |
|---|---|---|
| HQ | Headquarters | Le poste de commandement : le lieu de décision tenu par l'humain et sa session d'assistant (SRC-1 § 1) |
| QG | Quartier général | Équivalent français de HQ, employé par SRC-2. Préférer HQ (*proposition IA*) |
| ISTQB | International Software Testing Qualifications Board | Organisme dont SRC-1 § 2 reprend les niveaux de test |
| MCP | Model Context Protocol | Protocole qui expose des outils à tout harnais, « pris » par SRC-1 § 5 |
| WSL | Windows Subsystem for Linux | Le Linux de Windows, l'une des deux plateformes visées (SRC-1 § 4.2 bis) |
