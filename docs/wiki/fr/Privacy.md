<!-- en: 42ac200c -->
# Confidentialité

Caruspex travaille sur votre appareil. Pas de compte, pas de cloud et pas de pistage.

## Ce qui est stocké sur votre appareil

| Quoi | Quand |
|---|---|
| Réglages | toujours |
| Garage : VIN, contrôles, compteur kilométrique, recherches, trajets, vos notes | après avoir connecté une voiture |
| Enregistrements, fichiers CSV, rapports | seulement quand vous les sauvegardez |
| Fichier journal | seulement si vous l'activez |
| Rapports de plantage et de problème | seulement après un plantage ou quand vous en créez un |

**Ouvrir l'emplacement de stockage** dans les réglages montre le dossier, **Supprimer toutes les données** le vide.

## Ce qui passe par internet

- **La recherche de mises à jour**, seulement après votre accord. Elle demande à GitHub la dernière version. Comme tout site web, GitHub voit votre adresse IP. Rien sur vous ni sur la voiture n'est envoyé.
- **Rien d'autre de lui-même.** Les boutons comme *Signaler sur GitHub* ne font qu'ouvrir votre navigateur.
- Les adaptateurs en Wi-Fi et les câbles réseau restent dans votre réseau local.
- La version iPhone ne cherche pas de mises à jour. Avec une version d'essai de TestFlight, les règles d'Apple s'appliquent.

## Avant de transmettre quelque chose

| Fichier | Contient |
|---|---|
| Rapport d'essai | ni VIN ni plaque d'immatriculation |
| Rapport de problème | le VIN sans ses six derniers chiffres, pas de numéros de série, pas d'adresses |
| Enregistrement partagé | le VIN sans ses derniers chiffres, pas d'heure |
| Rapport de diagnostic, sauvegarde du garage, fichier journal | **le VIN complet** |

La page complète sur la confidentialité est sur le [site](https://senseiissei.github.io/Caruspex/en/privacy.html).
