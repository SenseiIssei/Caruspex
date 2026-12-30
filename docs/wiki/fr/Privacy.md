<!-- en: 6e005ab5 -->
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
- **Rien d'autre de lui-même.** Les boutons comme *Signaler sur GitHub* ne font qu'ouvrir votre navigateur.
- **Qu'est-ce que c'était finalement ?** reste sur votre appareil. Si vous appuyez sur **Partager**, vous voyez d'abord le texte,
  puis GitHub ou votre logiciel de messagerie s'ouvre. Il ne contient pas le VIN, mais il n'est pas anonyme.
- **[Programmes d'IA](AI-programs.md)**, seulement si vous en configurez un : Caruspex remet ses réponses à ce programme, et la
  plupart des programmes les envoient au fabricant de l'IA. Le VIN qu'elles contiennent est raccourci.
- Les adaptateurs en Wi-Fi et les câbles réseau restent dans votre réseau local.
- La version iPhone ne cherche pas de mises à jour. Avec une version d'essai de TestFlight, les règles d'Apple s'appliquent.

## Avant de transmettre quelque chose

| Fichier | Contient |
|---|---|
| Rapport d'essai | ni VIN ni plaque d'immatriculation |
| Rapport de problème | le VIN sans ses sept derniers caractères, pas de numéros de série, pas d'adresses, avec les pages et boutons utilisés |
| Enregistrement partagé | le VIN sans ses derniers chiffres, pas d'heure |
| Rapport de diagnostic, sauvegarde du garage, fichier journal | **le VIN complet** |

La page complète sur la confidentialité est sur le [site](https://senseiissei.github.io/Caruspex/en/privacy.html).
