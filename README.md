# CapBrujula · Exámenes de conductores profesionales

Aplicación de escritorio y móvil escrita en **Rust** (interfaz con `egui`/`eframe`) para preparar los exámenes oficiales del **Certificado de Aptitud Profesional (CAP)** de España, en las modalidades de **Mercancías** y **Viajeros**.

Réplica el formato oficial del Ministerio de Transportes:

- Simulacro de **103 preguntas** por examen: **100 puntuables + 3 de reserva** (marcadas como "RESERVA · No puntúa").
- **Distribución oficial**: **75 preguntas de la parte común** (Sección 1ª) + **25 de la especialidad** (Sección 2ª mercancías o Sección 3ª viajeros). Siempre sale **al menos una pregunta de cada objetivo** del temario oficial (reparto proporcional con mínimo de 1 por objetivo).
- **Ampliación / promoción**: examen de **25 preguntas** de la nueva especialidad, también con al menos una pregunta de cada objetivo.
- Las 3 preguntas de reserva no puntúan: 2 son de la parte común y 1 de la especialidad.
- Puntuación oficial: **+1** por acierto, **-0,5** por error, **0** en blanco; **mínimo 50 puntos** para aprobar.
- Preguntas extraídas de las secciones 1ª, 2ª y 3ª (formación obligatoria) del banco oficial:
  - **Mercancías**: Sección 1ª (común) + Sección 2ª · **4.993 preguntas**.
  - **Viajeros**: Sección 1ª (común) + Sección 3ª · **4.927 preguntas**.
- También incluye las secciones complementarias 4ª y 5ª para practicar por objetivos.

## Funciones

- **Simulacro oficial** de Mercancías y de Viajeros (103 preguntas aleatorias).
- **Corrección inmediata** (solución y explicación al responder) o **al finalizar** (como el examen real). Se elige antes de empezar cada test.
- **Practicar por objetivos**: elige bloque completo o cualquiera de los 33 objetivos del temario (incluidos los complementarios de mercancías peligrosas, tacógrafo, primeros auxilios, etc.) y 10, 25, 50 o todas las preguntas.
- **Repasar fallos**: guarda las preguntas falladas y permite repasarlas hasta corregirlas.
- **Historial local**: resultados, nota, aciertos/errores/en blanco, tiempo y modo de corrección. Los datos se guardan solo en el dispositivo.
- Revisión completa de respuestas con norma y referencia doctrinal de cada pregunta.
- Navegación rápida entre preguntas, cronómetro y aviso antes de finalizar con preguntas en blanco.
- Interfaz adaptable a ventanas estrechas (móvil) y anchas (escritorio).

Banco de preguntas: 8.655 preguntas oficiales (actualización marzo 2026) incluidas en `data/questions.tsv` (generado desde los ficheros de la carpeta raíz con `python scripts/parse_data.py`).

## Estructura

```
Cargo.toml            Proyecto Rust (lib + bin + configuración Android)
src/main.rs           Entrada de escritorio (Windows, macOS, Linux)
src/lib.rs            Arranque, carpeta de datos local, entrada Android
src/data.rs           Carga del banco de preguntas y objetivos
src/app.rs            Interfaz y lógica del examen
data/questions.tsv    Banco de preguntas ya parseado
scripts/              Utilidades de datos y compilación por plataforma
.github/workflows/    Compilación automática para todas las plataformas
```

## Compilar y ejecutar

Requisitos: [Rust](https://rustup.rs) estable.

```bash
# Windows, macOS o Linux
cargo run --release --bin capbrujula
```

### Windows

```powershell
cargo build --release --bin capbrujula
# Ejecutable: target\release\capbrujula.exe
```

También está compilado y probado en `dist/CapBrujula-Windows-x64.exe`.

El APK de Android (arm64, firmado y verificado) está en `dist/CapBrujula-Android-arm64.apk`.

### macOS

```bash
./scripts/build_macos.sh
# Genera dist/CapBrujula.app
```

### Android

Requisitos: Rust con los targets de Android, JDK 17, Android SDK + NDK, `cargo-apk`.

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo install cargo-apk --locked
./scripts/build_android.sh arm64     # o armv7 / x86_64 / all
# APK firmado: target/release/apk/capbrujula.apk
# (cargo-apk 0.10 puede mostrar un panic después de firmar; el script comprueba que el APK existe)
```

### iOS

Requiere un Mac con Xcode. El mismo código sirve para iOS mediante `winit`/`eframe` y `cargo-mobile2`:

```bash
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
cargo install cargo-mobile2
./scripts/build_ios.sh
# Abre gen/apple con Xcode para firmar y ejecutar en el dispositivo
```

> Nota: iOS y macOS solo se pueden compilar en un Mac. En esta máquina (Windows) se ha compilado y probado el ejecutable de Windows, y se ha compilado y firmado el APK de Android (no se ha ejecutado en un dispositivo o emulador Android). macOS e iOS quedan cubiertos por los scripts y el flujo de GitHub Actions incluido (`.github/workflows/build.yml`).

## Dónde se guardan los datos

- Windows: `%LOCALAPPDATA%\CapBrujula\cap_state.json` (si no se puede escribir, prueba `%APPDATA%`, `%TEMP%` y la carpeta del ejecutable).
- macOS: `~/Library/Application Support/CapBrujula/cap_state.json`.
- Linux: `~/.local/share/CapBrujula/cap_state.json`.
- Android: carpeta de datos interna de la app.
- iOS: `~/Documents/CapBrujula/cap_state.json`.

## Aviso

Las preguntas publicadas por el Ministerio de Transportes tienen exclusivamente efectos informativos y pueden ser revisadas o ampliadas. Esta aplicación es una herramienta de estudio no oficial.

Fuente: [Ministerio de Transportes y Movilidad Sostenible – Exámenes CAP](https://www.transportes.gob.es/transporte-terrestre/examenes-y-formacion/examenes-de-formacion-de-conductores-profesionales-cap)


## Tema claro y oscuro

El inicio tiene un botón con un emoji en la cabecera: 🌙 (pasa a tema claro) o ☀ (pasa a tema oscuro).

Por defecto la app usa el tema del sistema donde se ejecuta (claro u oscuro) y cambia con él. Si pulsas el botón, tu elección se guarda en `cap_state.json` y se aplica al volver a abrir la app.
