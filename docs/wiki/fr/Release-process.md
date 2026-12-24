<!-- en: 7be16d1a -->
# Publication des versions

Moi seul, le mainteneur, publie les versions. Cette page montre comment, pour que vous sachiez d'où viennent les paquets.

1. `bash tools/release.sh <version>` prépare une branche : version, liste des changements en allemand et en anglais, toutes les vérifications, les paquets, un test rapide et de nouvelles captures d'écran. Rien n'est publié.
2. La branche devient une pull request comme les autres.
3. Après la fusion, je pousse le tag `v<version>`. Seul un tag lance la publication.
4. La CI construit les paquets sous Windows, Linux et macOS, installe chacun d'eux et le démarre.
5. La tâche de publication attend l'audit des dépendances et les sanitizers. Elle vérifie la version, signe les paquets de mise à jour et publie le tout avec les sommes de contrôle, la provenance de la compilation et les nomenclatures logicielles.
6. L'application Android est signée dans une tâche à part. L'application iPhone part sur TestFlight.

Les pull requests et les forks ne voient jamais une clé de signature.

## Ce que les utilisateurs en retirent

- Le programme de mise à jour n'accepte que les paquets signés avec l'une des deux clés intégrées à l'application.
- Tout le monde peut vérifier un fichier, voir [Mises à jour et vérification](Updates-and-verifying-downloads.md).

Les listes des changements de toutes les versions sont dans [changelog](../../changelog), la liste de contrôle est dans [docs/cra/release-checklist.md](../cra/release-checklist.md).
