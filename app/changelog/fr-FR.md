# aLogs — notes de version (Français)

## 0.1.56

### Nouveautés
- **Cinq listes de plus cochent votre liste de contrôle :** « Mes collections » a maintenant deux parties, « Mes Aniimo » et « Mes objets de collection », et dans celle-ci un onglet pour chacune : Index du logis, Badges, Profil (avatars, cadres, titres et cartes), la Vitrine d’Opération : Chasse aux œufs et Apparence (vêtements, accessoires et coiffures). aLogs ouvre la liste dans le jeu, la parcourt et coche ce que vous avez. aLogs ne fait que regarder : rien n’est récupéré, enfilé ni déplacé. Pour l’Index du logis, vous devez être dans votre Foyer.
- **Un bouton pour tout :** « Tout parcourir », à droite des onglets de « Mes collections », parcourt vos compositions, votre Aniimopédia, votre Journal de voyage et les cinq listes, l’un après l’autre. aLogs met lui-même le jeu au premier plan et s’arrête dès que vous bougez la souris.
- **Les nouveautés se cochent toutes seules :** quand le jeu affiche « Index du logis déverrouillé » dans votre Foyer, ou « Badge obtenu » n’importe où, aLogs le coche aussitôt sur votre liste. Inutile de reparcourir les listes.

## 0.1.55

### Nouveautés
- **Votre Journal de voyage coche votre liste de contrôle :** dans « Mes collections », ouvrez « Journal de voyage », appuyez sur « Parcourir mon Journal de voyage » et passez au jeu. aLogs ouvre le Journal de voyage, lit Écrits, Paysages et Curiosités et coche chaque page que vous avez trouvée.
- **Dernière frappe dans le Nexus :** aLogs lit qui a porté le dernier coup et l’envoie avec votre partie. Les classements l’affichent à côté de ce joueur. Dans une partie avec deux boss, il peut y avoir deux joueurs.

### Améliorations
- **« Mes Aniimo » s’appelle maintenant « Mes collections »** et a des onglets en haut : Compositions de combat, Aniimopédia, Journal de voyage et Équipes du simulateur.
- **Boss du monde ouvert :** quand aLogs n’entend pas le son de la mise à mort du boss, il calcule maintenant la fin du combat avec une demi-seconde de précision en plus.

### Corrections
- **L’image des Données de combat** montre le tampon « Dernière frappe » en entier. Jusqu’ici, le haut était coupé.

## 0.1.54

### Nouveautés
- **Mode diagnostic des plug-ins** (Paramètres généraux › Performances › Diagnostic) : une fois activé, « Signaler un problème » envoie aussi les journaux et réglages des plug-ins AniiLogs et quelques images de ce qu’ils ont vu, pour pouvoir trouver un problème de plug-in. Il est désactivé au départ. Le journal de Sanctum Helper partait auparavant avec chaque signalement ; désormais, il ne part que si ce mode est activé.

### Corrections
- **Les compétences sont lues par leur nom.** Jusqu’ici, aLogs se fiait aux images, et certains Aniimo ont deux compétences qui se ressemblent : l’une d’elles restait vide dans le Créateur d’équipe. (En chinois, japonais, coréen et thaï, c’est l’image et le symbole de l’élément en dessous qui décident.)
- **« Mes Aniimo » et le Créateur d’équipe disent la même chose** sur ce qui n’a pas encore été lu, la mise à jour de vos compositions rouvre ces Aniimo, et un Aniimo qui n’est pas « Parfait » ne compte plus comme non lu.
- **Deux Aniimo identiques restent tous les deux dans la liste,** même si leurs CP sont presque les mêmes. Jusqu’ici, le dernier regardé pouvait prendre la place de l’autre.

## 0.1.53

### Nouveautés
- **Vos compositions de combat remplissent d’elles-mêmes le Créateur d’équipe :** dans Mes Aniimo, appuyez sur « Parcourir mes compositions de combat » et passez au jeu. aLogs ouvre vos compositions une à une et clique sur chaque Aniimo, et le Créateur d’équipe d’AniiLogs peut importer tous vos builds. À la fin, la composition que vous aviez avant est de nouveau déployée. Ensuite, le bouton s’appelle « Mettre à jour mes compositions de combat » et n’ouvre que celles où un Aniimo ou sa CP a changé. aLogs utilise votre souris et s’arrête dès que vous la bougez.

### Améliorations
- **N’importe quel Aniimo de votre stockage peut aussi y aller :** choisissez-le dans le jeu et ouvrez son premier onglet (stats) et son deuxième onglet (compétences), dans n’importe quel ordre. aLogs l’ajoute, ou le met à jour si vous l’avez entraîné depuis ou si vous avez changé une compétence ou son objet porté.
- **Sur un autre PC,** aLogs récupère vos compositions de combat et vos Aniimo depuis votre compte et continue à partir de là. Avant, la première liste d’un nouveau PC remplaçait l’autre.
- **Les boutons de Mes Aniimo qui utilisent votre souris** ne marchent que pendant que le jeu tourne.
- **Étincelant dépend de son type :** aLogs coche Étincelant dans votre liste de contrôle dès qu’il connaît un des types de l’Aniimo. Une image de l’Aniimopédia ne révèle que l’Éclat étincelant et l’Ombre étincelante ; « Parcourir mes Aniimopédias » lit tous les types. Les lignes de « Images de l’Aniimopédia » les comptent maintenant aussi.

