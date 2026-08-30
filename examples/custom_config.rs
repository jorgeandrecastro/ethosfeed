// Copyright (C) 2026 Jorge Andre Castro
// License: GPL-2.0-or-later
//
// Exemple : construire une EthosConfig sur mesure avec le pattern builder
// (`with_*`), et comparer son effet sur le classement par rapport à la
// configuration par défaut.
//
// Lancer avec : cargo run --example custom_config

use ethosfeed::{EthosConfig, MockFeedGenerator, Post};

fn main() {
    let now = 1_700_000_000;

    println!("=========================================================");
    println!("   EXEMPLE : Configuration personnalisée d'EthosFeed      ");
    println!("=========================================================\n");

    // Config par défaut : bon compromis général
    let default_config = EthosConfig::default();

    // Config "mémoire longue" : décroissance plus douce, utile pour un flux
    // à faible volume où les vieux posts restent pertinents.
    let long_memory_config = EthosConfig::default().with_gravity(0.8);

    // Config "connexion humaine avant tout" : le contact direct devient
    // presque le seul signal qui compte.
    let contact_first_config = EthosConfig::default()
        .with_contact_weight(15.0)
        .with_comment_weight(0.2)
        .with_share_weight(0.5);

    let base_posts = MockFeedGenerator::generate_sample_posts(6, now);

    compare_configs(
        &base_posts,
        &[
            ("Défaut", &default_config),
            ("Mémoire longue (gravity=0.8)", &long_memory_config),
            ("Contact humain prioritaire", &contact_first_config),
        ],
        now,
    );
}

/// Applique plusieurs configurations au même jeu de posts et affiche
/// le classement obtenu pour chacune, afin de comparer leur impact.
fn compare_configs(base_posts: &[Post], configs: &[(&str, &EthosConfig)], now: u64) {
    for (label, config) in configs {
        let mut posts = base_posts.to_vec();
        config.rank_posts_at(&mut posts, Some("Tech"), now);

        println!("--- {label} ---");
        for (rank, post) in posts.iter().enumerate() {
            let score = config.compute_score(post, Some("Tech"), now);
            println!(
                "  #{:<2} Post {:<2} | Contacts: {} | Partages: {} | Score: {:.2}",
                rank + 1,
                post.id,
                post.direct_contact_count,
                post.shares_count,
                score
            );
        }
        println!();
    }
}