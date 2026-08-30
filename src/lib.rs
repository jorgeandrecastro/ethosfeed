// Copyright (C) 2026 Jorge Andre Castro
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 2 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

//! # EthosFeed
//!
//! `ethosfeed` est une bibliothèque de classement éthique de contenu conçue pour le projet Hodoe.
//! Elle privilégie la valeur relationnelle, le soutien direct et l'intention d'échange réel
//! plutôt que le simple engagement passif ou le « clickbait ».
//!
//! ## Philosophie
//!
//! Contrairement aux algorithmes de recommandation classiques qui optimisent pour le temps
//! passé ou les clics, EthosFeed valorise les signaux qui traduisent un engagement humain
//! réel : contacter l'auteur, soutenir une publication, la conserver en mémoire. Ces actions
//! sont pondérées bien plus fortement que le simple commentaire public, souvent motivé par
//! la visibilité plutôt que par la sincérité de l'échange.
//!
//! ## Exemple d'utilisation
//!
//! ```rust
//! use ethosfeed::{EthosConfig, MockFeedGenerator};
//!
//! let now = 1_700_000_000;
//! let mut posts = MockFeedGenerator::generate_sample_posts(5, now);
//! let config = EthosConfig::default();
//!
//! // Classement des posts pour l'utilisateur
//! config.rank_posts_at(&mut posts, Some("Tech"), now);
//! assert!(!posts.is_empty());
//! ```
//!
//! ## Personnalisation de la configuration
//!
//! ```rust
//! use ethosfeed::EthosConfig;
//!
//! let config = EthosConfig::default()
//!     .with_gravity(2.2)
//!     .with_contact_weight(6.0);
//!
//! assert_eq!(config.gravity, 2.2);
//! assert_eq!(config.contact_weight, 6.0);
//! ```

use std::cmp::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

/// Configuration des paramètres de classement de l'algorithme EthosFeed.
///
/// Permet d'ajuster dynamiquement l'importance relative de chaque interaction utilisateur.
/// Toutes les valeurs par défaut sont accessibles via [`EthosConfig::default`], et peuvent
/// être surchargées individuellement grâce aux méthodes `with_*` (pattern builder).
#[derive(Debug, Clone, PartialEq)]
pub struct EthosConfig {
    /// Facteur d'atténuation temporelle (ex: 1.8 pour une décroissance modérée).
    ///
    /// Plus cette valeur est élevée, plus les publications récentes sont favorisées
    /// par rapport aux plus anciennes.
    pub gravity: f64,
    /// Poids attribué à l'action privée « Soutenir ».
    pub support_weight: f64,
    /// Poids attribué à la mise en favori / marque-page.
    pub bookmark_weight: f64,
    /// Poids fort attribué à la volonté de contacter directement l'auteur.
    pub contact_weight: f64,
    /// Poids attribué à la transmission de contenu (Partager).
    pub share_weight: f64,
    /// Poids attribué aux échanges publics (Commenter).
    pub comment_weight: f64,
}

impl Default for EthosConfig {
    /// Initialise la configuration avec les valeurs éthiques standards d'EthosFeed.
    fn default() -> Self {
        Self {
            gravity: 1.8,
            support_weight: 4.0,
            bookmark_weight: 3.0,
            contact_weight: 5.0, // Signal fort de connexion humaine directe
            share_weight: 2.5,
            comment_weight: 1.5,
        }
    }
}

impl EthosConfig {
    /// Crée une nouvelle configuration à partir de valeurs explicites.
    ///
    /// Utile lorsque toutes les pondérations doivent être définies en une seule fois,
    /// par exemple à partir d'un fichier de configuration externe.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        gravity: f64,
        support_weight: f64,
        bookmark_weight: f64,
        contact_weight: f64,
        share_weight: f64,
        comment_weight: f64,
    ) -> Self {
        Self {
            gravity,
            support_weight,
            bookmark_weight,
            contact_weight,
            share_weight,
            comment_weight,
        }
    }

    /// Retourne une copie de la configuration avec un nouveau facteur de gravité.
    pub fn with_gravity(mut self, gravity: f64) -> Self {
        self.gravity = gravity;
        self
    }

    /// Retourne une copie de la configuration avec un nouveau poids « Soutenir ».
    pub fn with_support_weight(mut self, weight: f64) -> Self {
        self.support_weight = weight;
        self
    }

    /// Retourne une copie de la configuration avec un nouveau poids « Marque-page ».
    pub fn with_bookmark_weight(mut self, weight: f64) -> Self {
        self.bookmark_weight = weight;
        self
    }

    /// Retourne une copie de la configuration avec un nouveau poids « Contact direct ».
    pub fn with_contact_weight(mut self, weight: f64) -> Self {
        self.contact_weight = weight;
        self
    }

    /// Retourne une copie de la configuration avec un nouveau poids « Partage ».
    pub fn with_share_weight(mut self, weight: f64) -> Self {
        self.share_weight = weight;
        self
    }

    /// Retourne une copie de la configuration avec un nouveau poids « Commentaire ».
    pub fn with_comment_weight(mut self, weight: f64) -> Self {
        self.comment_weight = weight;
        self
    }
}