### Corrections
- **Nexus avec le jeu dans une autre langue que l’anglais :** les coéquipiers IA ne comptent plus comme des joueurs. Avant, une partie en solo apparaissait parmi les équipes de quatre.

## 0.1.52

### Nouveautés
- **Vos types étincelants cochent votre liste de contrôle :** dans Mes Aniimo, appuyez sur « Parcourir mes Aniimopédias » et passez au jeu. aLogs ouvre vos Aniimopédias, parcourt tous les Aniimo que vous avez capturés et coche chaque type étincelant que vous possédez : Type I à X, Éclat étincelant et Ombre étincelante. aLogs utilise votre souris et s’arrête dès que vous la bougez. Cela ne fait qu’ajouter des coches, aucune n’est jamais retirée.
- **Mes Aniimo,** une page à part entière dans la barre latérale : aLogs lit vos compositions de combat et les builds de vos Aniimo pendant que vous les regardez dans le jeu, et le Créateur d’équipe d’AniiLogs peut les importer avec leurs stats, leur potentiel, leur personnalité, leurs compétences et leurs objets portés. Vous seul pouvez les y voir. Ce qu’aLogs ne lit pas avec certitude reste vide. La page indique quoi ouvrir dans le jeu, et vous pouvez y désactiver l’envoi.
- **Votre Aniimopédia coche votre liste de contrôle :** dans le jeu, allez dans Aniimopédia › Aperçu › Mode Forme et appuyez sur le bouton de partage en bas à droite, une fois pour chaque Aniimopédia. aLogs trouve l’image, même si vous l’avez partagée plus tôt, et coche les formes capturées sur votre liste de contrôle AniiLogs. Aucune coche n’est jamais retirée, et l’image reste sur votre PC.

### Améliorations
- **Le bas de la barre latérale reste toujours visible :** avec beaucoup de plug-ins, leur liste défile, et l’avis de mise à jour, la ligne d’état et votre compte restent à l’écran.
- **Les cadres d’avatar animés** apparaissent désormais aussi sur votre profil AniiLogs. Ouvrez votre Profil dans le jeu quelques secondes.

### Corrections
- **Simulateur de holo-combat : une partie perdue ne compte plus comme une victoire** quand aLogs n’arrivait pas à lire le titre de l’écran de fin.
- **Les Points de style de votre profil AniiLogs** ne perdent plus leur dernier chiffre.
- **Les parties de Chasse aux œufs comptent toujours pour la saison où elles ont été jouées.** Beaucoup étaient envoyées sans saison et manquaient aux classements de cette saison.
- **Chaque partie de Chasse aux œufs garde son issue,** même quand un message du jeu cache le titre de l'écran de fin.
- **Nexus : une partie arrêtée trop tôt par le chef ne compte plus comme réussie** quand aLogs avait manqué le court message du jeu.
- **Avec le jeu dans une autre langue que l’anglais :** une lettre mal lue n’envoie plus une partie du Simulateur de holo-combat dans le classement d’un autre élément, un rang lu seulement en partie ne fait plus de vous un Maître de la chasse aux œufs, et les temps et nombres d’œufs à partir de 100 ne se perdent plus.

## 0.1.50

### Nouveautés
- **Historique des parties,** une page à part entière dans la barre latérale : aLogs conserve sur votre PC vos combats du Nexus et vos parties du Simulateur de holo-combat, réussis ou non, avec le temps, les chiffres, votre équipe et des images des résultats. Cela fonctionne sans connexion à un compte et même avec les classements désactivés, et rien de ce qui s’y trouve n’est jamais envoyé. Les parties antérieures qu’aLogs a encore y sont ajoutées. Dans **Options**, vous choisissez ce qui est conservé, dans quel dossier et pendant combien de temps (toujours, sauf si vous choisissez un nombre de jours).
- **Récupérez vos parties depuis AniiLogs :** l’Historique des parties peut copier vos parties et leurs images de votre compte AniiLogs sur votre PC : toutes, ou seulement celles jouées depuis le début de la saison, ces derniers jours ou entre deux dates. Il vous le propose à la première ouverture de la page ; ensuite, vous le trouverez dans **Options**.
- **Votre propre ordre dans la barre latérale :** faites glisser ses entrées là où vous les voulez, dans Paramètres généraux › Thèmes › Barre latérale. Les plug-ins du Tableau de bord suivent le même ordre.
- **Les plug-ins qui ouvrent leur propre application** peuvent désormais occuper toute la page, et un voyant dans la barre latérale indique si cette application est en cours d’exécution.

