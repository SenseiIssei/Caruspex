<!-- en: 1dedbbbb -->
# Sécurité

## Signaler une faille de sécurité

Merci de **ne pas** le faire dans une issue publique. Utilisez le [formulaire privé](https://github.com/SenseiIssei/Caruspex/security/advisories/new) sur GitHub. Moi seul le vois. L'allemand et l'anglais conviennent. Ce qu'il faut écrire et ce qui se passe ensuite se trouve dans la [politique de sécurité](../../SECURITY.md).

Les faiblesses des voitures ou des adaptateurs concernent leurs fabricants.

## Ce qui vous protège

- Les mises à jour ne sont installées qu'avec une signature valide de l'une des deux clés.
- Le programme n'ouvre aucun port sur le réseau et n'exécute aucun code venant de fichiers ou d'internet.
- Vos propres requêtes et les commandes tapées passent par une liste qui ne laisse passer que la lecture.
- Chaque version peut être [vérifiée](Updates-and-verifying-downloads.md#checking-a-download-by-hand).
- Les dépendances sont comparées à des listes publiques de failles connues à chaque changement et chaque semaine.

## Ce que vous pouvez faire

- Ne téléchargez que depuis la [page des versions](https://github.com/SenseiIssei/Caruspex/releases).
- N'ouvrez des enregistrements, des listes de valeurs et des modèles 3D que s'ils viennent de personnes de confiance.
- Débranchez l'adaptateur quand vous avez fini. Beaucoup sont ouverts à tous ceux qui sont à proximité.
- Gardez Caruspex à jour. Seule la dernière version reçoit des corrections.

## Le Cyber Resilience Act

Caruspex est un logiciel libre, non monétisé, fait par un particulier. Selon ma lecture de cette loi européenne, ce n'est donc pas un produit mis sur le marché, et ses obligations ne s'appliquent pas. J'en respecte tout de même beaucoup. Il n'y a ni marquage CE ni promesse de support. Ceci n'est pas un avis juridique.

| Document | Ce qu'il contient |
|---|---|
| [Champ d'application](../cra/scope.md) | pourquoi la loi ne s'applique pas aujourd'hui |
| [Analyse des risques](../cra/risk-assessment.md) | ce qui pourrait mal tourner et ce qui est fait pour l'éviter |
| [Exigences](../cra/requirements.md) | chaque exigence et où elle se trouve dans le code |
| [Support](../cra/support.md) | à quoi s'attendre, et à quoi ne pas s'attendre |
| [Informations pour les utilisateurs](../cra/user-information.md) | les informations que la loi demande |
| [Plan d'urgence](../cra/incident.md) | les étapes quand quelque chose arrive |
