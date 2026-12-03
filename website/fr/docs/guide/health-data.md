---
description: Données de santé et hébergeur certifié. Pour un professionnel de santé, un rendez-vous ou une fiche qui nomme un patient est une donnée de santé, et en France celui qui la garde sur ses serveurs pour vous doit être certifié HDS, même quand Sioul la scelle d’abord. Sioul n’héberge rien et ne peut pas être certifié lui-même, puisqu’une certification appartient à un hébergeur. Vos notes, vos papiers et vos courriers sont tenus pour les vôtres et restent des fichiers ordinaires que Nextcloud Notes, Obsidian et tout gestionnaire de fichiers ouvrent ; le dossier d’un client, scellé, est le seul endroit pour un patient. Comment choisir un hébergeur Nextcloud dont le certificat le couvre, comment régler Sioul pour que tout ce qu’il envoie hors de vos appareils y aille, et ce qui reste à votre charge.
---

# Données de santé et hébergeur certifié {#health-data}

## En bref {#in-short}

Pour un professionnel de santé, un rendez-vous, une fiche de contact ou un message qui nomme un patient est une donnée de santé. En France, celui qui la garde sur ses serveurs pour vous doit être certifié pour héberger des données de santé (la certification HDS, « hébergeur de données de santé »), et la sceller d’abord n’y change rien ([La règle, en France](#the-rule-in-france)).

Sioul est un programme sur vos appareils : il n’héberge rien, et rien ne va à son développeur. Une certification appartient à un hébergeur, jamais à un programme : Sioul n’est pas certifié et ne peut pas l’être. Ce que Sioul peut faire, c’est envoyer tout ce qu’il garde hors de vos appareils à un seul endroit, que vous choisissez. Deux endroits sont ouverts aux données de vos patients :

- **Un hébergeur certifié.** Un Nextcloud chez un hébergeur dont le certificat le couvre garde vos agendas et vos contacts, le dossier entre vos appareils et vos notes : tout ce que Sioul envoie hors de vos appareils, au même endroit ([Choisir un hébergeur Nextcloud](#choosing-a-nextcloud-host), [Y régler Sioul](#setting-sioul-up-with-it)).
- **Personne d’autre.** Vos propres appareils, et un serveur que vous possédez et faites tourner vous-même ([Sans hébergeur](#without-a-host)).

Sioul trace une seule ligne dans ce que vous gardez ([À vous, et à vos patients](#yours-and-your-patients)) : **vos notes, vos papiers et vos courriers sont à vous**, sur vous seul, et restent des fichiers ordinaires que Nextcloud Notes, un coffre Obsidian et tout gestionnaire de fichiers ouvrent ; **le dossier d’un client est le seul endroit pour un client ou un patient**, scellé sur vos appareils et entre eux.

La France est l’exemple de cette page. Là où vous exercez, vérifiez la loi.

## Ce qui est une donnée de santé {#what-counts}

Un rendez-vous, un contact ou un message qui nomme un patient est une donnée de santé, où qu’il soit gardé ; le simple fait d’être le patient de quelqu’un l’est aussi. Le RGPD compte « la prestation de services de soins de santé » (art. 4, 15), et la CNIL et l’Ordre des médecins rappellent que « la simple connaissance d’une consultation d’un spécialiste peut donner une indication sur l’état de santé » (guide CNOM-CNIL, juin 2018, fiche 2). La Cour de justice juge que des données qui révèlent la santé par déduction sont des données de santé (*Lindenapotheke*, C-21/23, 4 octobre 2024).

Dans Sioul, pour un cabinet, ce sont donc : l’agenda qui tient vos rendez-vous, le carnet d’adresses qui tient les fiches de vos patients, les SMS et les appels que votre téléphone reçoit d’eux, et les dossiers de vos clients. Vos notes, vos papiers et vos courriers ne sont pas faits pour en être ([plus bas](#yours-and-your-patients)).

Les personnes que vous soignez ne sont pas votre foyer : pour leurs données, vous êtes ce que la loi appelle le responsable de traitement, avec ses obligations (un registre de ce que vous gardez, l’information des personnes, leurs droits, la sécurité). Là où vous exercez, vérifiez la loi.

## À vous, et à vos patients {#yours-and-your-patients}

Sioul garde ce que vous écrivez en deux sortes, chacune traitée à sa façon :

- **Vos notes, vos papiers et vos courriers sont à vous.** Sioul tient pour acquis que ce qu’ils contiennent parle de vous : votre propre administratif, votre vie, la marche de votre cabinet, jamais d’un patient. Ils restent donc des fichiers ordinaires, lisibles sans Sioul. Vos notes sont des fichiers Markdown dans un dossier que Nextcloud Notes et un coffre Obsidian lisent et écrivent comme Sioul ; vos papiers et les numérisations de vos courriers sont des fichiers PDF et des images dans des dossiers à vous, que tout gestionnaire de fichiers ouvre, sur chaque appareil et dans la page web de votre Nextcloud ([En fichiers ordinaires sur votre serveur](sharing.md#plain-files-on-your-server), [Votre administratif reste utilisable sans Sioul](without-sioul.md#what-opens-your-data)). Les notes et les papiers de votre Nextcloud, gardés là en fichiers ordinaires comme Sioul le fait désormais sauf si vous choisissez autrement, sont tenus pour les vôtres de la même façon.
- **Le dossier d’un client est le seul endroit pour un client ou un patient.** Ce que vous gardez sur une personne pour qui vous travaillez (sa description, vos notes de chaque séance, ses fiches, ses pièces jointes) va dans le dossier de ce client, et nulle part ailleurs. <!-- relies: clients-view --> De ce que vous écrivez, seuls les dossiers des clients sont scellés partout où ils sont : sur le disque de chaque appareil et dans le dossier entre vos appareils, lus seulement par Sioul sur vos appareils ([Ce qui voyage depuis cet appareil](sharing.md#what-travels-from-this-device)).

Écrivez les mots d’un patient dans le dossier de ce client, jamais dans une note, un papier ou un courrier : les notes que lisent Nextcloud Notes ou Obsidian et les papiers qu’ouvre un gestionnaire de fichiers sont ouverts à tout programme que vous y autorisez, et à qui fait tourner le serveur.

## La règle, en France {#the-rule-in-france}

- **Qui héberge doit être certifié.** « Toute personne qui héberge des données de santé à caractère personnel recueillies à l’occasion d’activités de prévention, de diagnostic, de soins ou de suivi social et médico-social, pour le compte de personnes physiques ou morales à l’origine de la production ou du recueil de ces données ou pour le compte du patient lui-même réalise cet hébergement dans les conditions prévues au présent article » (code de la santé publique, art. L. 1111-8, I) ; cet hébergeur « est titulaire d’un certificat de conformité » (II).
- **Le vérifier vous revient.** Le professionnel qui confie cet hébergement à un tiers « s’assure que celui-ci est titulaire du certificat de conformité » (art. R. 1111-8-8, II).
- **Héberger, c’est l’une de six activités**, faites pour votre compte (art. R. 1111-9) : les sites physiques, le matériel, l’infrastructure virtuelle, la plateforme qui fait tourner les applications, l’administration et l’exploitation du système qui contient les données, et leur sauvegarde, archivage compris. Un hébergeur est certifié pour les activités qu’il exerce : un Nextcloud géré pour vous demande les dernières sur son certificat, pas seulement le centre de données.
- **Un contrat.** « La prestation d’hébergement de données de santé à caractère personnel fait l’objet d’un contrat » (art. L. 1111-8, I).
- **Sceller n’y change rien.** « Le chiffrement n’a pas d’impact sur l’obligation de certification. La nature de la donnée de santé à caractère personnel n’est pas modifiée » (Agence du numérique en santé, FAQ mise à jour le 21 avril 2026). Le scellement de Sioul protège vos patients d’une fuite ; il ne rend pas légal un hébergeur non certifié ([Ce que le scellement fait encore](#what-sealing-still-does)).

Là où vous exercez, vérifiez la loi.

## Choisir un hébergeur Nextcloud {#choosing-a-nextcloud-host}

!!! warning "Une piste, pas une garantie"
    Ce que cette section dit des hébergeurs et de la loi est une piste, telle que lue aux dates données dans les sources. Sioul ne garantit rien d’un hébergeur, de son certificat ni de son contrat, et les offres comme les règles changent. Ce qui vaut, c’est ce que disent la loi, la liste de l’Agence et votre contrat le jour où vous signez : les vérifier vous revient.

Deux sortes d’offres conviennent, toutes deux chez un hébergeur certifié pour ce qu’il fait pour vous :

- **Un Nextcloud que l’hébergeur fait tourner pour vous.** Il installe Nextcloud, le met à jour et le sauvegarde ; vous ne faites que vous connecter. Son certificat doit couvrir l’exploitation du système et ses sauvegardes, pas seulement le centre de données, et nommer le service que vous prenez. Le choix le plus simple pour un praticien seul.
- **Un serveur certifié sur lequel vous faites tourner Nextcloud vous-même.** L’hébergeur répond du bâtiment, des machines et de ce qui les fait tourner ; installer Nextcloud, le mettre à jour, le surveiller et le sauvegarder est votre travail. Quelqu’un que vous payez pour le faire à votre place héberge aussi, et a besoin de la certification pour cela.

Ce qui ne convient pas : un Nextcloud chez un hébergeur non certifié, où que soient ses serveurs ; un Nextcloud qu’une société fait tourner sur les serveurs certifiés d’une autre, quand la première n’est pas certifiée pour l’exploiter ; le nuage d’une application de synchronisation (Dropbox, Google Drive, OneDrive) qui porte le dossier de Sioul ou vos notes.

### Avant de signer {#before-you-sign}

1. **La liste.** La société avec qui vous signez est sur la liste des hébergeurs certifiés de l’Agence du numérique en santé, sous son propre nom, pour les activités qu’elle fait pour vous : pour un Nextcloud qu’elle fait tourner, l’administration et l’exploitation, et la sauvegarde, entre autres. Une société sur qui elle s’appuie pour le reste (le centre de données, les serveurs) est aussi sur la liste.
2. **Le certificat.** Demandez-le : il nomme les activités, les sites et ses dates de validité. Vérifiez qu’il est valide aujourd’hui, et que le service que vous prenez y entre.
3. **Le contrat.** Un contrat d’hébergement de données de santé qui nomme ce service, signé avant que les données d’un patient y aillent.
4. **Où, et qui.** Demandez par écrit où vos données sont gardées, sauvegardes comprises, et si une société ou un État hors d’Europe pourrait y accéder.
5. **Ce dont Sioul a besoin.** Agendas et contacts (CalDAV et CardDAV) en plus des fichiers (WebDAV), et un mot de passe qu’un programme sur vos appareils peut utiliser, de préférence un mot de passe d’application. Certaines offres vendent agendas et contacts en option ; certaines commencent à de nombreux utilisateurs.

Sioul ne vérifie rien de cela pour vous ([Ce que Sioul ne fera pas pour vous](#what-sioul-will-not-do-for-you)).

??? note "Ce que des hébergeurs disaient d’eux-mêmes, le 3 décembre 2026"
    Ce que chaque hébergeur dit sur ses propres pages, et ce que montrait la copie de la liste de l’Agence par un moteur de recherche. Sioul n’a lu ni leurs certificats ni leurs contrats, et les offres changent : vérifiez la liste et demandez le certificat avant de signer. Nommer un hébergeur ici n’est pas conseiller de le choisir, et en omettre un ne dit rien de lui.

    | Hébergeur | Ce qu’il offre | Avant de signer |
    |---|---|---|
    | Medical Cloud | Un Nextcloud qu’il fait tourner, pour un praticien indépendant comme pour un cabinet plus grand ; des formules selon le stockage, agendas et contacts en option. Ses serveurs sont en France, chez AZNetwork, qui se dit certifié pour les six activités. | Que les agendas et les contacts sont dans votre formule ; qui signe le contrat d’hébergement avec vous, et quel certificat couvre l’exploitation de votre Nextcloud. |
    | Axess | Un Nextcloud qu’il fait tourner. Sur la liste pour les six activités. | Que le périmètre de son certificat nomme son service Nextcloud. |
    | Aqua Ray | Un Nextcloud sur son cloud privé managé ; son offre pour les données de santé est son cloud privé sécurisé. Sur la liste pour les six activités. | Que votre Nextcloud tourne sur l’offre pour les données de santé, par écrit. |
    | Leviia (Leviia Next) | Un Nextcloud qu’il fait tourner, dans les centres de données d’OVHcloud. Sur la liste pour les activités 3 à 6. | Il commence à 100 utilisateurs : un cabinet de groupe ou un centre de santé. |
    | TAS France | Un partenaire de Nextcloud, sur la liste pour les six activités. | Aucune offre Nextcloud actuelle n’a été trouvée : demandez s’il en a une. |
    | OVHcloud | Des serveurs sur lesquels vous faites tourner Nextcloud : un serveur dédié ou une instance Public Cloud, avec son option pour les données de santé et un support Business ou Enterprise. Pour ceux-ci, ses pages listent le site, les machines, l’infrastructure virtuelle, la plateforme et les sauvegardes, pas l’exploitation de votre Nextcloud. | Son certificat en vigueur, puisque ses pages nommaient encore une version antérieure ; que l’option est active pour chaque serveur. |
    | Scaleway | Des serveurs sur lesquels vous faites tourner Nextcloud, en France, sous un contrat pour les données de santé et un support Business ou Enterprise. Son certificat liste chaque produit avec ses activités. | Le contrat, par son équipe commerciale ; comment vos sauvegardes sont couvertes. |

## Y régler Sioul {#setting-sioul-up-with-it}

Le but : chaque endroit où Sioul envoie quelque chose hors de vos appareils est ce seul Nextcloud certifié. Nextcloud est le seul serveur que Sioul atteint pour tout cela, et c’est pourquoi c’est l’hébergeur à chercher.

1. **Vos agendas et vos contacts.** **Comptes ▸ Ajouter un compte ▸ Ajouter des contacts et agendas** : l’adresse de votre Nextcloud, votre identifiant, son mot de passe ou un mot de passe d’application créé là-bas ([Comptes](accounts.md#add-an-account)). Puis Agenda ⚙ ▸ **Les nouveaux événements vont dans** son agenda, et Contacts ⚙ ▸ **Les nouveaux contacts vont dans** son carnet d’adresses ([Les réglages de l’agenda](agenda.md#the-agenda-settings), [Les réglages des contacts](contacts.md#the-contacts-settings)). Un agenda qui tient des rendez-vous va sur ce compte, et nulle part ailleurs.
2. **Ce qui nomme déjà un patient ailleurs** y déménage : un événement avec **Agenda** dans son éditeur ([Les réglages de l’agenda](agenda.md#the-agenda-settings)), des contacts avec **Fusionner avec…** ou **Supprimer…** dans Contacts ⚙ ▸ **Carnets d’adresses** ([Les carnets d’adresses](contacts.md#address-books)). Vérifiez sur le nouveau serveur, puis supprimez l’ancien agenda : Sioul en garde d’abord une copie ([Vos agendas sur leurs serveurs](agenda.md#agendas-on-their-servers)). La corbeille de l’ancien serveur peut le garder un temps : videz-la là-bas.
3. **Le dossier entre vos appareils.** **Paramètres ▸ Partage ▸ Entre vos appareils** : **Sioul le tient à jour avec votre Nextcloud**, ce compte, un dossier là-bas (`Documents/Sioul`), et votre phrase secrète ([La mise en place](sharing.md#setting-it-up)). Un nouvel appareil rejoint les autres par **Rejoindre vos autres appareils ▸ Se connecter à un autre Nextcloud** ([Un nouvel appareil](sharing.md#a-new-device-through-your-nextclouds-sign-in)). Chaque partie arrive alors chez cet hébergeur seul, scellée : les dossiers de vos clients, les SMS et les appels que votre téléphone partage, vos brouillons et vos factures. **Aucune autre application de synchronisation** (Dropbox, Google Drive, OneDrive, un autre Nextcloud) ne doit transporter le dossier de Sioul, ni votre dossier de notes.
4. **Notes, papiers et courriers, les vôtres.** **Paramètres ▸ Partage ▸ Notes, papiers et courriers sur votre serveur** : **En fichiers ordinaires sur votre serveur**, et **Votre serveur**, le même Nextcloud, pour qu’une erreur arrive quand même chez un hébergeur certifié ([En fichiers ordinaires sur votre serveur](sharing.md#plain-files-on-your-server)). Ils y restent des fichiers ordinaires, pour Nextcloud Notes, un coffre Obsidian et votre gestionnaire de fichiers. Ils ne tiennent rien de vos patients : le dossier de chaque patient est là pour cela ([À vous, et à vos patients](#yours-and-your-patients)).
5. **Le courriel.** Votre fournisseur de courriel garde chaque message sur ses serveurs : une boîte qui tient des messages nommant des patients, c’est aussi un hébergement. Choisissez un hébergeur de courriel certifié pour cela, ou gardez vos patients hors du courriel ordinaire. Pour écrire à un patient par un courriel ordinaire, chiffrez-le et envoyez le secret à part, par un autre canal (CNIL, référentiel des cabinets, §10 ; [Les courriels chiffrés](privacy-security.md#encrypted-mail)). La messagerie sécurisée de santé (MSSanté en France) passe par un logiciel fait pour elle, pas par Sioul.
6. **Les sauvegardes.** Une sauvegarde chez un prestataire est un hébergement ; une sauvegarde sur un disque que vous gardez ne l’est pas. Les sauvegardes de votre hébergeur certifié ne comptent que si son certificat les couvre.
7. **Les agents d’IA.** Ce qu’un agent lit va à l’entreprise qui fait tourner son modèle, qui ne prend aucune part aux soins : dans **Paramètres ▸ Agents d’IA**, fermez **Ce qui n’est dans aucun projet** (votre agenda, vos contacts, vos papiers, et les messages et appels de votre téléphone, entre autres), et laissez fermés les projets qui touchent des patients ([Choisir ce qu’un agent voit](ai-agent.md#choosing-what-an-agent-sees)). Qu’un agent soit une divulgation, c’est la lecture que fait Sioul du secret (CSP, art. L. 1110-4), pas une décision de justice.
8. **Votre téléphone.** Sioul sur Android atteint lui-même le même Nextcloud. Une autre application qui lit les mêmes agendas et contacts sur votre téléphone (DAVx⁵, l’agenda du téléphone) en garde une copie sur votre propre appareil : aucun hébergeur, mais ses notifications et ses widgets peuvent montrer le nom d’un patient sur un écran verrouillé. La CNIL demande de limiter ce qu’un téléphone ou une tablette garde de données de santé, et de le protéger comme vos autres appareils.

Chaque étape est à vous de la vérifier. Sioul ne sait pas si un hébergeur est certifié.

## Ce qu’un hébergeur certifié ne change pas {#what-it-does-not-change}

- **Vous restez responsable de traitement.** L’hébergeur garde les données pour vous ; vos obligations restent les vôtres : le registre de ce que vous gardez, l’information de vos patients, leurs droits, la sécurité de vos propres appareils. La CNIL attend d’un cabinet un secret pour déverrouiller téléphones et tablettes, une session qui se verrouille d’elle-même, un second facteur pour qui lit des données de santé, un stockage chiffré, des sauvegardes régulières (référentiel des cabinets, §10). Sioul n’ajoute aucun verrou à lui : verrouillez votre session quand vous vous éloignez.
- **L’hébergeur lit ce qui n’est pas scellé.** Vos agendas et vos contacts sont du CalDAV et du CardDAV ordinaires sur son serveur, et des notes en fichiers ordinaires sont des fichiers ordinaires : l’hébergeur et ses administrateurs peuvent les lire, comme ceux de n’importe quel serveur. La certification et le contrat encadrent ce qu’il peut en faire ; ils ne les cachent pas. C’est une raison de plus de garder vos patients hors de vos notes.
- **Qui reçoit un partage voit ce que vous partagez.** Un agenda partagé avec un secrétariat ou un confrère lui montre ses titres ; un lien en lecture seule les montre à qui l’a.

### Ce que le scellement fait encore {#what-sealing-still-does}

Scellés, une fuite des fichiers de vos appareils ou du dossier de partage ne révèle pas vos patients : le RGPD dispense d’informer chaque personne d’une violation quand les données sont incompréhensibles pour qui les lit (art. 34, 3, a). L’hébergeur du dossier voit combien de fichiers, leurs tailles et quand ils changent, jamais un nom ni un mot ([Ce que cela protège](sharing.md#what-it-protects-and-what-it-cannot-hide)).

## Sans hébergeur {#without-a-host}

- **Un serveur que vous possédez et faites tourner vous-même**, chez vous ou à votre cabinet, garde les données de vos patients sans personne d’autre. Un serveur loué, un Nextcloud géré, une machine dans le centre de données de quelqu’un ou une sauvegarde chez un prestataire les met chez un hébergeur : là où vous exercez, la loi peut demander que cet hébergeur soit certifié pour les données de santé, même scellées (en France, CSP art. L. 1111-8). Tenez votre serveur à jour, joignable seulement par votre propre connexion, et sauvegardé sur un disque que vous gardez.
- **Vos seuls appareils** : les données de vos patients qui y restent ne sont confiées à personne, et aucune certification n’est demandée. Le partage de Sioul entre vos appareils passe alors par Syncthing, ou par un serveur à vous, jamais par un prestataire.

Là où vous exercez, vérifiez la loi.

## Ce que Sioul ne fera pas pour vous {#what-sioul-will-not-do-for-you}

- **Être certifié.** Un programme ne peut pas l’être : le certificat est celui de votre hébergeur.
- **Vérifier votre hébergeur.** Sioul ne lit pas la liste des hébergeurs certifiés, ni votre contrat.
- **Remplacer le logiciel d’un cabinet.** Sioul ne tient aucune identité de patient (INS), aucune messagerie sécurisée de santé, aucun lien avec l’Assurance maladie ; une profession qui en a besoin garde pour cela son logiciel professionnel.
- **Se connecter à Doctolib.** Vous l’ouvrez comme un site dans Sioul ; ses données restent chez Doctolib, certifié pour les héberger ([Sites](sites.md)).

## Pourquoi cela fonctionne ainsi {#why-it-works-this-way}

Sioul scelle ce qu’il garde sur vos appareils et ce qui voyage entre eux, pour qu’un ordinateur perdu, un téléphone volé ou un prestataire curieux ne révèle rien. La loi demande autre chose : que celui qui garde des données de santé pour un professionnel en réponde, certifié et sous contrat. L’un ne remplace pas l’autre ; Sioul fait donc les deux là où il le peut, et dit simplement là où il ne le peut pas : il scelle, et il vous laisse mettre chaque serveur qu’il utilise chez un hébergeur qui en répond.

Vos notes, vos papiers et vos courriers restent ordinaires parce que l’interopérabilité est le socle de Sioul : ils s’ouvrent dans Nextcloud Notes, Obsidian et tout gestionnaire de fichiers, avec Sioul ou sans lui. Cela ne tient que s’ils ne contiennent rien de personne d’autre : un client ou un patient a donc un seul endroit, son dossier, scellé, que seul Sioul lit.

Nextcloud est le serveur pour cela parce que c’est celui que Sioul atteint pour tout (agendas, contacts, dossier de partage, notes en fichiers ordinaires), sans application de synchronisation entre les deux, et parce que c’est un logiciel libre que beaucoup d’hébergeurs font tourner, certains certifiés.

??? info "Sources, lues les 24 novembre et 3 décembre 2026"
    La loi et les guides ont été lus le 24 novembre 2026. Le 3 décembre 2026, ni le site de l’Agence, ni Légifrance, ni les sites des hébergeurs ne pouvaient être atteints d’où cette page a été écrite : ce qui est marqué « un résumé de recherche » a été lu par la copie d’un moteur de recherche.

    - Code de la santé publique, art. L. 1111-8, <https://www.legifrance.gouv.fr/codes/article_lc/LEGIARTI000049577902> ; art. R. 1111-8-8, <https://www.legifrance.gouv.fr/codes/article_lc/LEGIARTI000036656709> ; la section qui contient l’art. R. 1111-9, <https://www.legifrance.gouv.fr/codes/section_lc/LEGITEXT000006072665/LEGISCTA000006196138/> ; art. L. 1110-4, <https://www.legifrance.gouv.fr/codes/article_lc/LEGIARTI000043895798>.
    - Agence du numérique en santé : sa FAQ sur les données chiffrées, mise à jour le 21 avril 2026, par sa copie du 13 mai 2026 sur web.archive.org, <https://web.archive.org/web/20260513131419/https://esante.gouv.fr/faq/si-jheberge-des-donnees-de-sante-chiffrees-suis-je-soumis-lobligation-de-certification-hds> ; sa liste des hébergeurs certifiés, <https://esante.gouv.fr/offres-services/hds/liste-des-hebergeurs-certifies>, un résumé de recherche, 3 décembre 2026.
    - Le RGPD, art. 4 et 34, sur le site de la CNIL : <https://www.cnil.fr/fr/reglement-europeen-protection-donnees/chapitre1>, <https://www.cnil.fr/fr/reglement-europeen-protection-donnees/chapitre4>.
    - CNOM et CNIL, guide pratique sur la protection des données personnelles, juin 2018, <https://www.cnil.fr/sites/cnil/files/atoms/files/guide-cnom-cnil.pdf> ; le référentiel de la CNIL pour les cabinets médicaux et paramédicaux, <https://www.cnil.fr/sites/cnil/files/atoms/files/referentiel_-_cabinet.pdf>.
    - Cour de justice de l’Union européenne, *Lindenapotheke*, C-21/23, communiqué du 4 octobre 2024, <https://curia.europa.eu/site/upload/docs/application/pdf/2024-10/cp240159en.pdf>.
    - Les hébergeurs, 3 décembre 2026, résumés de recherche : Medical Cloud, <https://www.medicalcloud.fr/nextcloud.html>, <https://medicalcloud.fr/table_fonctions.html>, <https://medicalcloud.fr/politique-confidentialite.html> ; AZNetwork, <https://www.aznetwork.eu/hebergeur-de-donnees-de-sante-certifie/> ; Axess, <https://www.axess.fr/integration-open-source/integrateur-nextcloud>, <https://www.axess.fr/certificat-hds-axess> ; Aqua Ray, <https://www.aquaray.com/en/blog/posts/managed-nextcloud-health-and-sensitive-data> ; Leviia, <https://www.leviia.com/en/leviia-next/>, <https://www.leviia.com/en/pricing-leviia-next/> ; TAS France, <https://nextcloud.com/blog/nextcloud-is-partnering-up-with-tas-france/> ; Scaleway, <https://www.scaleway.com/en/security-and-compliance/hds/>.
    - OVHcloud, sa documentation sur sa certification et sur ses garanties, lue dans son dépôt source le 3 décembre 2026 : <https://raw.githubusercontent.com/ovh/docs/develop/pages/account_and_service_management/account_information/hds_certification/guide.fr-fr.md>, <https://raw.githubusercontent.com/ovh/docs/develop/pages/account_and_service_management/account_information/hds_garanties/guide.fr-fr.md>.