### Corrections
- **Les paramètres d’aLogs ne se perdent plus :** si leur fichier était illisible pendant un instant, la modification suivante pouvait remplacer tout son contenu par ce seul réglage. Désormais, le fichier reste tel quel.
- **Un réglage modifié deux fois de suite garde le second choix :** pendant que la première modification était encore en cours d’enregistrement, la seconde était oubliée et la première revenait.
- **Nexus : le point fort « Moins de coups subis »** était lu comme « Plus de coups subis », son contraire. Il est désormais lu correctement dans toutes les langues du jeu.

## 0.1.49

### Nouveautés
- **Choisissez comment les notifications se déplacent,** dans Paramètres généraux › Notifications : leur apparition et leur disparition, par exemple en fondu ou en glissant depuis ou vers n’importe quel côté, la durée de l’animation et leur durée d’affichage. Cela vaut pour les notifications de tous les plug-ins, et un petit aperçu joue ce que vous avez choisi.

### Améliorations
- **Liste de contrôle et Guides sont désormais des onglets de la page AniiLogs.** Les onglets viennent maintenant du site lui-même : une section qui y est ajoutée apparaît sans mise à jour d’aLogs.
- **Plus rien ne recouvre la page AniiLogs :** la cloche, **Ouvrir dans le navigateur**, la langue et les paramètres se trouvent au bout des onglets. Auparavant, ils flottaient sur les boutons de la page.

### Corrections
- **AniiLogs reste sur la page que vous aviez ouverte** quand votre thème, votre langue ou votre personnage change. Auparavant, on revenait au dernier onglet cliqué, et un nouveau thème n’apparaissait qu’à l’onglet suivant.

## 0.1.48

### Nouveautés
- **Une option pour les autels de la Perle des marées** sur les cartes de Sanctum Helper, dans Sanctum Helper › Marqueurs › Objectifs. Nécessite Sanctum Helper 1.0.32 ou plus récent.

### Améliorations
- **L’automatisation est activée dans une nouvelle installation :** dès que vous envoyez vos résultats aux classements, aLogs réunit lui-même les preuves, comme les Données de combat d’une partie du Nexus. Vous pouvez la désactiver dans Classements › Automatisation. Si vous avez déjà aLogs, votre réglage reste tel quel.
- **Votre cadre d’avatar et vos badges sur votre profil AniiLogs :** ouvrez votre Profil dans le jeu quelques secondes, et aLogs lit votre cadre d’avatar et les quatre badges que vous affichez. Ce qui n’est pas reconnu avec certitude est laissé de côté.
- **Les équipes du Simulateur de holo-combat gardent la forme de chaque Aniimo :** **Importer depuis le jeu** dans le Créateur d’équipe reprend désormais une Forme régionale ou une Forme prismana telle quelle, et non comme la Forme de base.

### Corrections
- **Windows 10 : les superpositions restent hors des enregistrements et captures d’écran quand vous les y désactivez :** le réglage n’avait aucun effet sous Windows 10. Les étiquettes HP le suivent désormais aussi.
- **Niveau et EXP sur votre profil AniiLogs :** avec le jeu en allemand, espagnol, français, portugais, russe, japonais, coréen ou chinois, aLogs ne reconnaissait pas la carte d’EXP du jeu, et les deux n’y étaient jamais mis à jour. C’est désormais le cas.
- **Photos : une photo refusée par le site n’arrête plus les autres :** si vous en envoyez plusieurs et que l’une ne passe pas, par exemple parce que son personnage est lié à un autre compte, les autres sont envoyées quand même.
- **Clips de vos parties avec le jeu sur un second écran :** aLogs comptait la position de l’écran sur le bureau dans la taille du jeu. Un clip en 4K pouvait donc avoir quatre fois plus de pixels que nécessaire, et un clip plus petit être deux fois moins net. La taille est désormais la bonne sur tous les écrans.
- **« Vous êtes attaqué » dans les fenêtres plus hautes que le 16:9,** comme 1920 x 1200 et 2560 x 1600 : aLogs y cherchait votre barre de HP un peu trop haut, et l’alerte n’apparaissait donc très probablement jamais.
- **Nexus : le boss est de nouveau reconnu sur l’écran d’avant combat :** la saison 2 a changé cet écran et aLogs n’arrivait pas à le lire, si bien qu’un combat pouvait démarrer un peu tard.
- **Nexus : l’Aniimo principal d’un joueur ne manque plus :** après un nom mal lu ou un dernier regard vide sur votre équipe, une partie pouvait être envoyée sans l’Aniimo principal d’un joueur.

## 0.1.47

### Nouveautés
- **Une option pour les emplacements possibles du Farfabourse veinard** sur les cartes de Sanctum Helper, dans Sanctum Helper › Marqueurs › Objectifs. Nécessite Sanctum Helper 1.0.27 ou plus récent.

### Améliorations
- **Une mise à jour officielle n’affiche que sa version,** par exemple « aLogs 0.1.47 », sans numéro de compilation interne à la suite. Une bêta indique toujours laquelle c’est.

