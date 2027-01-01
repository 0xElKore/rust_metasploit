Rust Metasploit (rust_metasploit)

Mini-framework modulaire de style Metasploit développé en Rust (bibliothèque standard uniquement, sans aucune crate externe) dans le cadre du cours de Rust (3e année, Cybersécurité) à Oteria Cyber School.

Équipe & Répartition

Anass (@0xElkore) — Core Framework : CLI, REPL interactif, Registry dynamique, contrat Module.

Raja  (@mimosa-gen) — Modules payload/ (ex. client/serveur C2) & post_exploit/ (ex. looting / persistance).

Jawad (@Jeal0) — Modules auxiliary/ (ex. scanner TCP) & exploit/ (ex. CVE-2011-2523).

Architecture du projet

src/
├── main.rs            # Boucle REPL et point d'entrée
├── module.rs          # Trait `Module` et gestion d'erreurs (`ModuleError`)
├── registry.rs        # `Registry` (HashMap<String, Box<dyn Module>>)
├── auxiliary/         # Modules auxiliaires (ex. tcp_scanner.rs)
├── exploit/           # Modules d'exploitation
├── payload/           # Charges utiles
└── post_exploit/      # Modules de post-exploitation


Contraintes techniques

Standard library only : aucune dépendance externe dans Cargo.toml.

Qualité de code : cargo fmt et cargo clippy -D warnings doivent passer sans erreur.

Lancement et vérifications

# Compiler et lancer le REPL
cargo run

# Vérifier le formatage et les warnings
cargo fmt -- --check
cargo clippy -- -D warnings


Workflow Git

La branche main contient le code stable et validé.