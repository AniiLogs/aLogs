# aLogs — notes de version (Français)

## 0.1.40

### Nouveautés
- **aLogs dans votre langue :** l’application, tout ce qu’elle affiche par-dessus le jeu, les cartes et notifications de Sanctum Helper, la zone de notification, les fenêtres de mise à jour, l’installateur et ces notes de version, dans les 13 langues du jeu. **Utiliser la langue du jeu** (Paramètres généraux › Général, activé par défaut) suit la langue choisie dans Aniimo, et change avec elle quand vous la changez dans le jeu. Désactivez-le pour choisir vous-même une langue ; une fois connecté, c’est la langue de votre compte AniiLogs, la même que celle du site, donc la changer à un endroit la change aux deux. Les noms propres au jeu reprennent les termes du jeu dans cette langue.
- **Les écrans du jeu sont lus dans toutes les langues :** avec Aniimo dans l’une de ses 13 langues, aLogs lit désormais ses écrans (barre du boss, écrans de résultats, Données de combat, Simulateur de holo-combat, Chasse aux œufs, votre Profil) dans cette langue, avec les propres mots du jeu : vos parties sont enregistrées et envoyées quelle que soit la langue dans laquelle vous jouez. Rien à installer : quand Windows n’a pas de reconnaissance de texte pour la langue (le thaï, ou le chinois, le japonais, le coréen et le russe sans leur OCR Windows), aLogs la lit avec son propre lecteur de texte intégré. Les noms des joueurs sont aussi lus en caractères chinois, japonais et thaïs.
- **Quand le jeu s’exécute en tant qu’administrateur,** le Tableau de bord et la page de Sanctum Helper le signalent : Windows empêche alors la touche de maintien et le bouton de manette de Sanctum Helper ainsi que les appuis automatiques d’aLogs d’atteindre le jeu. Lancez le jeu normalement, ou appuyez sur **Laisser aLogs atteindre le jeu** : après une demande d’administrateur de Windows, le compteur et Sanctum Helper s’exécutent en tant qu’administrateur jusqu’à la fermeture du jeu (la fenêtre d’aLogs, jamais).
- **Paramètres généraux › Compte :** ton compte AniiLogs au même endroit : connexion et déconnexion, ton personnage lié, qui peut voir ton profil (Public, Personnalisé ou Privé), le nom sous lequel le site t’affiche, qui peut voir Mes parties, être trouvé par ton nom d’affichage ou dans les moteurs de recherche, et Afficher mon statut en ligne. Ils sont enregistrés avec ton compte : Modifier le profil sur le site et aLogs restent toujours identiques. (Avant : Classements › Compte, et sur le site seulement.)
- **Beta Menu › Formulas** (testeurs) : les vérifications du guide des formules qui restent à tester en jeu, une carte chacune : quelle compétence de quel Aniimo cause l’effet, quoi essayer, avec une case de réponse et une de commentaire. Les réponses de tous s’affichent en direct, pour voir ce qu’il reste à tester.
- **Des plug-ins faits par d'autres :** aLogs peut désormais installer des plug-ins créés en dehors d'aLogs, une fois qu'AniiLogs les a examinés et signés. Chacun a sa place dans la barre latérale, avec son interrupteur et sa page, et quand une version approuvée plus récente sort, **Mise à jour disponible** s'affiche sous son nom : un clic l'installe, sans redémarrer aLogs. Paramètres généraux › Plug-ins les liste. Sanctum Helper est le premier : ses mises à jour, nouvelles cartes de Sanctum comprises, peuvent désormais arriver d'elles-mêmes, entre deux mises à jour d'aLogs.
- **Mode développeur, pour les créateurs de plug-ins :** lancez aLogs avec `--dev-plugins` pour faire aussi tourner votre propre plug-in non signé depuis `%LOCALAPPDATA%\aLogs\plugins-dev`. Une bannière indique qu'il est activé, et rien n'est envoyé aux classements tant qu'aLogs ne redémarre pas normalement.
- **Sanctum Helper se met à jour tout seul :** il vient désormais de ses propres versions (github.com/AniiLogs/SanctumHelper) et se trouve dans le dossier des plug-ins d'aLogs, comme tous les plug-ins. Quand AniiLogs approuve une nouvelle version, **Mise à jour disponible** s'affiche sous son nom.
- **Le mode développeur ajoute Paramètres généraux › Plug-ins :** avec `--dev-plugins`, ouvrez le dossier des plug-ins et désactivez complètement n'importe quel plug-in (aucune place dans la barre latérale, rien par-dessus le jeu) jusqu'à ce que vous le réactiviez.
- **Installez vous-même les plug-ins approuvés :** Paramètres généraux › Plug-ins liste les plug-ins qu'AniiLogs a approuvés. **Installer** en ajoute un en un clic ; il a sa propre place dans la barre latérale et se met à jour de la même façon. (Le mode développeur ajoute toujours le dossier des plug-ins et les interrupteurs qui désactivent complètement un plug-in.)
- **Les plug-ins approuvés se mettent à jour dès que leurs créateurs publient :** AniiLogs approuve un plug-in une fois, et chaque nouvelle version de son propre dépôt affiche **Mise à jour disponible** sous son nom, vérifiée avec l'empreinte du fichier donnée par GitHub. Une version retirée par AniiLogs ne tourne plus jusqu'à la suivante.
- **Les mises à jour de plug-ins apparaissent en 15 minutes environ :** aLogs les cherche toutes les 15 minutes, même réduit ou dans la zone de notification, et chaque fois que vous ouvrez Paramètres généraux › Plug-ins ou la page d'un plug-in.
- **La version de chaque plug-in d'un coup d'œil :** elle s'affiche sous son nom dans la barre latérale (« v1.0.2 »). Quand une mise à jour existe, l'avis de mise à jour prend sa place.
- **La version d'aLogs à côté de son nom dans la barre latérale :** « v0.1.40 », ou avec le numéro de bêta en ambre sur une bêta (« v0.1.40 B14 »).
- **À propos › Rechercher des mises à jour vérifie aussi chaque plug-in,** pour que la mise à jour d'un plug-in s'affiche sous son nom en même temps que celle d'aLogs.
- **Aniimo Outings, un nouveau plug-in, est fourni avec aLogs et activé :** il lit l’écran des récompenses quand vos Aniimo reviennent d’une sortie et envoie ce qu’ils ont rapporté à AniiLogs pour les tableaux de butin. Il n’a pas de place dans la barre latérale : si vous n’en voulez pas, désactivez-le dans Paramètres généraux › Plug-ins ; il reste désactivé.