### Corrections
- **Simulateur de holo-combat : le niveau de l’écran Détails de l’entraînement est de nouveau lu :** le jeu l’écrit autrement depuis la saison 2, si bien que le bouton **Importer depuis le jeu** du Créateur d’équipe ne recevait aucune équipe et que les parties étaient envoyées sans le niveau choisi.
- **Utilisation inutile du processeur avec certaines fenêtres du jeu :** si la fenêtre faisait plus de 3840 pixels de large ou 2160 de haut, ou si elle débordait de l’écran sous Windows 10, aLogs pouvait occuper pour rien la majeure partie d’un cœur du processeur.
- **Fenêtres du jeu plus grandes que la 4K :** si la fenêtre faisait plus de 3840 pixels de large ou 2160 de haut, par exemple 5120 x 1440, aLogs et ses plug-ins ne voyaient rien du jeu. Désormais, ils le voient.
- **Écrans ultra-larges (21:9) :** en 2560 x 1080 et en 3440 x 1440, aLogs manquait ce que le jeu affiche aux bords gauche et droit de l’écran : les Profils et les cartes de joueur, votre Composition avant un combat, l’écran de fin et les Infos sur le rang de Chasse aux œufs, les Détails de l’entraînement du Simulateur de holo-combat, ainsi que les portraits et les compétences de votre équipe en combat. Il les lit désormais là aussi, et le bouton aLogs s’affiche à côté de l’icône Chat du jeu. Sur des écrans encore plus larges, comme en 32:9, une partie peut encore lui échapper.
- **L’alerte « Vous êtes attaqué dans Aniimo » :** après sa première apparition, une fenêtre invisible de la taille du jeu restait par-dessus jusqu’à la fermeture d’aLogs. Désormais, elle disparaît avec l’alerte.
- **Nexus : les combats à deux boss démarrent à temps même après une longue attente :** si l’équipe restait plus de trois minutes sur l’écran d’avant combat, qui nomme les deux boss, aLogs ne le reconnaissait pas et démarrait le combat un peu tard.
- **Nexus : DPS et HP de Jarrtillerie Alpha :** à partir de 9 étoiles, ce boss se divise en deux. aLogs ne comptait pas la part de dégâts de son jumeau, puis lui attribuait trop de HP. Désormais, le DPS est proche de celui du jeu et les HP affichés sur la barre du boss sont justes.
- **Nexus : DPS et HP de Voltignasse Alpha et de Casquillon Alpha :** les fichiers du jeu leur donnent encore leurs anciens HP, bien plus bas, et aLogs affichait donc moins de la moitié des vrais DPS de l’équipe. Les deux valeurs sont maintenant proches de celles du jeu.
- **« Vous êtes attaqué » seulement quand c’est vrai :** la plupart de ces alertes venaient d’un nombre de HP mal lu, comme 1 595 au lieu de 15 395. La longueur de votre barre de HP doit maintenant correspondre au nombre. Vous pouvez aussi désactiver l’alerte dans Compteur de DPS › Superposition › Alerte « Vous êtes attaqué ».
- **Compteur de DPS : les menus et le décor ne sont plus pris pour une barre de boss :** le compteur ne cherche plus la barre qu’à la hauteur où le jeu l’affiche, et chaque recherche est aussi environ trois fois plus rapide.

## 0.1.46

### Nouveautés
- **Un lien « Code source (Git) » pour chaque plug-in** dans Paramètres généraux › Plug-ins, à côté de sa version. **Détails** (auparavant Paramètres) explique maintenant ce que fait le plug-in et ce qu’il propose, au-dessus de ses options.

### Améliorations
- **La page d'un plug-in a le même fond qu'aLogs,** dans tous les thèmes : ses cartes ressortent au lieu de s'y fondre.

### Corrections
- **CP sur l’écran de Composition en russe, en espagnol et en portugais :** la mise à jour du jeu du 24 décembre a ajouté des marques invisibles à ses textes, et aLogs ne trouvait plus le mot de ces langues pour « CP: ».
- **BREAK des boss d’Interlink et du Sanctum :** aLogs utilisait encore les tailles de jauge d’avant la saison 2.

## 0.1.45

### Nouveautés
- **Les cartes de Sanctum Helper à partir de votre propre jeu, d'un simple bouton :** Sanctum Helper › Général propose **Créer les cartes**. Sanctum Helper lit alors chaque Sanctuaire perdu et l'île dans le jeu installé sur votre PC, à pleine vitesse, et s'arrête quand c'est fini. Une ligne en dessous indique où il en est, puis ce qui a été créé ; le bouton devient ensuite **Recréer les cartes**. Sanctum Helper le fait aussi tout seul, en arrière-plan, après une mise à jour du jeu. Nécessite Sanctum Helper 1.0.24 ou plus récent.

