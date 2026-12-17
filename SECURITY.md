# Sécurité

## Versions prises en charge

Seule la dernière version publiée (actuellement la série **0.9.1**) reçoit des
corrections de sécurité. Les versions antérieures ne sont plus prises en
charge.

## Signaler une vulnérabilité

N'ouvre pas d'issue publique pour une faille de sécurité. Utilise le
signalement privé GitHub : sur le dépôt
<https://github.com/RudyOfficiel/eclat-launcher>, onglet **Security**, puis
**Report a vulnerability** (GitHub Security Advisories).

Indique si possible : la version concernée, les étapes pour reproduire, le
résultat observé et le résultat attendu. Une réponse raisonnable sera faite
dès que possible, sans délai garanti. Merci de laisser le temps de corriger
avant toute publication.

## Périmètre

Sont concernés : l'application Windows, son installeur, le moteur Rust, les
commandes IPC, l'import et l'export de sauvegardes, l'installation des mods,
des modpacks (.mrpack), des packs de textures, des shaders et des loaders, et le mécanisme de mise à
jour.

Ne sont pas des vulnérabilités d'Éclat Launcher :

- l'absence de connexion Microsoft et le refus des serveurs en ligne qui
  exigent une authentification Mojang (limite annoncée) ;
- l'avertissement SmartScreen, car l'installeur n'a pas de signature
  Authenticode (la mise à jour automatique est signée séparément par minisign) ;
- les problèmes propres à un site tiers (Mojang, Modrinth, GitHub) ;
- les fichiers, mods, modpacks, packs de textures ou shaders que tu ajoutes toi-même dans
  un dossier d'instance.

## Bonnes pratiques

Télécharge uniquement les versions publiées dans les Releases officielles du
dépôt. Ne communique jamais la clé privée de signature des mises à jour.