### Améliorations
- **Prêt pour la mise à jour Saison 2 d'Aniimo (10 déc.) :** le compteur et les classements connaissent les boss nouveaux et modifiés, les semaines d'Interlink vont jusqu'au 18 janvier, et Sanctum Helper a les cartes des nouvelles dispositions de Sanctum.
- **Une astuce pour des cartes de Sanctum instantanées :** quand Paramètres › Paramètres d'affichage › Illumination globale précalculée est désactivée dans le jeu, la page de Sanctum Helper propose de l’activer. Le jeu indique alors quel Sanctum il charge, et Sanctum Helper affiche sa carte aussitôt au lieu d’attendre de reconnaître votre mini-carte.
- **Sanctum Helper distingue plus sûrement les Sanctums qui se ressemblent :** quand deux agencements se ressemblent sur votre mini-carte, il compare les endroits où leurs cartes diffèrent, et attend au lieu de deviner tant que deux correspondent encore à ce que vous avez exploré.
- **Signaler un problème envoie les lignes où le jeu charge ses zones,** tirées de son propre journal, pour vérifier un Sanctum mal identifié par rapport à ce que le jeu a chargé.
- **Vos commandes reviennent dès qu’aLogs a capturé l’écran :** en Chasse aux œufs, au Nexus et au Simulateur de holo-combat, aLogs garde vos commandes seulement jusqu’à ce que l’écran soit lu et ses captures conservées ; l’envoi se fait en arrière-plan. Sur l’écran de rang de la Chasse aux œufs, elles reviennent au bout de 15 s au plus, et l’écran est quand même lu et envoyé.
- **Tout ce qu’affiche aLogs est désormais dans votre langue,** y compris les messages du serveur AniiLogs (connexion, photos de profil, Signaler un problème, la ligne des classements sur le Tableau de bord), les étiquettes de carte, la boussole et les noms de touches de Sanctum Helper, les descriptions des modules et la fenêtre de langue du programme d’installation.
- **À jour avec la mise à jour du jeu du 11 déc. (build 4168523) :** les boss renommés (Alpha Thunderstorm Turbo, Alpha Jartillary) et les nouveaux noms ajoutés par le jeu sont connus dans les 13 langues, donc le compteur et les classements les affichent comme le jeu.