### Améliorations
- **aLogs utilise toute la fenêtre :** dans une grande fenêtre ou en plein écran, les cartes de chaque page se placent côte à côte au lieu d'une seule colonne étroite, et le texte, les boutons et les images grandissent avec la fenêtre.
- **Un Tableau de bord avec tous les plug-ins :** ce que fait chacun et s'il est activé. Cliquez sur l'un d'eux pour l'ouvrir.
- **Une page À propos plus courte :** **Rechercher des mises à jour** et les trois dernières notes de version viennent en premier. La longue explication sur la capture d'écran de Windows 10 ne s'ouvre que si vous le voulez.
- **La page propre à un plug-in suit votre thème,** si le plug-in le permet. Elle remplit la fenêtre et n'a plus qu'une barre de défilement au lieu de deux.
- **Sanctum Helper quitte la barre latérale quand votre aLogs ne l'inclut pas,** au lieu d'afficher « Absent de cette version ».

## 0.1.44

### Nouveautés
- **Les nouveaux plug-ins d'AniiLogs apparaissent d'eux-mêmes :** un plug-in publié par AniiLogs apparaît maintenant dans Paramètres généraux › Plug-ins › **Plug-ins approuvés** dès sa sortie, prêt à installer, et se met à jour comme les autres.
- **Des notes de version pour chaque plug-in :** appuie sur **Notes de version** à côté du nom d'un plug-in dans Paramètres généraux › Plug-ins pour voir ce qui a changé à chaque version. Quand une mise à jour sort, ses notes sont là avant que tu l'installes.
- **Un PC partagé ? Chaque compte de jeu a maintenant sa propre connexion :** quand quelqu'un d'autre se connecte à Aniimo sur votre PC, aLogs passe tout seul à son nom et à sa connexion Discord, puis revient aux vôtres. Les parties, les rangs et les photos ne vont qu'au compte utilisé pour jouer. Rien n'est envoyé pour un compte de jeu tant que vous n'avez pas choisi sa connexion dans Paramètres généraux › **Compte**, où vous pouvez aussi déconnecter tout le monde ou retirer un compte du PC. Si aLogs a vu plusieurs comptes de jeu sur votre PC, choisissez une connexion pour chacun après cette mise à jour. Vous pouvez aussi afficher vous-même un autre compte du PC, ou désactiver le changement automatique. Et quand le jeu affiche un nouveau nom pour vous, aLogs demande si vous en avez changé.

### Améliorations
- **Le raccourci manette laisse les autres combinaisons tranquilles :** si le raccourci marche/arrêt d'aLogs est un seul bouton, comme Xbox, appuyer dessus en maintenant LB, RB, LT ou RT ne bascule plus aLogs : un plug-in peut donc utiliser LB + Xbox. Un raccourci qui comprend l'un d'eux fonctionne comme avant.
- **Les raccourcis manette affichent les icônes des boutons :** le raccourci marche/arrêt d'aLogs s'affiche maintenant avec des icônes sous son bouton par-dessus le jeu et dans les Paramètres généraux, au lieu de noms comme RB+Xbox. Les icônes viennent de Steam sur ton PC ; sans Steam, tu vois les noms comme avant.
- **LB + Xbox ne peut plus être choisi comme raccourci de manette :** cela ouvre le menu de Steam. Si c'est ton raccourci actuel, il reste jusqu'à ce que tu en choisisses un autre.
- **Moins de mémoire pendant que vous jouez :** les images du jeu prises par aLogs pouvaient occuper plusieurs centaines de Mo en 4K. Il ne garde plus que les quelques images nécessaires et les libère quand rien ne lit l'écran.
- **Des lignes entre les options :** dans chaque carte qui contient plusieurs options, une ligne les sépare maintenant. On voit mieux quels textes et quels boutons vont ensemble.

## 0.1.43

### Corrections
- **Les mises à jour de plug-ins s'affichent sans redémarrage :** après la mise à jour d'un plug-in, aLogs gardait son ancienne page et son ancien onglet de paramètres jusqu'au redémarrage d'aLogs. Les nouveaux s'affichent maintenant tout de suite.

## 0.1.42

### Nouveautés
- **Les plug-ins en deux onglets :** Paramètres généraux › Plug-ins contient maintenant **Vos plug-ins**, tous ceux que vous avez avec leur interrupteur, leurs paramètres et leurs mises à jour, et **Plug-ins approuvés**, tous ceux qu'AniiLogs a approuvés, avec **Installer** pour les ajouter à votre aLogs.
- **L'interrupteur de Vos plug-ins désactive un plug-in complètement :** il ne tourne plus et disparaît de la barre latérale jusqu'à ce que vous le réactiviez là. Les interrupteurs de la barre latérale, le bouton sur le jeu et son raccourci ne font que mettre en pause les plug-ins activés.
- **Les plug-ins peuvent synchroniser votre liste :** une fois connecté, un point marqué comme récupéré dans un plug-in est coché dans votre liste sur le site, et inversement. Overworld Map, une carte en direct du monde où vous êtes (Plug-ins approuvés), est le premier à s'en servir.
- **Le raccourci marche/arrêt d'aLogs répond tout de suite :** un nouvel avis sur le jeu s'affiche aussitôt sous celui encore visible, et remonte quand celui-ci a disparu. L'avis du raccourci n'attend jamais.