/// Structure représentant une publication (Post) au sein de la plateforme Hodoe.
#[derive(Debug, Clone, PartialEq)]
pub struct Post {
    /// Identifiant unique de la publication.
    pub id: u64,
    /// Identifiant unique de l'auteur.
    pub author_id: u64,
    /// Catégorie ou sujet du contenu (ex: "Tech", "Sport", "Business").
    pub category: String,
    /// Horodatage de création au format Unix timestamp (en secondes).
    pub created_at: u64,
    /// Indique si l'utilisateur courant a activé le bouton « Soutenir ».
    pub is_supported_by_me: bool,
    /// Indique si l'utilisateur courant a mis ce post en marque-page.
    pub is_bookmarked_by_me: bool,
    /// Nombre d'initiations de contact direct vers l'auteur à partir de ce post.
    pub direct_contact_count: u32,
    /// Nombre de re-partages du post.
    pub shares_count: u32,
    /// Nombre de commentaires déposés sous ce post.
    pub comments_count: u32,
}

impl EthosConfig {
    /// Calcule le score de pertinence éthique d'un post donné.
    ///
    /// # Paramètres
    /// - `post` : Référence vers la publication à évaluer.
    /// - `active_category` : Catégorie actuellement consultée par l'utilisateur (Optionnel).
    /// - `now` : Horodatage Unix courant en secondes.
    ///
    /// # Comportement
    /// Si `post.created_at` est postérieur à `now` (horloge décalée, post « du futur »),
    /// l'âge est considéré comme nul plutôt que négatif, afin d'éviter tout score aberrant.
    pub fn compute_score(&self, post: &Post, active_category: Option<&str>, now: u64) -> f64 {
        let mut score = 1.0;

        // 1. Bonification thématique
        if let Some(cat) = active_category {
            if post.category.eq_ignore_ascii_case(cat) {
                score += 5.0;
            }
        }

        // 2. Actions privées et éthiques
        if post.is_supported_by_me {
            score += self.support_weight;
        }

        if post.is_bookmarked_by_me {
            score += self.bookmark_weight;
        }

        // 3. Signaux de valeur relationnelle
        score += post.direct_contact_count as f64 * self.contact_weight;
        score += post.shares_count as f64 * self.share_weight;
        score += post.comments_count as f64 * self.comment_weight;

        // 4. Décroissance temporelle (Gravity decay)
        let age_hours = if now > post.created_at {
            (now - post.created_at) as f64 / 3600.0
        } else {
            0.0
        };

        score / (age_hours + 2.0).powf(self.gravity)
    }

    /// Classe un tableau de posts par ordre décroissant de pertinence éthique à l'instant présent.
    ///
    /// Utilise l'horloge système. Pour un classement déterministe (tests, simulations),
    /// préférez [`EthosConfig::rank_posts_at`].
    pub fn rank_posts(&self, posts: &mut [Post], active_category: Option<&str>) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        self.rank_posts_at(posts, active_category, now);
    }

    /// Classe un tableau de posts pour un timestamp spécifique (`now`).
    ///
    /// Utilise une stratégie de pré-calcul des scores (Schwartzian Transform)
    /// afin de réduire la complexité des calculs de $O(N \log N)$ à $O(N)$ évaluations de score.
    ///
    /// Le tri est stable en pratique pour les scores égaux grâce à l'ordre de parcours initial,
    /// bien que `sort_unstable_by` ne garantisse pas formellement la stabilité en cas d'égalité stricte.
    pub fn rank_posts_at(&self, posts: &mut [Post], active_category: Option<&str>, now: u64) {
        if posts.is_empty() {
            return;
        }

        let mut scored_posts: Vec<(f64, Post)> = posts
            .iter()
            .cloned()
            .map(|p| (self.compute_score(&p, active_category, now), p))
            .collect();

        scored_posts.sort_unstable_by(|a, b| {
            b.0.partial_cmp(&a.0).unwrap_or(Ordering::Equal)
        });

        for (i, (_, post)) in scored_posts.into_iter().enumerate() {
            posts[i] = post;
        }
    }
}

/// Générateur de jeux de données fictifs pour les simulations et phases de démarrage à froid (*Cold Start*).
pub struct MockFeedGenerator;