### Corrections
- **Le navigateur de dispositions de Sanctum Helper affiche chaque disposition jeu fermé :** sans Aniimo lancé, il affichait une image cassée pour chacune.
- **Serveur Europe : Sanctum Helper voit vos parties de Chasse aux œufs.** Le serveur Europe nomme ses serveurs de jeu autrement que les serveurs Amériques et Asie-Pacifique, si bien qu’aLogs ne savait jamais que vous étiez en partie là-bas.
- **Lier le personnage fonctionne même si aLogs a démarré avant votre connexion,** et l'appli indique quand votre Profil est en cours de lecture.
- **Les parties de Chasse aux œufs renvoient leurs clips :** depuis la mise à jour du jeu du 11 déc., certains compteurs n'envoyaient aucun clip avec une partie.
- **Plug-ins : « Vérifier maintenant » peut de nouveau être cliqué après la première vérification.**
- **Mettre à jour un plug-in pendant que le jeu tourne en administrateur ne le casse plus jusqu'au prochain redémarrage** (Sanctum Helper perdait sa carte).
- **Simulateur : ouvrir un coffre de récompense près de la porte de sortie ne bloque plus vos commandes pendant 8 secondes.**
- **Simulateur : l'écran Gizmo lit de nouveau chaque gizmo depuis la Saison 2** (il n'en lisait qu'une partie).
- **Simulateur : votre manette n'atteint plus le jeu pendant qu'aLogs lit l'écran Gizmo.**
- **Les parties du Nexus ont de nouveau leur image de Composition** (l’écran Composition a un nouveau titre depuis la Saison 2).
- **Simulateur : un Gizmo de Noyau amélioré (Final) compte de nouveau 3 choix,** donc chaque Gizmo est lu.

## 0.1.39

### Nouveautés
- **Vos utilisations de compétences de soutien sont comptées :** aLogs compte combien de fois vous utilisez les compétences de noyau de vos trois Aniimo de soutien et votre Ultime dans un combat du Nexus, et envoie ces décomptes avec la partie.
- **Ouvrir le dossier de Player.log :** un bouton du Tableau de bord qui ouvre le dossier du journal propre au jeu.
- **Votre ping, dans Paramètres généraux › Réseau :** tant que l’onglet est ouvert, aLogs mesure votre ping vers le serveur du jeu toutes les quelques secondes, et montre combien de temps le jeu a mis à se connecter au serveur propre à chaque zone (monde partagé, votre propre monde, donjons).
- **Votre ping sur le jeu (Réseau › Afficher mon ping sur le jeu, activé par défaut) :** en bas à gauche, affiché comme le jeu affiche votre UID en bas à droite. L’onglet Réseau indique aussi la région du serveur et les serveurs pingés.

### Améliorations
- **Les parties du Simulateur de holo-combat indiquent la forme de chaque Aniimo,** lue sur sa carte à l’écran Victoire.
- **Seules les parties vont dans les classements du Nexus :** votre meilleur score du menu du jeu reste dans votre propre historique de scores, et n’est envoyé que si le site compte les scores du menu pour votre compte.
- **Plus léger pour votre PC pendant un match de Chasse aux œufs :** tant qu’aucun écran n’est affiché, aLogs regarde le haut de l’image du jeu, où s’affichent une barre de boss et le titre de l’écran de fin, et lit ce titre quelques fois par seconde. Avant, il copiait toute la fenêtre à chaque coup d’œil et lisait chaque zone de texte à chaque fois. L’écran de fin est toujours retenu dès qu’il s’affiche, puis lu et envoyé.
- **Sanctum Helper est plus léger pour votre PC pendant une partie de Chasse aux œufs :** il regarde la mini-carte 30 fois par seconde (60 avant) et dessine sa carte jusqu’à 30 fois par seconde (60 avant), et déterminer où vous êtes prend d’un quart à un peu plus de la moitié du temps d’avant, selon la carte (toujours environ 15 fois par seconde). La flèche, le cône de vue et la carte bougent par pas de 1/30 s.
- **L’option de Performances « Redessiner la carte de coin pendant vos déplacements » a disparu :** elle ne changeait rien, ses deux choix dessinaient la carte de la même façon.
- **Chasse aux œufs : le Tableau de bord indique « extraction » pour un match dont vous êtes sorti,** le mot du jeu lui-même (il disait « évasion »).

### Corrections
- **L’Offre spéciale du chef d’équipe est lue même quand les personnages derrière l’écran Composition bougent,** et relue après un changement de places.
- **Le butin de Chasse aux œufs d’un million ou plus est lu (jusqu’à 999 999 999) :** un butin à sept chiffres perdait son dernier chiffre, donc le match était envoyé sans son butin et n’apparaissait pas au classement du butin.
- **Simulateur de holo-combat : le MVP n’est plus jamais laissé hors de l’équipe,** même quand un autre Aniimo lui ressemble beaucoup : la carte MVP est comparée à la composition de l’écran Détails de l’entraînement.