### Corrections
- **Le raccourci marche/arrêt d'aLogs rétablit tout :** un plug-in qu'il avait désactivé pouvait le rester pour de bon après quelques appuis (c'était le cas d'Aniimo Outings).
- **Interlink : les chiffres restent avec le bon joueur quand quelqu'un part plus tôt :** les données de combat affichent alors moins de cartes que l'équipe n'avait de joueurs, et aLogs les attribuait aux mauvais joueurs. Il se fie maintenant au nom de chaque carte.
- **Votre profil :** si votre nom n'était pas encore affiché pendant l'ouverture de la page, aLogs abandonnait tout ce qu'il lisait à ce moment-là. Il regarde maintenant simplement une nouvelle fois.

## 0.1.41

### Corrections
- **Interlink : une partie arrêtée par le chef d'équipe ne passe plus pour un boss vaincu :** si un autre message était à l'écran au même moment, aLogs manquait l'avis du jeu et la partie était envoyée comme une victoire.
- **Interlink : vos chiffres restent avec votre nom :** quand un nom de l'écran de résultats n'était pas encore lisible, aLogs le prenait sur l'écran d'équipe, qui peut afficher les joueurs dans un autre ordre. Il regarde maintenant une nouvelle fois et laisse un nom vide plutôt que de deviner quand l'ordre diffère.

## 0.1.40

