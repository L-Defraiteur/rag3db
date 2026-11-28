//! **Le terminal de l'agent de code** (extension/rag3weaver/docs/07-novembre-2026-tty).
//!
//! Lot tty-1 : le client du flux, sans interface. Lot tty-2 : la vue inline
//! ([`vue`], le modèle et son dessin ; [`tui`], la boucle du terminal).
//!
//! Lot tty-1, en détail : L'adresse et le jeton de
//! l'hôte ([`endpoint`]), les appels JSON ([`client`]), le flux SSE de
//! `/ide/flux` avec sa reprise ([`sse`], [`flux`]), et le rendu en texte brut
//! d'un événement ([`plain`]). Un crate à part : rien ici ne dépend du moteur : le binaire tourne
//! là où est l'hôte, ou sur une autre machine, à côté de lui par un tunnel
//! (Windows, macOS, Linux).

pub mod boite;
pub mod client;
pub mod commandes;
pub mod endpoint;
pub mod flux;
pub mod historique;
pub mod images;
pub mod journal;
pub mod plain;
pub mod sse;
#[cfg(feature = "vue")]
pub mod anim;
#[cfg(feature = "vue")]
pub mod code;
#[cfg(feature = "vue")]
pub mod coquille;
#[cfg(feature = "vue")]
pub mod memory;
#[cfg(feature = "vue")]
pub mod outils;
#[cfg(feature = "vue")]
pub mod saisie;
#[cfg(feature = "vue")]
pub mod theme;
#[cfg(feature = "vue")]
pub mod tui;
#[cfg(feature = "vue")]
pub mod visionneuse;
#[cfg(feature = "vue")]
pub mod vue;
