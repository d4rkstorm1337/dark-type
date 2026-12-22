# Portage PS5 de VOID LANCE

État : **compile** pour la cible PS5 (Bevy + wgpu liés), pas encore exécuté sur console.

## Prérequis (machine hôte)

- `ps5-payload-sdk` (compilateur `prospero-clang`) : https://github.com/ps5-payload-dev/sdk
- Rust nightly + `rust-src`, et la couche Rust PS5 : https://github.com/neokuze/ps5-rust
- Les chemins absolus vers le SDK et `ps5-std-rt` sont dans `ps5/cargo-config.toml`
  et `Cargo.toml` (à adapter à votre machine).

## Compilation

```bash
bash ps5/build.sh
# → target/x86_64-sie-ps5-std/release/void_lance (ELF PS5)
```

Le ELF se lance via un loader homebrew (elfldr, port 9021) :
`prospero-deploy -h <IP_PS5> -p 9021 target/x86_64-sie-ps5-std/release/void_lance`

## Architecture du port

- Pas de `winit`/X11 : boucle `ScheduleRunnerPlugin`, présentation vidéo maison.
- Rendu en texture (`RenderTarget::Image`) puis lecture GPU→CPU et affichage.
- Input manette → ressources Bevy.
- Audio : stub (`src/audio_ps5.rs`) ; backend SDL2/`libSceAudioOut` à venir.

## Empaquetage fpkg (étape finale)

Une fois le jeu exécutable : dossier de titre (`eboot.bin` fake-signé + `sce_sys/param.json`
+ assets) puis création d'un `.pkg` debug installable avec un outil comme
https://github.com/BlackBearRevived/ps5-pkgkit.