### Nouveautés
- **aLogs dans votre langue :** l’application, tout ce qu’elle affiche par-dessus le jeu, les cartes et notifications de Sanctum Helper, la zone de notification, les fenêtres de mise à jour, l’installateur et ces notes de version, dans les 13 langues du jeu. **Utiliser la langue du jeu** (Paramètres généraux › Général, activé par défaut) suit la langue choisie dans Aniimo, et change avec elle quand vous la changez dans le jeu. Désactivez-le pour choisir vous-même une langue ; une fois connecté, c’est la langue de votre compte AniiLogs, la même que celle du site, donc la changer à un endroit la change aux deux. Les noms propres au jeu reprennent les termes du jeu dans cette langue.
- **Les écrans du jeu sont lus dans toutes les langues :** avec Aniimo dans l’une de ses 13 langues, aLogs lit désormais ses écrans (barre du boss, écrans de résultats, Données de combat, Simulateur de holo-combat, Chasse aux œufs, votre Profil) dans cette langue, avec les propres mots du jeu : vos parties sont enregistrées et envoyées quelle que soit la langue dans laquelle vous jouez. Rien à installer : quand Windows n’a pas de reconnaissance de texte pour la langue (le thaï, ou le chinois, le japonais, le coréen et le russe sans leur OCR Windows), aLogs la lit avec son propre lecteur de texte intégré. Les noms des joueurs sont aussi lus en caractères chinois, japonais et thaïs.
- **Quand le jeu s’exécute en tant qu’administrateur,** le Tableau de bord et la page de Sanctum Helper le signalent : Windows empêche alors la touche de maintien et le bouton de manette de Sanctum Helper ainsi que les appuis automatiques d’aLogs d’atteindre le jeu. Lancez le jeu normalement, ou appuyez sur **Laisser aLogs atteindre le jeu** : après une demande d’administrateur de Windows, le compteur et Sanctum Helper s’exécutent en tant qu’administrateur jusqu’à la fermeture du jeu (la fenêtre d’aLogs, jamais). Si aLogs lui-même est lancé en tant qu’administrateur, tout aLogs atteint déjà le jeu : rien n’est demandé.
- **Paramètres généraux › Compte :** ton compte AniiLogs au même endroit : connexion et déconnexion, ton personnage lié, qui peut voir ton profil (Public, Personnalisé ou Privé), le nom sous lequel le site t’affiche, qui peut voir Mes parties, être trouvé par ton nom d’affichage ou dans les moteurs de recherche, et Afficher mon statut en ligne. Ils sont enregistrés avec ton compte : Modifier le profil sur le site et aLogs restent toujours identiques. (Avant : Classements › Compte, et sur le site seulement.)
- **Plug-ins :** aLogs peut désormais exécuter des plug-ins créés en dehors d'aLogs, une fois qu'AniiLogs les a examinés et approuvés. Paramètres généraux › Plug-ins liste tous les plug-ins approuvés, et **Installer** en ajoute un en un clic. Chacun a sa place dans la barre latérale, avec son interrupteur, sa page et sa version sous son nom. Quand son créateur publie une nouvelle version, **Mise à jour disponible** s'y affiche en 15 minutes environ (aussi avec aLogs réduit ou dans la zone de notification, et tout de suite quand vous recherchez les mises à jour) ; un clic l'installe, sans redémarrer aLogs. Une version retirée par AniiLogs ne tourne plus. Dans Paramètres généraux › Plug-ins, chaque plug-in, installé ou non, tient sur une ligne, avec **Installer** ou **Mettre à jour** juste à côté de son nom.
- **Sanctum Helper est désormais un plug-in :** il vient de ses propres versions (github.com/AniiLogs/SanctumHelper) et se met à jour tout seul, nouvelles cartes de Sanctum comprises, entre deux mises à jour d'aLogs.
- **Mode développeur, pour les créateurs de plug-ins :** lancez aLogs avec `--dev-plugins` pour exécuter aussi votre propre plug-in non signé depuis `%LOCALAPPDATA%\aLogs\plugins-dev`, ouvrir le dossier des plug-ins depuis Paramètres généraux › Plug-ins et désactiver complètement n'importe quel plug-in jusqu'à ce que vous le réactiviez. Une bannière indique qu'il est actif, et rien n'est envoyé aux classements tant qu'aLogs n'a pas redémarré normalement.
- **La version d'aLogs à côté de son nom dans la barre latérale :** « v0.1.40 », ou avec le numéro de bêta en ambre sur une bêta (« v0.1.40 B14 »).
- **Aniimo Outings, un nouveau plug-in, est fourni avec aLogs et activé :** il lit l’écran des récompenses quand vos Aniimo reviennent d’une sortie et envoie ce qu’ils ont rapporté à AniiLogs pour les tableaux de butin. Il n’a pas de place dans la barre latérale : si vous n’en voulez pas, désactivez-le dans Paramètres généraux › Plug-ins ; il reste désactivé.
- **Lire les données enregistrées du jeu sur ce PC :** un nouvel interrupteur dans Paramètres généraux › Compte. Pendant que le jeu tourne, aLogs lit ce que le jeu enregistre sur ce PC pour le personnage que tu joues, pour que les plug-ins puissent vérifier ce qu'ils lisent à l'écran (Aniimo Outings s'en sert pour ce que tes sorties ont rapporté). Cela ne quitte jamais ce PC et est supprimé à la fermeture du jeu.
- **Les plug-ins peuvent se mettre à jour seuls :** cochez **Mise à jour auto** sur la ligne d'un plug-in dans Paramètres généraux › Plug-ins, et aLogs installe lui-même chaque nouvelle version approuvée puis redémarre le plug-in, uniquement entre deux parties, jamais au milieu d'une (aussi avec aLogs réduit ou dans la zone de notification). Un avis indique quand c'est fait. C'est désactivé tant que vous ne cochez pas.
- **La carte en direct de Sanctum Helper dans un navigateur :** **Ouvrir la carte en direct** sur la page de Sanctum Helper affiche toute la carte du Sanctuaire avec vous dessus dans votre navigateur, à mettre sur un autre écran ; zoomez, déplacez-la, ajustez-la ou laissez-la vous suivre. Dans Sanctum Helper › Général, **Autres appareils de mon réseau** permet aussi à un téléphone ou une tablette du même réseau de l'ouvrir, avec une adresse privée à copier. Elle ne dessine rien tant qu'aucune page n'est ouverte.
- **aLogs apprend à connaître vos Aniimo pour le Holo-Battle Sim :** tant que l’écran des détails de l’entraînement d’une épreuve du Sim est ouvert, aLogs compare les portraits de l’équipe avec l’équipe que le jeu garde sur ce PC, et retient lequel de vos Aniimo est chacun d’eux. Quel Aniimo est lequel reste sur ce PC. Avec l’envoi aux classements activé, vos équipes du Sim partent vers votre compte AniiLogs sous forme d’espèces, pour **Importer depuis le jeu** dans le créateur d’équipes du site.
- **Copier le lien de ma partie :** activez-le dans Classements › Envoi (désactivé par défaut), et chaque fois qu’une de vos parties est dans les classements, son lien est placé dans le presse-papiers, prêt à être collé dans Discord. La notification de la partie indique **Lien copié**.

### Améliorations
- **Les coéquipiers sont reconnus par leur Profil :** quand vous ouvrez le Profil d'un autre joueur dans le jeu (depuis le chat, votre liste d'amis ou Dire bonjour), aLogs envoie à AniiLogs le nom et l'UID affichés, pour que sa place dans vos parties puisse aller à son compte. Seulement avec votre personnage lié ; rien n'est envoyé depuis des fichiers.
- **Les images de diagnostic de Sanctum Helper partent avec « Signaler un problème » :** avec **Enregistrer des captures quand la correspondance échoue** activé (Sanctum Helper › Détection › Dépannage), un signalement emporte les plus récentes. Une fois envoyé, elles sont supprimées et un ZIP est gardé dans le dossier d’aLogs aussi longtemps que vous le choisissez (7 à 90 jours, ou toujours).
- **…et depuis leur carte de joueur :** la carte qui s’ouvre quand vous saluez un joueur (ou cliquez dessus) compte aussi, plus besoin d’ouvrir son Profil. Seulement dans le monde ouvert, et jamais un UID dont la fin est coupée.
- **Prêt pour la mise à jour Saison 2 d'Aniimo (10 déc.) :** le compteur et les classements connaissent les boss nouveaux et modifiés, les semaines d'Interlink vont jusqu'au 18 janvier, et Sanctum Helper a les cartes des nouvelles dispositions de Sanctum.
- **Une astuce pour des cartes de Sanctum instantanées :** quand Paramètres › Paramètres d'affichage › Illumination globale précalculée est désactivée dans le jeu, la page de Sanctum Helper propose de l’activer. Le jeu indique alors quel Sanctum il charge, et Sanctum Helper affiche sa carte aussitôt au lieu d’attendre de reconnaître votre mini-carte.
- **Sanctum Helper distingue plus sûrement les Sanctums qui se ressemblent :** quand deux agencements se ressemblent sur votre mini-carte, il compare les endroits où leurs cartes diffèrent, et attend au lieu de deviner tant que deux correspondent encore à ce que vous avez exploré.
- **Signaler un problème envoie les lignes où le jeu charge ses zones,** tirées de son propre journal, pour vérifier un Sanctum mal identifié par rapport à ce que le jeu a chargé.
- **Vos commandes reviennent dès qu’aLogs a capturé l’écran :** en Chasse aux œufs, au Nexus et au Simulateur de holo-combat, aLogs garde vos commandes seulement jusqu’à ce que l’écran soit lu et ses captures conservées ; l’envoi se fait en arrière-plan. Sur l’écran de rang de la Chasse aux œufs, elles reviennent au bout de 15 s au plus, et l’écran est quand même lu et envoyé.
- **Tout ce qu’affiche aLogs est désormais dans votre langue,** y compris les messages du serveur AniiLogs (connexion, photos de profil, Signaler un problème, la ligne des classements sur le Tableau de bord), les étiquettes de carte, la boussole et les noms de touches de Sanctum Helper, les descriptions des modules et la fenêtre de langue du programme d’installation.
- **À jour avec la mise à jour du jeu du 11 déc. (build 4168523) :** les boss renommés (Alpha Thunderstorm Turbo, Alpha Jartillary) et les nouveaux noms ajoutés par le jeu sont connus dans les 13 langues, donc le compteur et les classements les affichent comme le jeu.
- **Les plug-ins ne tournent que quand il le faut :** chaque plug-in indique quand il tourne : avec le jeu, seulement tant que sa page est ouverte dans aLogs, ou tout le temps. Un plug-in que vous n’utilisez pas ne coûte rien à votre PC.

