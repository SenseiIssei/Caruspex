<!-- en: 1b4bbed6 -->
# Confidentialité

Caruspex travaille sur votre appareil. Pas de compte, pas de cloud et pas de pistage.

## Ce qui est stocké sur votre appareil

| Quoi | Quand |
|---|---|
| Réglages | toujours |
| Garage : VIN, contrôles, compteur kilométrique, recherches, trajets, vos notes | après avoir connecté une voiture |
| Données de calibrage : lectures des capteurs que vous avez choisis, sans date, lieu ni VIN | seulement si vous l'activez pour une voiture |
| Enregistrements, fichiers CSV, rapports | seulement quand vous les sauvegardez |
| Fichier journal | seulement si vous l'activez |
| Rapports de plantage et de problème | seulement après un plantage ou quand vous en créez un |

**Ouvrir l'emplacement de stockage** dans les réglages montre le dossier, **Supprimer toutes les données** le vide.

## Ce qui passe par internet

- **La recherche de mises à jour**, seulement après votre accord. Elle demande à GitHub la dernière version. Comme tout site web, GitHub voit votre adresse IP. Rien sur vous ni sur la voiture n'est envoyé.
- À partir de la version 0.42, il y a une requête de plus, et seulement si vous choisissez un pays pour le prix du carburant dans l'ordinateur de bord. Caruspex charge alors, au plus une fois par jour, un petit fichier avec les prix moyens de tous les pays depuis son site web, hébergé chez GitHub. Le pays choisi n'est pas transmis. GitHub voit votre adresse IP et la version de Caruspex.
- **Un rapport de problème ou le fichier d'un contrôle complet**, seulement quand vous appuyez sur **Envoyer anonymement** ou **Envoyer le fichier**. Il va sur mon serveur en Allemagne et y est supprimé au plus tard après 30 jours, une copie pour corriger le défaut au plus tard après 180 jours. Le serveur voit votre adresse IP et ne l'enregistre pas.
- **Rien d'autre de lui-même.** Les boutons comme *Signaler sur GitHub* ne font qu'ouvrir votre navigateur.
- **Qu'est-ce que c'était finalement ?** reste sur votre appareil. Si vous appuyez sur **Partager**, vous voyez d'abord le texte. Ensuite vous l'envoyez anonymement à mon serveur, ou vous ouvrez GitHub ou votre logiciel de messagerie ; ces deux voies ne sont pas anonymes. Il ne contient pas le VIN.
- **[Programmes d'IA](AI-programs.md)**, seulement si vous en configurez un : Caruspex remet ses réponses à ce programme, et la
  plupart des programmes les envoient au fabricant de l'IA. Le VIN qu'elles contiennent est raccourci.
- Les adaptateurs en Wi-Fi et les câbles réseau restent dans votre réseau local.
- À partir de la version 0.42, la version iPhone de TestFlight demande aussi avant de chercher des mises à jour. Les règles d'Apple s'appliquent à TestFlight.

## Avant de transmettre quelque chose

| Fichier | Contient |
|---|---|
| Rapport d'essai | ni VIN ni plaque d'immatriculation |
| Rapport de problème | le VIN sans ses sept derniers caractères, pas de numéros de série, pas d'adresses, avec les pages et boutons utilisés |
| Enregistrement partagé | le VIN sans ses derniers chiffres, pas d'heure |
| Rapport de diagnostic, sauvegarde du garage, fichier journal | **le VIN complet** |

La page complète sur la confidentialité est sur le [site](https://senseiissei.github.io/Caruspex/en/privacy.html).
