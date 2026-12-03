---
description: Données de santé et hébergeur certifié. Pour un professionnel de santé, un rendez-vous, une fiche ou une note qui nomme un patient est une donnée de santé, et en France celui qui la garde sur ses serveurs pour vous doit être certifié HDS, même quand Sioul la scelle d’abord. Sioul n’héberge rien et ne peut pas être certifié lui-même, puisqu’une certification appartient à un hébergeur. Comment choisir un hébergeur Nextcloud dont le certificat le couvre, comment régler Sioul pour que tout ce qu’il envoie hors de vos appareils y aille, et ce qui reste à votre charge.
---

# Données de santé et hébergeur certifié {#health-data}

## En bref {#in-short}

Pour un professionnel de santé, un rendez-vous, une fiche de contact, un message ou une note qui nomme un patient est une donnée de santé. En France, celui qui la garde sur ses serveurs pour vous doit être certifié pour héberger des données de santé (la certification HDS, « hébergeur de données de santé »), et la sceller d’abord n’y change rien ([La règle, en France](#the-rule-in-france)).

Sioul est un programme sur vos appareils : il n’héberge rien, et rien ne va à son développeur. Une certification appartient à un hébergeur, jamais à un programme : Sioul n’est pas certifié et ne peut pas l’être. Ce que Sioul peut faire, c’est envoyer tout ce qu’il garde hors de vos appareils à un seul endroit, que vous choisissez. Deux endroits sont ouverts aux données de vos patients :

- **Un hébergeur certifié.** Un Nextcloud chez un hébergeur dont le certificat le couvre garde vos agendas et vos contacts, le dossier entre vos appareils et vos notes : tout ce que Sioul envoie hors de vos appareils, au même endroit ([Choisir un hébergeur Nextcloud](#choosing-a-nextcloud-host), [Y régler Sioul](#setting-sioul-up-with-it)).
- **Personne d’autre.** Vos propres appareils, et un serveur que vous possédez et faites tourner vous-même ([Sans hébergeur](#without-a-host)).

La France est l’exemple de cette page. Là où vous exercez, vérifiez la loi.

## Ce qui est une donnée de santé {#what-counts}

Un rendez-vous, un contact ou un message qui nomme un patient est une donnée de santé, où qu’il soit gardé ; le simple fait d’être le patient de quelqu’un l’est aussi. Le RGPD compte « la prestation de services de soins de santé » (art. 4, 15), et la CNIL et l’Ordre des médecins rappellent que « la simple connaissance d’une consultation d’un spécialiste peut donner une indication sur l’état de santé » (guide CNOM-CNIL, juin 2018, fiche 2). La Cour de justice juge que des données qui révèlent la santé par déduction sont des données de santé (*Lindenapotheke*, C-21/23, 4 octobre 2024).

Dans Sioul, pour un cabinet, ce sont donc : l’agenda qui tient vos rendez-vous, le carnet d’adresses qui tient les fiches de vos patients, les SMS et les appels que votre téléphone reçoit d’eux, les dossiers de vos clients, et toute note ou tout courrier qui nomme l’un d’eux.

Les personnes que vous soignez ne sont pas votre foyer : pour leurs données, vous êtes ce que la loi appelle le responsable de traitement, avec ses obligations (un registre de ce que vous gardez, l’information des personnes, leurs droits, la sécurité). Là où vous exercez, vérifiez la loi.

## La règle, en France {#the-rule-in-france}

- **Qui héberge doit être certifié.** « Toute personne qui héberge des données de santé à caractère personnel recueillies à l’occasion d’activités de prévention, de diagnostic, de soins ou de suivi social et médico-social, pour le compte de personnes physiques ou morales à l’origine de la production ou du recueil de ces données ou pour le compte du patient lui-même réalise cet hébergement dans les conditions prévues au présent article » (code de la santé publique, art. L. 1111-8, I) ; cet hébergeur « est titulaire d’un certificat de conformité » (II).
- **Le vérifier vous revient.** Le professionnel qui confie cet hébergement à un tiers « s’assure que celui-ci est titulaire du certificat de conformité » (art. R. 1111-8-8, II).
- **Héberger, c’est l’une de six activités**, faites pour votre compte (art. R. 1111-9) : les sites physiques, le matériel, l’infrastructure virtuelle, la plateforme qui fait tourner les applications, l’administration et l’exploitation du système qui contient les données, et leur sauvegarde, archivage compris. Un hébergeur est certifié pour les activités qu’il exerce : un Nextcloud géré pour vous demande les dernières sur son certificat, pas seulement le centre de données.
- **Un contrat.** « La prestation d’hébergement de données de santé à caractère personnel fait l’objet d’un contrat » (art. L. 1111-8, I).
- **Sceller n’y change rien.** « Le chiffrement n’a pas d’impact sur l’obligation de certification. La nature de la donnée de santé à caractère personnel n’est pas modifiée » (Agence du numérique en santé, FAQ mise à jour le 21 avril 2026). Le scellement de Sioul protège vos patients d’une fuite ; il ne rend pas légal un hébergeur non certifié ([Ce que le scellement fait encore](#what-sealing-still-does)).

<!-- hds-v2 -->

Là où vous exercez, vérifiez la loi.

## Choisir un hébergeur Nextcloud {#choosing-a-nextcloud-host}

<!-- hosts -->

## Y régler Sioul {#setting-sioul-up-with-it}

Le but : chaque endroit où Sioul envoie quelque chose hors de vos appareils est ce seul Nextcloud certifié. Nextcloud est le seul serveur que Sioul atteint pour tout cela, et c’est pourquoi c’est l’hébergeur à chercher.

1. **Vos agendas et vos contacts.** **Comptes ▸ Ajouter un compte ▸ Ajouter des contacts et agendas** : l’adresse de votre Nextcloud, votre identifiant, son mot de passe ou un mot de passe d’application créé là-bas ([Comptes](accounts.md#add-an-account)). Puis Agenda ⚙ ▸ **Les nouveaux événements vont dans** son agenda, et Contacts ⚙ ▸ **Les nouveaux contacts vont dans** son carnet d’adresses ([Les réglages de l’agenda](agenda.md#the-agenda-settings), [Les réglages des contacts](contacts.md#the-contacts-settings)). Un agenda qui tient des rendez-vous va sur ce compte, et nulle part ailleurs.
2. **Ce qui nomme déjà un patient ailleurs** y déménage : un événement avec **Agenda** dans son éditeur ([Les réglages de l’agenda](agenda.md#the-agenda-settings)), des contacts avec **Fusionner avec…** ou **Supprimer…** dans Contacts ⚙ ▸ **Carnets d’adresses** ([Les carnets d’adresses](contacts.md#address-books)). Vérifiez sur le nouveau serveur, puis supprimez l’ancien agenda : Sioul en garde d’abord une copie ([Vos agendas sur leurs serveurs](agenda.md#agendas-on-their-servers)). La corbeille de l’ancien serveur peut le garder un temps : videz-la là-bas.
3. **Le dossier entre vos appareils.** **Paramètres ▸ Partage ▸ Entre vos appareils** : **Sioul le tient à jour avec votre Nextcloud**, ce compte, un dossier là-bas (`Documents/Sioul`), et votre phrase secrète ([La mise en place](sharing.md#setting-it-up)). Un nouvel appareil rejoint les autres par **Rejoindre vos autres appareils ▸ Se connecter à un autre Nextcloud** ([Un nouvel appareil](sharing.md#a-new-device-through-your-nextclouds-sign-in)). Chaque partie arrive alors chez cet hébergeur seul, scellée : les dossiers de vos clients, les SMS et les appels que votre téléphone partage, vos brouillons et vos factures. **Aucune autre application de synchronisation** (Dropbox, Google Drive, OneDrive, un autre Nextcloud) ne doit transporter le dossier de Sioul, ni votre dossier de notes.
4. **Notes, papiers et courriers.** **Paramètres ▸ Partage ▸ Notes, papiers et courriers sur votre serveur**, **Votre serveur** : le même Nextcloud ([En fichiers ordinaires sur votre serveur](sharing.md#plain-files-on-your-server)). En fichiers ordinaires, l’hébergeur les garde lisibles, comme il est certifié pour le faire ; scellés, seuls vos appareils les lisent. Dans les deux cas, gardez les mots d’un patient dans le dossier de ce client, et vos notes pour vous seul.
5. **Le courriel.** Votre fournisseur de courriel garde chaque message sur ses serveurs : une boîte qui tient des messages nommant des patients, c’est aussi un hébergement. Choisissez un hébergeur de courriel certifié pour cela, ou gardez vos patients hors du courriel ordinaire. Pour écrire à un patient par un courriel ordinaire, chiffrez-le et envoyez le secret à part, par un autre canal (CNIL, référentiel des cabinets, §10 ; [Les courriels chiffrés](privacy-security.md#encrypted-mail)). La messagerie sécurisée de santé (MSSanté en France) passe par un logiciel fait pour elle, pas par Sioul.
6. **Les sauvegardes.** Une sauvegarde chez un prestataire est un hébergement ; une sauvegarde sur un disque que vous gardez ne l’est pas. Les sauvegardes de votre hébergeur certifié ne comptent que si son certificat les couvre.
7. **Les agents d’IA.** Ce qu’un agent lit va à l’entreprise qui fait tourner son modèle, qui ne prend aucune part aux soins : dans **Paramètres ▸ Agents d’IA**, fermez **Ce qui n’est dans aucun projet** (votre agenda, vos contacts, vos papiers, et les messages et appels de votre téléphone, entre autres), et laissez fermés les projets qui touchent des patients ([Choisir ce qu’un agent voit](ai-agent.md#choosing-what-an-agent-sees)). Qu’un agent soit une divulgation, c’est la lecture que fait Sioul du secret (CSP, art. L. 1110-4), pas une décision de justice.
8. **Votre téléphone.** Sioul sur Android atteint lui-même le même Nextcloud. Une autre application qui lit les mêmes agendas et contacts sur votre téléphone (DAVx⁵, l’agenda du téléphone) en garde une copie sur votre propre appareil : aucun hébergeur, mais ses notifications et ses widgets peuvent montrer le nom d’un patient sur un écran verrouillé. La CNIL demande de limiter ce qu’un téléphone ou une tablette garde de données de santé, et de le protéger comme vos autres appareils.

Chaque étape est à vous de la vérifier. Sioul ne sait pas si un hébergeur est certifié.

## Ce qu’un hébergeur certifié ne change pas {#what-it-does-not-change}

- **Vous restez responsable de traitement.** L’hébergeur garde les données pour vous ; vos obligations restent les vôtres : le registre de ce que vous gardez, l’information de vos patients, leurs droits, la sécurité de vos propres appareils. La CNIL attend d’un cabinet un secret pour déverrouiller téléphones et tablettes, une session qui se verrouille d’elle-même, un second facteur pour qui lit des données de santé, un stockage chiffré, des sauvegardes régulières (référentiel des cabinets, §10). Sioul n’ajoute aucun verrou à lui : verrouillez votre session quand vous vous éloignez.
- **L’hébergeur lit ce qui n’est pas scellé.** Vos agendas et vos contacts sont du CalDAV et du CardDAV ordinaires sur son serveur, et des notes en fichiers ordinaires sont des fichiers ordinaires : l’hébergeur et ses administrateurs peuvent les lire, comme ceux de n’importe quel serveur. La certification et le contrat encadrent ce qu’il peut en faire ; ils ne les cachent pas.
- **Qui reçoit un partage voit ce que vous partagez.** Un agenda partagé avec un secrétariat ou un confrère lui montre ses titres ; un lien en lecture seule les montre à qui l’a.

### Ce que le scellement fait encore {#what-sealing-still-does}

Scellés, une fuite des fichiers de vos appareils ou du dossier de partage ne révèle pas vos patients : le RGPD dispense d’informer chaque personne d’une violation quand les données sont incompréhensibles pour qui les lit (art. 34, 3, a). L’hébergeur du dossier voit combien de fichiers, leurs tailles et quand ils changent, jamais un nom ni un mot ([Ce que cela protège](sharing.md#what-it-protects-and-what-it-cannot-hide)).

## Sans hébergeur {#without-a-host}

- **Un serveur que vous possédez et faites tourner vous-même**, chez vous ou à votre cabinet, garde les données de vos patients sans personne d’autre. Un serveur loué, un Nextcloud géré, une machine dans le centre de données de quelqu’un ou une sauvegarde chez un prestataire les met chez un hébergeur : là où vous exercez, la loi peut demander que cet hébergeur soit certifié pour les données de santé, même scellées (en France, CSP art. L. 1111-8). Tenez votre serveur à jour, joignable seulement par votre propre connexion, et sauvegardé sur un disque que vous gardez.
- **Vos seuls appareils** : les données de vos patients qui y restent ne sont confiées à personne, et aucune certification n’est demandée. Le partage de Sioul entre vos appareils passe alors par Syncthing, ou par un serveur à vous, jamais par un prestataire.

Là où vous exercez, vérifiez la loi.

## Ce que Sioul ne fera pas pour vous {#what-sioul-will-not-do-for-you}

- **Être certifié.** Un programme ne peut pas l’être : le certificat est celui de votre hébergeur.
- **Vérifier votre hébergeur.** Sioul ne lit pas la liste des hébergeurs certifiés, ni votre contrat.
- **Remplacer le logiciel d’un cabinet.** Sioul ne tient aucune identité de patient (INS), aucune messagerie sécurisée de santé, aucun lien avec l’Assurance maladie ; une profession qui en a besoin garde pour cela son logiciel professionnel.
- **Se connecter à Doctolib.** Vous l’ouvrez comme un site dans Sioul ; ses données restent chez Doctolib, certifié pour les héberger ([Sites](sites.md)).

## Pourquoi cela fonctionne ainsi {#why-it-works-this-way}

Sioul scelle ce qu’il garde sur vos appareils et ce qui voyage entre eux, pour qu’un ordinateur perdu, un téléphone volé ou un prestataire curieux ne révèle rien. La loi demande autre chose : que celui qui garde des données de santé pour un professionnel en réponde, certifié et sous contrat. L’un ne remplace pas l’autre ; Sioul fait donc les deux là où il le peut, et dit simplement là où il ne le peut pas : il scelle, et il vous laisse mettre chaque serveur qu’il utilise chez un hébergeur qui en répond.

Nextcloud est le serveur pour cela parce que c’est celui que Sioul atteint pour tout (agendas, contacts, dossier de partage, notes en fichiers ordinaires), sans application de synchronisation entre les deux, et parce que c’est un logiciel libre que beaucoup d’hébergeurs font tourner, certains certifiés.

??? info "Sources, lues les 24 novembre et 3 décembre 2026"
    <!-- sources -->
