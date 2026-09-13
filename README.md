# ethosfeed

[![Crates.io](https://img.shields.io/crates/v/ethosfeed.svg)](https://crates.io/crates/ethosfeed)
[![Downloads](https://img.shields.io/crates/d/ethosfeed.svg)](https://crates.io/crates/ethosfeed)
[![docs.rs](https://docs.rs/ethosfeed/badge.svg)](https://docs.rs/ethosfeed)
[![License](https://img.shields.io/crates/l/ethosfeed.svg)](LICENSE)

Bibliothèque de classement éthique de contenu, conçue pour [Hodoe](https://hodoe.fr), le réseau social axé sur les connexions humaines authentiques et les échanges à valeur réelle. Elle privilégie la valeur relationnelle, le soutien direct et l'intention d'échange réel plutôt que le simple engagement passif ou le « clickbait ».

## Philosophie

Contrairement aux algorithmes de recommandation classiques qui optimisent pour le temps passé ou les clics, EthosFeed valorise les signaux qui traduisent un engagement humain réel : contacter l'auteur, soutenir une publication, la conserver en mémoire. Ces actions sont pondérées bien plus fortement que le simple commentaire public, souvent motivé par la visibilité plutôt que par la sincérité de l'échange.

| Signal | Nature | Poids par défaut |
|---|---|---|
| Contact direct avec l'auteur | Privé, fort | `5.0` |
| Soutenir | Privé | `4.0` |
| Marque-page | Privé | `3.0` |
| Partager | Public | `2.5` |
| Commenter | Public | `1.5` |

Le classement applique ensuite une décroissance temporelle (*gravity decay*) pour garder le flux vivant, sans jamais laisser l'ancienneté écraser un signal relationnel fort.

## Installation

```toml
[dependencies]
ethosfeed = "0.1"
```

Aucune dépendance externe : la bibliothèque repose uniquement sur `std`.

## Démarrage rapide

Trois étapes, toujours les mêmes quel que soit le jeu de posts à classer :

**1. Obtenir des posts**

```rust
use ethosfeed::MockFeedGenerator;

let now = 1_700_000_000;
let mut posts = MockFeedGenerator::generate_sample_posts(5, now);
```

**2. Choisir une configuration**  la configuration par défaut convient à la plupart des cas :

```rust
use ethosfeed::EthosConfig;

let config = EthosConfig::default();
```

**3. Classer le flux**

```rust
# use ethosfeed::{EthosConfig, MockFeedGenerator};
# let now = 1_700_000_000;
# let mut posts = MockFeedGenerator::generate_sample_posts(5, now);
# let config = EthosConfig::default();
config.rank_posts_at(&mut posts, Some("Tech"), now);

for post in &posts {
    println!("{post:?}");
}
```

`rank_posts_at` prend un timestamp explicite, ce qui rend le classement déterministe et testable. Pour un usage en production avec l'horloge système, utilisez plutôt [`EthosConfig::rank_posts`].

## Exemple complet

Une comparaison de trois configurations sur le même jeu de posts, pour visualiser l'effet des pondérations :

```rust
use ethosfeed::{EthosConfig, MockFeedGenerator};

fn main() {
    let now = 1_700_000_000;
    let mut posts = MockFeedGenerator::generate_sample_posts(6, now);

    let config = EthosConfig::default()
        .with_gravity(0.8)          // décroissance plus douce
        .with_contact_weight(15.0); // le contact direct prime sur tout

    config.rank_posts_at(&mut posts, Some("Tech"), now);

    for (rank, post) in posts.iter().enumerate() {
        println!("#{} -> Post {} (contacts: {})", rank + 1, post.id, post.direct_contact_count);
    }
}
```

Ce même code se lance directement depuis le crate :

```bash
cargo run --example custom_config
```

## Personnaliser une configuration

Toutes les pondérations sont surchargeables individuellement via le pattern builder, sans avoir à réécrire les autres champs :

```rust
use ethosfeed::EthosConfig;

let config = EthosConfig::default()
    .with_gravity(2.2)
    .with_contact_weight(6.0)
    .with_comment_weight(0.5);

assert_eq!(config.gravity, 2.2);
```

Ou construire une configuration entièrement explicite avec [`EthosConfig::new`]  utile lorsque les poids proviennent d'un fichier de configuration externe.

## Cold start

Pas encore de données réelles ? [`MockFeedGenerator`] génère un jeu de posts fictifs avec des catégories, dates et signaux d'engagement variés, pratique pour prototyper ou tester le classement avant de brancher une vraie source de données.

```rust
use ethosfeed::MockFeedGenerator;

let now = 1_700_000_000;
let posts = MockFeedGenerator::generate_sample_posts(10, now);
assert_eq!(posts.len(), 10);
```

## License

GPL-2.0-or-later
Copyright (C) 2026 Jorge Andre Castro