### Corrections
- **Simulateur de holo-combat : le type affiché est celui avec lequel vous finissez :** aLogs lit votre Alpha sur l'écran de victoire, et chaque Alpha correspond à un seul type d'entraînement. Il se fiait à votre premier noyau, et une partie pouvait donc afficher le mauvais type.
- **Simulateur de holo-combat : tous les gizmos sont lus à la fin :** aLogs fait défiler toute la liste des gizmos sur l'écran de résultat au lieu de s'arrêter après une ou deux secondes ; ta partie est donc envoyée avec tous ses gizmos. Un noyau amélioré au niveau final compte en entier.
- **Simulateur de holo-combat : c'est toi qui réponds à l'alerte d'échange à la sortie :** quand le jeu demande si tu veux partir sans échanger tes objets, aLogs te rend les commandes jusqu'à ta réponse, au lieu de les garder 8 secondes.
- **Le navigateur de dispositions de Sanctum Helper affiche chaque disposition jeu fermé :** sans Aniimo lancé, il affichait une image cassée pour chacune.
- **Serveur Europe : Sanctum Helper voit vos parties de Chasse aux œufs.** Le serveur Europe nomme ses serveurs de jeu autrement que les serveurs Amériques et Asie-Pacifique, si bien qu’aLogs ne savait jamais que vous étiez en partie là-bas.
- **Lier le personnage fonctionne même si aLogs a démarré avant votre connexion,** et l'appli indique quand votre Profil est en cours de lecture.
- **Les parties de Chasse aux œufs renvoient leurs clips :** depuis la mise à jour du jeu du 11 déc., certains compteurs n'envoyaient aucun clip avec une partie.
- **Simulateur : ouvrir un coffre de récompense près de la porte de sortie ne bloque plus vos commandes pendant 8 secondes.**
- **Simulateur : l'écran Gizmo lit de nouveau chaque gizmo depuis la Saison 2** (il n'en lisait qu'une partie).
- **Simulateur : votre manette n'atteint plus le jeu pendant qu'aLogs lit l'écran Gizmo.**
- **Les parties du Nexus ont de nouveau leur image de Composition** (l’écran Composition a un nouveau titre depuis la Saison 2).
- **Simulateur : une partie n'est plus envoyée sans aucun gizmo lu** quand le titre de l'écran Gizmo est mal lu un instant, et l'avis « Lecture des gizmos » ne s'affiche plus une fois vos commandes rendues.
- **Le bouton sur le jeu affiche votre touche de manette dès que vous jouez à la manette :** il suit ce que vous avez utilisé en dernier, manette ou clavier et souris, même quand le jeu masque ses icônes, et s’il n’y a qu’une touche de manette, il l’affiche toujours. Il restait vide.
- **Chasse aux œufs : les parties et classements depuis le 10 décembre comptent pour la Saison 2 :** aLogs les rangeait encore en Saison 1.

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