impl MockFeedGenerator {
    /// Génère un vecteur de publications simulées réparties sur des intervalles de temps réguliers.
    ///
    /// Les posts alternent entre les catégories "Tech" et "Business", avec des valeurs
    /// d'engagement variées destinées à couvrir un large éventail de cas de test.
    pub fn generate_sample_posts(count: usize, now: u64) -> Vec<Post> {
        (0..count)
            .map(|i| Post {
                id: i as u64,
                author_id: (i % 5) as u64,
                category: if i % 2 == 0 { "Tech".into() } else { "Business".into() },
                created_at: now.saturating_sub((i * 1800) as u64),
                is_supported_by_me: i == 3,
                is_bookmarked_by_me: i == 2,
                direct_contact_count: (i % 4) as u32,
                shares_count: (i % 3) as u32,
                comments_count: (i % 6) as u32,
            })
            .collect()
    }
}

// ============================================================================
// TESTS UNITAIRES
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_contact_author_gives_higher_score() {
        let config = EthosConfig::default();
        let now = 1_000_000;

        let post_passive = Post {
            id: 1, author_id: 10, category: "Tech".into(), created_at: now,
            is_supported_by_me: false, is_bookmarked_by_me: false,
            direct_contact_count: 0, shares_count: 1, comments_count: 1,
        };

        let post_contact = Post {
            id: 2, author_id: 11, category: "Tech".into(), created_at: now,
            is_supported_by_me: false, is_bookmarked_by_me: false,
            direct_contact_count: 3, shares_count: 0, comments_count: 0,
        };

        let score_passive = config.compute_score(&post_passive, None, now);
        let score_contact = config.compute_score(&post_contact, None, now);

        assert!(score_contact > score_passive);
    }

    #[test]
    fn test_time_decay_reduces_score() {
        let config = EthosConfig::default();
        let now = 1_000_000;

        let recent_post = Post {
            id: 1, author_id: 10, category: "Tech".into(), created_at: now,
            is_supported_by_me: false, is_bookmarked_by_me: false,
            direct_contact_count: 0, shares_count: 0, comments_count: 0,
        };

        let old_post = Post {
            id: 2, author_id: 10, category: "Tech".into(), created_at: now - 86400,
            is_supported_by_me: false, is_bookmarked_by_me: false,
            direct_contact_count: 0, shares_count: 0, comments_count: 0,
        };

        assert!(config.compute_score(&recent_post, None, now) > config.compute_score(&old_post, None, now));
    }

    #[test]
    fn test_ranking_performance_and_order() {
        let config = EthosConfig::default();
        let now = 1_000_000;
        let mut posts = MockFeedGenerator::generate_sample_posts(10, now);

        config.rank_posts_at(&mut posts, Some("Tech"), now);

        assert_eq!(posts.len(), 10);
        let score_first = config.compute_score(&posts[0], Some("Tech"), now);
        let score_second = config.compute_score(&posts[1], Some("Tech"), now);
        assert!(score_first >= score_second);
    }

    #[test]
    fn test_empty_feed_does_not_panic() {
        let config = EthosConfig::default();
        let mut posts: Vec<Post> = Vec::new();
        config.rank_posts_at(&mut posts, Some("Tech"), 1_000_000);
        assert!(posts.is_empty());
    }

    #[test]
    fn test_future_created_at_does_not_yield_negative_age() {
        let config = EthosConfig::default();
        let now = 1_000_000;

        let future_post = Post {
            id: 1, author_id: 10, category: "Tech".into(), created_at: now + 3600,
            is_supported_by_me: false, is_bookmarked_by_me: false,
            direct_contact_count: 0, shares_count: 0, comments_count: 0,
        };

        // L'âge doit être traité comme 0, donc le score doit rester fini et positif.
        let score = config.compute_score(&future_post, None, now);
        assert!(score.is_finite());
        assert!(score > 0.0);
    }

    #[test]
    fn test_builder_pattern_overrides_defaults() {
        let config = EthosConfig::default()
            .with_gravity(2.5)
            .with_contact_weight(9.0)
            .with_comment_weight(0.5);

        assert_eq!(config.gravity, 2.5);
        assert_eq!(config.contact_weight, 9.0);
        assert_eq!(config.comment_weight, 0.5);
        // Les autres champs restent aux valeurs par défaut
        assert_eq!(config.support_weight, EthosConfig::default().support_weight);
    }

    #[test]
    fn test_category_matching_is_case_insensitive() {
        let config = EthosConfig::default();
        let now = 1_000_000;

        let post = Post {
            id: 1, author_id: 10, category: "TECH".into(), created_at: now,
            is_supported_by_me: false, is_bookmarked_by_me: false,
            direct_contact_count: 0, shares_count: 0, comments_count: 0,
        };

        let score_matched = config.compute_score(&post, Some("tech"), now);
        let score_unmatched = config.compute_score(&post, Some("business"), now);

        assert!(score_matched > score_unmatched);
    }
}