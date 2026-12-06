---
description: "Un plan de sécurité qu’on peut tenir. Pourquoi Sioul demande des verrous solides, pour que les courriers puissent revenir au courriel, en sécurité ; comment séparer entrer et revenir, en trois couches indépendantes (ce que vous savez, votre coffre avec des clés de sécurité, un kit de secours sur papier en deux endroits) ; où se place chaque partie de Sioul dans ce plan ; que faire, dans l’ordre, quand une clé de sécurité est perdue, le mot de passe maître oublié ou tous les appareils perdus ; et les habitudes qui le font tenir."
---

# Un plan de sécurité qu’on peut tenir {#security-plan}

## En bref {#in-short}

Sioul chiffre les courriels, fonctionne avec des clés de sécurité et ouvre votre gestionnaire de mots de passe pour une seule raison : que les courriers des banques, des assurances et des administrations puissent revenir dans votre boîte, en sécurité, au lieu d’être dispersés sur un portail par organisme ([pourquoi](privacy-security.md#why-sioul-encrypts-mail)). Des verrous solides apportent leur propre peur : celle de s’enfermer dehors.

Cette page est un plan contre cette peur, fait pour une personne fatiguée. Vous apprenez un seul mot de passe. Tout le reste est écrit une fois, gardé en deux endroits, et laissé tranquille jusqu’au jour où vous en avez besoin. Le plan sépare **entrer**, ce que vous faites chaque jour, de **revenir**, ce que vous ne ferez peut-être jamais, pour que perdre une chose ne vous coûte jamais tout.

## Pourquoi des verrous solides {#why-strong-locks}

Le courriel n’a pas été conçu pour être privé, et les organismes ont répondu en construisant chacun leur « messagerie sécurisée » : chacune avec son identifiant et son code, chacune un dépôt des données de millions de personnes, et plusieurs ont été piratées depuis 2020 ([le relevé, chaque fuite avec son communiqué](privacy-security.md#why-sioul-encrypts-mail)). Un courrier chiffré pour une clé que vous détenez peut dormir sur n’importe quel serveur sans être lisible, et alors il peut revenir dans votre propre boîte. Pour cela, vos clés et vos identifiants ont besoin de verrous assez solides pour s’y fier, et d’un chemin de retour qui ne dépende pas de la chance.

## Entrer n’est pas revenir {#getting-in-is-not-getting-back}

Le piège habituel est un cercle. Vos clés de sécurité ouvrent votre gestionnaire de mots de passe, et le gestionnaire garde les codes PIN de vos clés. Le mot de passe de votre messagerie est dans le gestionnaire, et le gestionnaire envoie ses codes à votre messagerie. Chaque verrou est solide, et une clé perdue ou un mot de passe oublié ferme tout le cercle d’un coup.

Pour sortir du cercle, chaque compte important reçoit un chemin de retour qui ne demande aucun autre compte et aucune clé de sécurité : un code ou une phrase sur papier. Les verrous de chaque jour restent solides ; le chemin de retour les contourne, simplement.

## Trois couches {#three-layers}

**1. Ce que vous savez.** Un mot de passe, celui de votre gestionnaire de mots de passe, appris par cœur. Un second si vous partagez entre vos appareils : la phrase de passe du partage de Sioul. Rien d’autre n’a besoin de vivre dans votre mémoire.

**2. Votre coffre et vos clés de sécurité.** Le gestionnaire de mots de passe garde tous les autres mots de passe, et les codes PIN de vos clés de sécurité. Deux clés de sécurité, enregistrées sur chaque compte qui les accepte, sont votre seconde étape de chaque jour : une clé de sécurité ne répond qu’au site pour lequel elle a été enregistrée, si bien qu’une fausse page ne peut pas la tromper. L’une reste sur votre trousseau de clés, l’autre à la maison.

**3. Un kit de secours, sur papier.** Les codes et les phrases qui font revenir chaque compte sans les deux autres couches. Il est imprimé ou écrit à la main, gardé en deux exemplaires en deux endroits (l’un hors de chez vous, ou dans une boîte qui résiste au feu), et il s’ouvre sans aucun compte, aucun appareil et aucune clé. Une copie sur une clé USB convient aussi, si elle est chiffrée avec un mot de passe que votre gestionnaire ne garde pas.

Ce que contient le kit :

| Pour | Ce qu’on y écrit |
|---|---|
| Votre gestionnaire de mots de passe | l’adresse de son compte et son serveur ; son code de récupération de la connexion en deux étapes |
| Votre messagerie | son adresse ; les codes de secours de sa connexion en deux étapes ; sa phrase de récupération ou son fichier de récupération, si votre fournisseur en propose |
| Chaque clé de sécurité | un nom que vous avez écrit dessus ; son code PIN FIDO2 ; son code PIN OpenPGP, son code PIN administrateur et son code de réinitialisation |
| Sioul, sur chaque ordinateur | le code de récupération de ce que Sioul y garde ([plus bas](#the-sealed-store-on-a-computer)) |
| Le partage de Sioul | sa phrase de passe |
| Vos courriels chiffrés | où se trouve la copie hors ligne de votre clé OpenPGP, et la phrase de passe qui l’ouvre ; le certificat de révocation de la clé |
| Votre mot de passe maître | à vous de choisir : voir [Les habitudes](#habits) |

## Où se placent les parties de Sioul {#where-sioul-s-parts-sit}

### Le coffre scellé d’un ordinateur {#the-sealed-store-on-a-computer}

Sur un ordinateur, ce que Sioul garde est scellé sur le disque avec une clé que garde le trousseau de votre système, et votre session l’ouvre ([Vos données restent à vous](privacy-security.md#what-stays-on-your-computer)). Le trousseau appartient à la couche 1 : le mot de passe de votre session l’ouvre. Si le trousseau perd un jour cette clé (un système réinstallé, un trousseau remis à zéro), un **moyen de retour** ouvre de nouveau ce que Sioul garde. Dans **Paramètres ▸ Appareils**, sur la carte de cet appareil, sous ses **Détails**, la carte **Ce que Sioul garde ici** vous permet d’en garder trois, chacun facultatif :

- **Une phrase de passe**, d’au moins 12 caractères, celle de votre partage si vous voulez. Elle reste la phrase de passe du jour où vous l’avez gardée, même si celle du partage change ensuite.
- **Un code de récupération**, 52 lettres et chiffres en groupes de quatre, montré une seule fois. Il va dans le kit. Un nouveau code remplace le précédent : écrivez le nouveau dans le kit, et barrez l’ancien.
- **Votre clé de sécurité**, avec son code PIN : chaque clé de sécurité que Sioul connaît sur cet ordinateur et qui sait déchiffrer. Une clé réinitialisée, ou qui a reçu une nouvelle clé de chiffrement, ne l’ouvre plus, et la carte le dit.

Qui détient le disque de l’ordinateur et l’un de ces moyens de retour peut ouvrir ce que Sioul y garde : c’est pourquoi le kit reste loin de l’ordinateur.

Sans aucun moyen de retour, Sioul peut encore **Repartir de vos serveurs et de vos autres appareils** : vos courriels, vos agendas et vos contacts reviennent de leurs serveurs, et ce que votre partage transporte revient de vos autres appareils. Ce qui était scellé est mis de côté entier, jamais effacé, pour qu’un moyen de retour retrouvé plus tard l’ouvre encore.

Sur les téléphones et les tablettes, Sioul ne scelle ses fichiers que si vous le choisissez ([Sur un téléphone](privacy-security.md#on-a-phone)). Un moyen de retour peut être gardé sur la carte d’un téléphone scellé, mais un téléphone ne le demande pas encore à son démarrage : si Android perdait un jour la clé (les données de l’application déplacées sur un autre téléphone, qui n’emporte jamais les clés d’Android), ce qui y était scellé resterait fermé. La carte Ce que Sioul garde ici (Paramètres ▸ Appareils, la carte de ce téléphone, sous ses Détails) le dit alors et propose **Repartir de vos serveurs et de vos autres appareils** : ce qui était scellé est mis de côté, jamais effacé, Sioul s’ouvre de nouveau à vide, et vos courriels, agendas, contacts et ce que porte votre partage reviennent une fois que le téléphone rejoint de nouveau votre partage avec sa phrase de passe.

### La phrase de passe du partage {#the-sharing-s-passphrase}

Ce qui voyage entre vos appareils est scellé avec une clé tirée de la phrase de passe de votre partage ([Partager entre vos appareils](sharing.md#what-it-protects-and-what-it-cannot-hide)). Elle n’est gardée nulle part ni envoyée nulle part : personne ne peut la retrouver pour vous. Perdue, elle coûte un nouveau dossier de partage, jamais vos données : chaque appareil garde sa propre copie. Elle a sa place dans le kit parce que, le jour où tous vos appareils ont disparu, c’est elle qui permet à un nouveau de rejoindre le dossier des autres.

Le dossier de partage fait passer les changements entre vos appareils ; à lui seul, ce n’est pas une sauvegarde ([Entre vos appareils](without-sioul.md#between-your-devices)). Gardez au moins un appareil, ou une sauvegarde des dossiers de Sioul d’un ordinateur.

### Votre gestionnaire de mots de passe dans Sioul {#your-password-manager-in-sioul}

Sioul ouvre votre coffre Bitwarden lui-même, en lecture seule, et ne garde jamais votre mot de passe maître ([Votre gestionnaire de mots de passe](accounts.md#your-password-manager)). Sur un ordinateur, le coffre s’ouvre avec votre clé de sécurité comme seconde étape, ou avec la clé seule quand Bitwarden la connaît comme clé d’accès utilisée pour le chiffrement ; sur un téléphone, avec le mot de passe maître et un code. Chaque appareil garde les mots de passe de vos comptes dans son propre trousseau : un coffre verrouillé ou oublié n’empêche jamais vos courriels d’arriver sur un appareil déjà installé.

### Les clés de sécurité {#security-keys}

Une clé de sécurité FIDO2 sert à trois choses dans Sioul :

- **Les sites** : un site qui la demande la reçoit, son code PIN demandé dans la fenêtre de Sioul ([Les clés de sécurité](sites.md#security-keys)).
- **Votre coffre** : comme seconde étape de Bitwarden, ou comme clé d’accès (plus haut).
- **Les courriels chiffrés** : la partie OpenPGP de la clé signe et ouvre vos courriels, et ses clés privées ne la quittent jamais ([Clé de sécurité](accounts.md#security-key)).

FIDO2 et OpenPGP sont des parties distinctes de la clé, chacune avec son propre code PIN. Sioul ne fait qu’utiliser la clé : il ne demande jamais le code PIN administrateur, ne change ni ne débloque jamais un code PIN, et ne charge ni ne crée jamais de clés dessus.

### Les courriels chiffrés et leur clé {#encrypted-mail-and-its-key}

Une clé OpenPGP est la seule chose de ce plan qu’on ne peut pas refaire : les courriels chiffrés pour une clé perdue restent fermés. Sioul ne partage jamais vos propres clés secrètes entre vos appareils ([Chiffrement](accounts.md#encryption)). La clé qui compte se crée donc de préférence hors de la clé de sécurité, avec GnuPG, copiée une fois dans un endroit hors ligne, puis chargée sur vos clés de sécurité ou apportée dans Sioul avec **Importer une clé…**. Une clé créée sur la clé de sécurité elle-même ne peut pas être copiée, et une clé créée dans Sioul ne peut pas encore vous être remise en copie pour le kit (pas encore fait). Pour une clé créée dans Sioul, **Enregistrer le certificat de révocation** donne le papier qui dit, si elle est un jour perdue ou volée, qu’il ne faut plus l’utiliser.

### Les données de santé {#health-data}

Pour un professionnel de santé, le plan ajoute un hébergeur : en France, qui garde les données de vos patients sur ses serveurs doit être certifié pour cela, et les sceller ne change rien à cette règle. [Données de santé et hébergeur certifié](health-data.md) dit comment en choisir un et comment y diriger chaque serveur qu’utilise Sioul. Votre kit de secours couvre alors aussi le compte de cet hébergeur : son adresse, les codes de secours de sa connexion en deux étapes.

## Quand quelque chose est perdu {#when-something-is-lost}

Lisez ceci une fois, un jour calme. Le mauvais jour, suivez-le dans l’ordre, et ne faites rien d’autre avant.

### Une clé de sécurité perdue {#a-security-key-lost}

1. **Rien ne presse.** Votre autre clé ouvre tout, puisque les deux étaient enregistrées. Qui trouve la clé perdue a besoin de son code PIN : la partie FIDO2 d’une YubiKey se verrouille après huit codes PIN faux d’affilée, et le code PIN d’une carte OpenPGP, par défaut, après trois.
2. **Retirez la clé perdue de chaque compte** où elle était enregistrée : votre gestionnaire de mots de passe, votre messagerie, vos sites. La liste de votre kit dit où.
3. **Vos courriels chiffrés.** Si votre clé OpenPGP a été créée à l’extérieur et chargée sur vos deux clés de sécurité, rien n’est perdu. Si la clé perdue en tenait la seule copie, les courriels chiffrés pour elle ne s’ouvrent plus : créez une nouvelle clé et révoquez l’ancienne avec son certificat de révocation (avec GnuPG : Sioul ne sait pas encore révoquer une clé).
4. **Avec une seule clé, maintenant perdue** : ouvrez votre gestionnaire de mots de passe avec son code de récupération, pris dans le kit. Bitwarden désactive alors toutes les secondes étapes du compte et crée un nouveau code de récupération : choisissez tout de suite une nouvelle clé de sécurité comme seconde étape, et écrivez le nouveau code dans le kit.
5. **Achetez une remplaçante**, enregistrez-la partout, et écrivez ses codes PIN dans le coffre et dans le kit.

Ce que Sioul garde sur un ordinateur n’est pas touché : le trousseau l’ouvre toujours. Le moyen de retour d’une clé de sécurité demande cette clé et son code PIN : la clé partie, votre code de récupération reste le moyen de retour.

### Le mot de passe maître oublié {#the-master-password-forgotten}

1. **Rien ne s’arrête tout de suite.** Chaque appareil garde les mots de passe de vos comptes dans son propre trousseau : vos courriels continuent d’arriver, et Sioul n’a besoin du coffre que pour remplir un site ou prendre le mot de passe d’un nouveau compte.
2. **Cherchez une entrée qui ne demande pas le mot de passe maître.** Bitwarden ne peut ni le retrouver ni le réinitialiser, et le dit. Il reste : un appareil où votre coffre est encore ouvert ; une clé de sécurité que Bitwarden connaît comme clé d’accès utilisée pour le chiffrement (elle ouvre aussi le coffre dans Sioul sur un ordinateur) ; l’accès d’urgence, si vous l’avez préparé avec une personne de confiance ; l’indice que vous avez choisi.
3. **Exportez votre coffre** depuis l’endroit où il s’ouvre encore, avant toute autre chose.
4. **Si rien ne l’ouvre**, il faut supprimer le compte et le refaire : vos mots de passe reviennent alors un service après l’autre, par le lien « mot de passe oublié » de chacun, qui écrit à votre messagerie. C’est pourquoi votre messagerie a son propre chemin de retour dans le kit.

### Tous les appareils perdus {#every-device-lost}

Un incendie, un vol, un déménagement qui tourne mal : vos ordinateurs et vos téléphones ont disparu, vos clés de sécurité et votre kit restent.

1. **Votre gestionnaire de mots de passe**, sur un nouvel appareil : son mot de passe maître, puis une clé de sécurité, ou le code de récupération du kit. Sans seconde étape sur le compte, Bitwarden envoie un code à votre messagerie quand vous vous connectez depuis un appareil inconnu : dans ce cas, rejoignez d’abord votre messagerie (étape 2).
2. **Votre messagerie** : son mot de passe pris dans le coffre, ou son propre chemin de retour pris dans le kit.
3. **Installez Sioul** et rejoignez votre partage avec sa phrase de passe ([La mise en place](sharing.md#setting-it-up)). Ce que le partage transporte revient du dossier ; vos courriels, vos agendas et vos contacts reviennent de leurs serveurs ; chaque compte demande son mot de passe une fois, que votre coffre donne.
4. **Une sauvegarde des dossiers de Sioul d’un ordinateur**, si vous en avez gardé une : remettez-la en place. Scellée, elle ne s’ouvre qu’avec un moyen de retour : le trousseau du nouvel ordinateur n’a aucune clé pour elle, Sioul en demande donc un, et le code de récupération du kit l’ouvre.
5. **Les courriels chiffrés** : branchez votre clé de sécurité et choisissez **Utiliser une clé de sécurité** dans Comptes. Une clé qui ne vivait que sur un ordinateur perdu est partie avec lui, sauf si sa copie hors ligne est dans le kit.
6. **Votre téléphone** : installez Sioul et rejoignez le partage de la même façon.

### Un trousseau perdu sur un ordinateur {#a-keyring-lost}

Un système réinstallé ou un trousseau remis à zéro perd la clé qui ouvre ce que Sioul y garde. Sioul le dit avant que sa fenêtre s’ouvre, et propose vos moyens de retour : la phrase de passe gardée, le code de récupération, votre clé de sécurité avec son code PIN. Sans aucun, **Repartir de vos serveurs et de vos autres appareils** met les fichiers scellés de côté et repart. Votre clé OpenPGP créée dans Sioul sur cet ordinateur revient avec un moyen de retour : Sioul garde une copie de sa phrase de passe à côté de la clé, scellée avec tout le reste, si bien que le moyen de retour l’ouvre aussi. Avec **Repartir**, elle est perdue, puisque la clé elle-même est parmi les fichiers mis de côté.

## Les habitudes qui le font tenir {#habits}

- **Enregistrez deux clés de sécurité partout.** Une clé perdue devient alors une course à faire, pas un enfermement.
- **Donnez à chaque clé de sécurité ses propres codes PIN.** La partie OpenPGP d’une YubiKey arrive avec le code PIN 123456 et le code PIN administrateur 12345678, que Yubico dit de changer : les valeurs par défaut sont publiques.
- **Gardez les codes de récupération hors du coffre.** Un coffre ne peut pas garder sa propre clé : Bitwarden demande de garder son code de récupération à l’extérieur, et suggère une copie imprimée.
- **Gardez le kit en deux endroits.** Un incendie, une inondation ou un cambriolage prend un endroit, rarement deux.
- **Mettez le kit à jour quand un code change.** Le code de récupération de Bitwarden change après chaque usage, et un nouveau code de récupération dans Sioul remplace le précédent. Un code périmé est pire qu’aucun, parce qu’on s’y fie.
- **Gardez le chemin de retour de votre messagerie hors de ses propres services.** Un fournisseur dont vous ne pouvez plus ouvrir le cloud une fois enfermé dehors est le mauvais endroit pour sa phrase de récupération ; Proton le dit de la sienne.
- **Créez la clé OpenPGP qui compte hors de la clé de sécurité**, et gardez-en la copie hors ligne, comme le fait le guide de Yubico avant d’importer une clé. Une clé créée sur la carte ne peut pas être copiée.
- **Gardez une sauvegarde des dossiers de Sioul d’un ordinateur.** Scellée, elle ne craint rien sur n’importe quel disque ou cloud ; le dossier de partage n’est pas une sauvegarde.
- **Activez le chiffrement du disque de votre système, et verrouillez votre session quand vous vous éloignez.** Ce que Sioul garde s’ouvre avec votre session ; rien dans Sioul ne verrouille au-delà ([Vos données restent à vous](privacy-security.md#what-stays-on-your-computer)).
- **Relisez le kit une fois par an**, un jour calme. Vérifiez que chaque code est encore le bon là où le service le montre (Bitwarden montre son code de récupération dans ses réglages). Un plan jamais relu s’éloigne de vos comptes.
- **Que le mot de passe maître reste la seule chose que vous apprenez.** Tous les autres secrets sont écrits quelque part ; le plan tient parce qu’il demande si peu à la mémoire.

**Votre mot de passe maître et le kit.** Si vous craignez de l’oublier (une maladie, une longue pause), écrivez-le dans un seul exemplaire du kit, celui de l’endroit en lequel vous avez le plus confiance. Qui trouve cet exemplaire tient votre coffre : l’autre exemplaire reste donc sans lui.

## Pas encore fait {#not-built-yet}

- **Une copie d’une clé OpenPGP créée dans Sioul**, pour le kit. D’ici là, créez la clé qui compte avec GnuPG et importez-la.
- **Révoquer une clé OpenPGP** depuis Sioul : GnuPG le fait.
- **Un moyen de retour utilisé au démarrage d’un téléphone ou d’une tablette** : on peut l’y garder, mais l’écran qui le demande ne tourne que sur les ordinateurs.
- **La clé racine gardée dans le dossier de partage lui-même**, comme moyen de retour de plus.
- **Votre clé de sécurité pour votre coffre sur Android** : le coffre s’y ouvre avec le mot de passe maître et un code.
- **Un kit rassemblé par Sioul** : vous l’écrivez vous-même, à partir de cette page.
- **Une partie de ceci n’est pas encore essayée sur du vrai matériel** : les clés de sécurité dans les sites et pour votre coffre Bitwarden ([Ce que Sioul ne peut pas protéger](privacy-security.md#what-sioul-cannot-protect)).

## Pourquoi cela fonctionne ainsi {#why-it-works-this-way}

Un verrou qui ne marche que tant qu’on se souvient de tout lâche justement quand on est malade, épuisé ou en deuil. Le W3C nomme les mots de passe à retenir et les codes à recopier comme des obstacles pour les personnes dont la mémoire ou les fonctions exécutives sont atteintes, et les gestionnaires de mots de passe comme un remède (WCAG 2.2, critère 3.3.8). Ce plan demande donc à votre mémoire un seul mot de passe, met le reste dans un coffre pour chaque jour, et sur papier pour le jour où le coffre lui-même est hors d’atteinte. Le papier ne tombe pas en panne comme les appareils : il ne demande ni batterie, ni compte, ni clé, et un incendie en un endroit laisse l’autre exemplaire.

Séparer entrer et revenir permet à chacun d’être aussi solide qu’il doit l’être. Les verrous de chaque jour peuvent être stricts, une clé de sécurité qu’aucune fausse page ne trompe, parce que le chemin de retour ne passe pas par eux. Le chemin de retour peut être simple, un code sur papier, parce qu’il est gardé là où vous seul allez.

??? info "Sources"
    Lues le 3 décembre 2026.

    - Bitwarden, « Recovery codes » : ce que fait le code de récupération (il désactive toutes les méthodes de connexion en deux étapes, puis un nouveau est créé), où il se trouve, le conseil d’une copie imprimée, et le code envoyé à votre messagerie depuis un appareil inconnu sans seconde étape : <https://bitwarden.com/help/two-step-recovery-code/>.
    - Bitwarden, « Lost two-step login device » : <https://bitwarden.com/help/lost-two-step-device/>.
    - Bitwarden, « Forgot master password » : Bitwarden ne peut ni y accéder, ni le retrouver, ni le réinitialiser ; l’indice, l’accès d’urgence, un appareil connu ou une clé d’accès : <https://bitwarden.com/help/forgot-master-password/>.
    - Bitwarden, « Log in with passkeys » : une clé d’accès utilisée pour le chiffrement du coffre le déchiffre ; les clés d’accès contournent la connexion en deux étapes : <https://bitwarden.com/help/login-with-passkeys/>.
    - Proton, « How to use a recovery phrase » : douze mots qui réinitialisent le mot de passe et récupèrent les données du compte ; à ne pas garder dans les services de Proton : <https://proton.me/support/recovery-phrase>.
    - Yubico, manuel technique de la YubiKey, « FIDO specifics » : huit codes PIN faux de suite verrouillent l’application FIDO2 ; une réinitialisation détruit ses identifiants : <https://docs.yubico.com/hardware/yubikey/yk-tech-manual/yk5-apps-fido.html>.
    - Guide de Yubico Authenticator, « Factory reset » : réinitialiser une application laisse les autres intactes ; ce qu’enlève une réinitialisation FIDO2 : <https://docs.yubico.com/software/yubikey/tools/authenticator/auth-guide/reset.html>.
    - Yubico, « What is PGP? » et la page OpenPGP du manuel technique : le code PIN 123456 et le code PIN administrateur 12345678 par défaut, à changer : <https://developers.yubico.com/PGP/>, <https://docs.yubico.com/hardware/yubikey/yk-tech-manual/yk5-apps-openpgp.html>.
    - Yubico, les commandes OpenPGP de ykman : le code de réinitialisation ou le code PIN administrateur débloque le code PIN ; une réinitialisation efface toutes les données OpenPGP : <https://docs.yubico.com/software/yubikey/tools/ykman/OpenPGP_Commands.html>.
    - Yubico, « Importing keys » : une sauvegarde de la clé, gardée hors ligne, avant qu’elle aille sur la carte : <https://developers.yubico.com/PGP/Importing_keys.html>.
    - GnuPG, « The GnuPG Smartcard HOWTO » : trois codes PIN faux d’affilée bloquent le code PIN d’une carte OpenPGP : <https://www.gnupg.org/howtos/card-howto/en/ch03s02.html>.
    - W3C, WCAG 2.2, critère de succès 3.3.8 : <https://www.w3.org/TR/WCAG22/#accessible-authentication-minimum>.
    - Les fuites des dépôts des organismes et les conseils de l’ANSSI, de la CNIL et du NIST, chacun avec sa source : [Pourquoi Sioul chiffre les courriels](privacy-security.md#why-sioul-encrypts-mail).
