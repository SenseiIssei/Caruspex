<!-- en: e91fa862 -->
# Style de code et sécurité

## Règles de sécurité

Elles s'appliquent à tout ce qui communique avec une voiture et ne se discutent pas dans une pull request.

- **La lecture est le comportement par défaut.** Se connecter, rechercher et lire ne changent jamais rien dans la voiture.
- **Tout ce qui fait agir la voiture demande d'abord**, avec des mots simples, et ne démarre jamais tout seul.
- **Parlez-m'en d'abord** pour le codage et l'écriture de valeurs d'adaptation. Pas de pull request à ce sujet sans cela.
- **Jamais** de reprogrammation, d'écriture en mémoire, ni de codage des freins ou de la direction.
- **Jamais** rien concernant l'antidémarrage, les clés, le kilométrage, les données d'airbag et d'accident, les chronotachygraphes ou la désactivation de l'antipollution, pas même caché ou à des fins de test.
- **Jamais** de contournement de l'accès protégé, ni de collecte ou de recherche au hasard de codes d'accès.
- **Respectez la temporisation.** Les pauses dont les vrais calculateurs ont besoin restent.
- **Les données privées restent privées.** Aucun VIN, lieu ou nom ne quitte l'appareil sans action de l'utilisateur.

## Règles de la maison

- De petites pull requests : une correction ou une fonction.
- Les commentaires expliquent *pourquoi*, pas ce que fait la ligne suivante.
- Des mots simples dans l'interface. Ils s'adressent à un propriétaire de voiture, pas à un ingénieur.
- Dites honnêtement ce qui a été testé et ce qui ne l'a pas été.
- Pas de tirets longs (U+2014 et U+2013) dans le code, les commentaires et les textes.
- Aucun code venant de projets GPL ou sans licence claire.
- Une nouvelle dépendance doit avoir une licence permissive. Lancez ensuite `python tools/gen_notices.py`.

## Rust et TypeScript

- `cargo fmt`, et aucun avertissement de `clippy`.
- Les erreurs sont des `Result<T, String>` avec un message que l'utilisateur peut lire.
- `unsafe` seulement là où le système d'exploitation l'exige, dans les modules qui l'utilisent déjà.
- Un analyseur ne doit jamais paniquer, quoi que réponde la voiture.
- Les actions des workflows sont épinglées par commit, avec la version en commentaire.

Plus de détails dans [CONTRIBUTING.md](../../CONTRIBUTING.md#house-rules) et [crates/README.md](../../crates/README.md).
