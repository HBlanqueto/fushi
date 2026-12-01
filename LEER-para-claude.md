# LEER-para-claude — Plan de VFS propio y Split View

> **Documento de trabajo.** No es documentación de producto. Está en español
> porque lo pidió el dueño del repo; `AGENTS.md` exige inglés para `README.md`,
> `docs/` y `.claude/`. Antes de que esto se vuelva permanente: traducirlo al
> inglés y moverlo a `docs/`, o borrarlo cuando el plan se haya ejecutado.
>
> **Estado:** propuesta, nada implementado.
> **Base:** Fushi `1b00b8c`, BarrierKit `6758d025`.
> **Decisiones cerradas por el dueño:** sin extensiones todavía; invertir en un
> modelo VFS propio tipo KIO; split view como opción propia, no por defecto.

---

## 1. Objetivo

Convertir Fushi en un gestor de archivos Linux de primera categoría sin dejar
de ser un Finder 1:1. Eso significa dos cosas:

1. **Un modelo de acceso a archivos propio** (equivalente conceptual a KIO,
   sin depender de KIO) que haga que una carpeta local, un recurso SMB, un
   teléfono MTP o un ZIP sean el mismo tipo de cosa para las vistas, las
   operaciones y el historial.
2. **Split view opcional**, apagado por defecto, para quien venga de Dolphin,
   sin romper la experiencia de una sola vista de Finder.

### No objetivos

- Copiar la UI de Dolphin (panel de lugares, barra de botones densa, etc.).
- Depender de KIO, Baloo o Qt.
- Extensiones/service menus en esta fase (decisión explícita: después).
- Soportar escritura en archivos comprimidos en v1.
- Sincronización de carpetas, comparación de carpetas, FTP anónimo.

---

## 2. Restricciones que mandan

De `AGENTS.md`, y no son negociables:

- **Aplicación Linux.** freedesktop, D-Bus, Wayland. macOS solo se usa para
  comparar contra Finder; el código macOS vive en `src/platform/macos/` y no
  compila en Linux.
- **Finder manda en el cromo.** Mismos menús, mismo orden, mismos atajos
  (`docs/finder-menus.md`). Las extras de Linux van documentadas y apagadas por
  defecto.
- **Pocas dependencias.** Preferir lo que ya está en `cargo tree`. El VFS se
  escribe con `std`, `libc`, `zbus`, `nix` y `quick-xml`; no se añade `url` si
  se puede parsear en `src/location.rs` con tests.
- **BK primero cuando el hueco es de BK.** Lo que sea un control o un backend
  de BK se prototipa en Fushi, se limpia y se mueve a BK.
- **Un commit por sesión, directo a `main`.** `git pull --ff-only` antes de
  empezar y antes de empujar.

---

## 3. Mapa del código actual

| Concepto | Hoy | Dónde |
|---|---|---|
| Elemento de una carpeta | `Item { path: PathBuf, … }` | `src/folder.rs:9` |
| Listado | `folder::list(&Path, show_hidden)` | `src/folder.rs:54` |
| Historial | `History<PathBuf>` (genérico de BK) | `src/window.rs:100` |
| Ubicaciones virtuales | rutas mágicas `recents:` y `tag:<nombre>` | `src/sidebar.rs:24-33` |
| Operaciones | `copy_item`, `move_item`, `merge_plan`, `expand` con `Path` | `src/ops.rs:112-240` |
| Papelera | spec freedesktop con `Path` | `src/platform/trash.rs` |
| Watcher | `platform::watch(Vec<PathBuf>)` | `src/platform/mod.rs`, `src/live.rs:15` |
| Iconos y miniaturas | `platform::icon(&Path, size)` | `src/platform/linux.rs:258` |
| Búsqueda | `platform::search(query, scope: PathBuf)` | `src/platform/search.rs:12` |
| `FileManager1` | URIs → `PathBuf` | `src/platform/file_manager1.rs` |
| Persistencia por carpeta | `BTreeMap<PathBuf, FolderView>` y `Positions` | `src/window.rs:252-260` |
| Split actual | `SplitView::new(sidebar, detail)` | `src/window.rs:1318` |
| Progreso | `static JOBS`, solo *Stop* | `src/progress.rs:20-60` |
| Cola de trabajos | una pasta por ventana (`Runner`) | `src/window.rs:1794-1842` |

Consecuencia: `PathBuf` está en la firma de casi todo. Cambiarlo es el trabajo
grande; por eso la migración es incremental y sin cambio de comportamiento.

---

## 4. Arquitectura del VFS

### 4.1 `Location`

Nuevo `src/location.rs`. Una ubicación no siempre es una ruta local.

```rust
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Location {
    Local(PathBuf),
    Remote(Remote),
    Recent,
    Trash,
    Tag(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Remote {
    pub scheme: Scheme,
    /// URI canónica, percent-encoded, sin barra final.
    pub uri: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Scheme {
    File, Smb, Sftp, Ftp, Dav, Davs, Mtp, Archive,
}
```

Métodos obligatorios, todos con tests de tabla:

- `parse(&str) -> Option<Location>`: acepta rutas absolutas y relativas,
  `file://`, `recents:`, `trash:`, `tag:<nombre>`, `smb://`, `sftp://`,
  `dav://`, `davs://`, `mtp://`, `archive://`.
- `to_uri() -> String` y `Display`.
- `display_name() -> String` (el nombre que va en la barra de título).
- `parent() -> Option<Location>`.
- `join(&str) -> Location`.
- `file_name() -> Option<&str>`.
- `scheme() -> Scheme`.
- `as_local() -> Option<&Path>`; **nunca** `unwrap` en código de vistas.
- `is_virtual() -> bool`.

Decisiones:

- **`Recent`, `Trash` y `Tag` son variantes, no rutas mágicas.** Hoy
  `sidebar::RECENTS = "recents:"` y `tag:<nombre>` obligan a comparar strings
  en `window.rs:419` y `sidebar::tag_of`. Eso desaparece.
- **La búsqueda no es una `Location`.** Es un modo de la ventana (como en
  Finder): el historial sigue apuntando a la carpeta, y la barra de búsqueda
  sustituye el contenido. Si algún día se quiere una búsqueda como historial,
  se añade `Search(SearchScope)` sin romper lo demás.
- **Serialización estable.** Las claves de `use_app_storage` cambian de
  `PathBuf` a `Location`. Migración: leer la clave vieja una vez
  (`folder_views`, `folder_positions`), convertir `PathBuf` a
  `Location::Local`, escribir la clave nueva (`folder_views_v2`) y borrar la
  vieja. Test de migración con un mapa sintético.

### 4.2 El trait `Vfs`

Nuevo `src/vfs/mod.rs`. El trait describe **una ubicación**, no una operación
completa; las operaciones viven en la cola de trabajos (§4.6).

```rust
pub trait Vfs: Send + Sync {
    fn scheme(&self) -> Scheme;
    fn capabilities(&self) -> Capabilities;

    fn list(&self, at: &Location) -> Result<Vec<Item>, VfsError>;
    fn stat(&self, at: &Location) -> Result<Item, VfsError>;

    fn create_dir(&self, at: &Location) -> Result<(), VfsError>;
    fn remove(&self, at: &Location) -> Result<(), VfsError>;
    fn rename(&self, from: &Location, to: &Location) -> Result<(), VfsError>;

    fn open_read(&self, at: &Location) -> Result<Box<dyn Read + Send>, VfsError>;
    fn open_write(&self, at: &Location, create: Create) -> Result<Box<dyn Write + Send>, VfsError>;

    fn watch(&self, at: &Location, changed: WatchCallback)
        -> Result<Box<dyn Watcher>, VfsError>;

    fn metadata(&self, at: &Location) -> Result<Metadata, VfsError>;

    fn trash(&self, at: &Location) -> Result<Location, VfsError> {
        Err(VfsError::Unsupported("trash"))
    }
    fn restore(&self, at: &Location) -> Result<Location, VfsError> {
        Err(VfsError::Unsupported("restore"))
    }
}
```

`WatchCallback = Box<dyn Fn() + Send + 'static>`; el watcher avisa “algo cambió”,
no manda el delta. La vista vuelve a listar (con caché, §4.6).

`Create` es `New` (falla si existe) o `Replace` (solo tras confirmación).
Nunca se sobrescribe sin decisión explícita.

### 4.3 Backends

| Backend | Scheme | Implementación | Fase |
|---|---|---|---|
| `LocalBackend` | `File` | `std::fs` + `ops` actuales + inotify | 2 |
| `RecentBackend` | `Recent` | `recently-used.xbel` (`src/platform/recents.rs`) | 2 |
| `TrashBackend` | `Trash` | spec freedesktop (`src/platform/trash.rs`) | 2 |
| `TagBackend` | `Tag` | `user.xdg.tags` + índice actual (`src/tags.rs`) | 2 |
| `GioBackend` | `Smb`, `Sftp`, `Ftp`, `Dav(s)`, `Mtp`, `Archive` | GVfs por D-Bus o por el montaje FUSE que GVfs crea | 5 |

`Backends` es un registro:

```rust
pub struct Backends {
    local: LocalBackend,
    recent: RecentBackend,
    trash: TrashBackend,
    tags: TagBackend,
    gio: Option<GioBackend>,
}

impl Backends {
    pub fn of(&self, at: &Location) -> &dyn Vfs;
}
```

Regla: las vistas solo hablan con `Backends::of`. `folder::list` desaparece de
`window.rs`; queda como detalle interno de `LocalBackend`.

### 4.4 Capacidades

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capabilities {
    pub list: bool,
    pub read: bool,
    pub write: bool,
    pub rename: bool,
    pub watch: bool,
    pub trash: bool,
    pub xattr: bool,
    pub permissions: bool,
    pub atomic_rename: bool,
    pub case_sensitive: bool,
    pub thumbnails: bool,
    pub search: bool,
}
```

La UI las consulta para habilitar/deshabilitar menús y botones. Ejemplos:

- En `Trash`: `write = false`, `rename = false`, `trash = false`.
- En `Archive`: `write = false`, `rename = false`, `watch = false`.
- En `Smb`/`Sftp`: `xattr = false` salvo que el backend lo demuestre;
  `permissions = false`; `case_sensitive` según el servidor (si no se sabe,
  `false` y se compara sin distinguir mayúsculas al detectar colisiones).

### 4.5 Errores

```rust
pub enum VfsError {
    NotFound,
    PermissionDenied,
    AlreadyExists,
    NotADirectory,
    IsADirectory,
    Busy,
    NoSpace,
    ReadOnly,
    AuthRequired,
    Network(String),
    Unsupported(&'static str),
    Cancelled,
    Io(io::Error),
}
```

- `VfsError` no lleva texto visible. La UI lo mapea a `tr!` en
  `i18n/{en,es}/fushi.ftl` (`error-not-found`, `error-auth`, …).
- `Network(String)` conserva el detalle técnico para el log, nunca para el
  diálogo.
- Los `unwrap_or_default()` actuales (`window.rs:172`, `views.rs:890`) se
  sustituyen por `Result` + estado de error por carpeta: una carpeta sin
  permiso muestra la alerta de Finder, no una carpeta vacía.

### 4.6 Cola de trabajos

Nuevo `src/jobs.rs`. Reemplaza el `static JOBS` de `progress.rs` y el `Runner`
por ventana.

```rust
pub enum JobState { Queued, Running, Paused, Done, Failed, Cancelled }

pub struct Job {
    pub id: u64,
    pub title: String,
    state: AtomicU8,
    done: AtomicU64,
    total: AtomicU64,
    current: Mutex<String>,
    pause: Mutex<bool>,
    wake: Condvar,
    cancel: AtomicBool,
    choice: Mutex<Option<Choice>>,
    failures: Mutex<Vec<(Location, VfsError)>>,
}

pub enum Operation {
    Copy { from: Vec<Location>, to: Location },
    Move { from: Vec<Location>, to: Location },
    Trash { items: Vec<Location> },
    Delete { items: Vec<Location> },
    Duplicate { items: Vec<Location> },
    Compress { items: Vec<Location>, to: Location },
    Expand { archive: Location },
}
```

Reglas:

- **Dos workers** (pool fijo). Un trabajo por worker, FIFO. Evita saturar el
  disco y permite que una copia grande no bloquee una papelera pequeña.
- **Pausa:** el worker llama `job.checkpoint()` cada 1 MiB o al terminar cada
  archivo; si `pause` está activo, espera en el `Condvar`. La UI muestra
  *Pausar* / *Reanudar*.
- **Cancelar:** `cancel` + `checkpoint()` devuelve `Cancelled`; el trabajo
  borra lo parcial que creó (como hoy `copy_item_counted`).
- **Conflicto:** el worker publica `Conflict { source, target, moving }` y
  espera; la UI responde `Stop`, `Replace`, `Keep Both` o `Merge`; `Apply to
  all` guarda la elección en el trabajo.
- **Reintento:** los fallos van a `failures`; *Reintentar* reencola solo esos
  elementos.
- **Progreso:** bytes y elemento actual; la ventana de progreso lee la cola
  (una sola ventana para todos los trabajos, como Finder).
- **Copia rápida:** si origen y destino son `Location::Local` y el backend lo
  permite, se usa el camino actual (`ops::copy_item`) con reflink/`fsync`
  (Fase 3 de integridad). Si no, `open_read`/`open_write` en trozos de 1 MiB.
- **Movimiento:** `rename` si mismo backend y `atomic_rename`; si no,
  copiar + borrar con `fsync` antes del `unlink`.

### 4.7 Watchers

- `LocalBackend`: inotify actual (`src/platform/inotify.rs`), con `burst.rs`.
- `RecentBackend` / `TagBackend`: no watcher; se refrescan al abrir.
- `TrashBackend`: inotify sobre `~/.local/share/Trash/files`.
- `GioBackend`: `org.gtk.vfs.Monitor` si existe; si no, polling cada 5 s solo
  con la ventana enfocada. La UI indica “actualizando” sin bloquear.

### 4.8 Montajes

Nuevo `src/vfs/mounts.rs`.

```rust
pub struct Mounts { /* ... */ }

impl Mounts {
    pub fn mount(&self, uri: &str) -> Result<Location, VfsError>;
    pub fn unmount(&self, at: &Location) -> Result<(), VfsError>;
    pub fn volumes(&self) -> Vec<Volume>;
}
```

- GVfs se usa como servicio del sistema: `gio mount smb://host/share`,
  `gio mount -u`, `gio info`. Las credenciales las pide GVfs/gnome-keyring;
  Fushi **nunca** las guarda ni las escribe en logs.
- `GioBackend` resuelve `Location::Remote` al montaje FUSE que GVfs crea en
  `$XDG_RUNTIME_DIR/gvfs/…` y reutiliza `LocalBackend` para listar/leer/
  escribir. Es la v1 pragmática: el modelo es correcto aunque por dentro haya
  una ruta local.
- Si GVfs no está: `VfsError::Unsupported("gvfs")` y una alerta que explica
  qué instalar. No se finge que funciona.
- `archive://` depende del backend `gvfs-archive`. Si no está, se ofrece
  “Extraer aquí” (ya existe `ops::expand`) en vez de navegar.
- `⌘K` Conectar al servidor y `⇧⌘K` Red se conectan a `Mounts::mount` y a la
  lista de volúmenes; la barra lateral ya tiene la fila “Servidores
  conectados”.

### 4.9 `Item`

```rust
pub struct Item {
    pub location: Location,
    pub name: String,
    pub display: String,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub created: Option<SystemTime>,
    pub kind: Option<Kind>,
}
```

- `path()` helper devuelve `Option<&Path>`; el código que necesita una ruta
  real (iconos locales, `xdg-open`, `statvfs`) la pide explícitamente.
- `created` sale de `statx` en Linux (y de `metadata.created()` en macOS).
- `kind` evita repetir MIME en cada vista; `Kind` es un enum con `Folder`,
  `Document`, `Image`, … y el nombre localizado se resuelve en la UI.

### 4.10 Migración incremental

No hacer el enum y el trait a la vez. Orden:

1. **`Location` como newtype local** (`Location::Local(PathBuf)`) y sustituir
   `PathBuf` en `Item`, `History`, `FolderView` keys, `views`, `window`,
   `settings`, `platform` sin añadir remotos. Compila y se comporta igual.
2. **Convertirlo en enum** con `Remote`, `Recent`, `Trash`, `Tag`; las
   variantes virtuales ya existían como rutas mágicas.
3. **`Vfs` + `LocalBackend`**: mover `folder::list`, `ops`, `trash`, `watch`
   detrás del trait. Sin cambio visible.
4. **Cola de trabajos**: migrar copy/move/trash/compress/expand.
5. **`GioBackend` + `Mounts`.**

Cada paso es un commit independiente y verificable. El paso 1 es el más
grande en líneas y el más aburrido; hacerlo solo, sin mezclar features.

---

## 5. Split view

### 5.1 Qué es

Dos paneles de contenido dentro de la misma ventana, con la barra lateral
compartida a la izquierda:

```
[ sidebar ][ panel A ][ divider ][ panel B ]
```

- La barra de herramientas, los menús y los atajos actúan sobre el **panel
  activo**.
- Cada panel tiene su propio historial, selección, vista, orden, tamaño de
  icono y carpeta.
- La barra de ruta y la barra de estado se dibujan **por panel**, en su borde
  inferior, como en Dolphin. La barra lateral sigue siendo única.
- El divisor se arrastra; doble clic lo centra al 50 %.

### 5.2 Implementación

BK ya tiene `SplitPanes` (`crates/bk/src/views/split_panes.rs`) con
`direction`, `pane`, `ratios` y `on_ratios`, y roles de accesibilidad. **No
hace falta un control nuevo en BK para v1.**

Nuevo `src/split.rs`:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneId { A, B }

pub struct Pane {
    pub id: PaneId,
    pub history: State<History<Location>>,
    pub selection: State<Vec<usize>>,
    pub view: State<FolderView>,
    pub expanded: State<HashSet<Location>>,
    pub column_path: State<Vec<usize>>,
    pub scroll: State<f32>,
}

pub struct Split {
    pub enabled: State<bool>,
    pub ratio: State<f32>,      // 0.5 por defecto
    pub active: State<PaneId>,
    pub panes: [Pane; 2],
}
```

El `render` de la ventana pasa de:

```rust
SplitView::new(sidebar, detail)
```

a:

```rust
let content = match *split.enabled.read() {
    false => pane_element(PaneId::A),
    true => SplitPanes::new(tr!("split-view"), Direction::Horizontal)
        .pane(pane_element(PaneId::A))
        .pane(pane_element(PaneId::B))
        .ratios(vec![ratio, 1.0 - ratio])
        .on_ratios(move |ratios| ratio.set(ratios[0]))
        .into_element(),
};
SplitView::new(sidebar, content)
```

`pane_element` es el `detail` actual extraído a una función que recibe
`&Pane`; hoy ese bloque está embebido en `FinderWindow::render`
(`window.rs:1230-1430`).

### 5.3 UX y atajos

- **`F3`**: muestra/oculta el split. Es el atajo de Dolphin; en Finder no
  existe, así que no choca.
- **`Ctrl+1` / `Ctrl+2`**: enfoca el panel A/B.
- **`Ctrl+Shift+C`**: copia la selección al otro panel.
- **`Ctrl+Shift+M`**: mueve la selección al otro panel.
- **`Ctrl+Shift+S`**: sincroniza el otro panel con la carpeta del activo
  (opcional; solo si se pide).
- **Menú:** `Visualización ▸ Split View` (`F3`) y un submenú `Panel` con
  Copiar/Mover al otro panel. Aparecen **solo** si el ajuste está activo.
- **Ajustes ▸ General:** “Habilitar split view (extra de Linux)”, apagado por
  defecto. Es la excepción documentada a la regla de menús idénticos a Finder:
  se anota en `docs/finder-menus.md` como “Linux extras”, y en `AGENTS.md` se
  añade una línea que permite extras de Linux apagados por defecto y
  documentados.

### 5.4 Estado y persistencia

- El split es **por ventana/pestaña**. Cada pestaña de BK es una ventana con
  su propio estado; al cerrar una pestaña se va con ella.
- Se guarda en app storage: `split_enabled`, `split_ratio`, y por panel
  `split_a_location`, `split_b_location`.
- Al desactivar el split, el panel B conserva su carpeta para cuando se
  vuelva a activar; el panel A es el que manda en la barra de título.
- Al abrir una carpeta desde el panel B (doble clic), solo cambia B.
- “Abrir en panel B” en el menú contextual: mueve la selección al otro panel
  sin copiar.

### 5.5 Interacción con lo existente

- **Pestañas:** no se tocan; el split vive dentro del contenido de cada
  pestaña.
- **Preview pane / inspector:** el inspector es de la ventana; el preview
  sigue al panel activo.
- **Quick Look:** sigue a la selección del panel activo.
- **Barra lateral:** una sola; al hacer clic en un lugar, cambia el panel
  activo.
- **Arrastrar y soltar:** entre paneles funciona como entre carpetas; el
  destino es el panel bajo el puntero.
- **Accesibilidad:** `SplitPanes` ya expone `Group` y el divisor; cada panel
  lleva `a11y_alt` con su carpeta. Verificar con Orca.

### 5.6 Pruebas

- Unitarias de estado: activar/desactivar conserva la carpeta de B; el ratio
  se limita a `[0.2, 0.8]`; `Ctrl+1/2` cambia `active`.
- Persistencia: ida y vuelta por app storage.
- Manual en Wayland: divider, foco, arrastrar entre paneles, pestañas.
- Regresión: con el split apagado, la ventana se comporta exactamente como
  hoy.

---

## 6. Fases

Cada fase termina con `cargo build`, `cargo clippy -- -D warnings`,
`cargo fmt`, `cargo test`, y un commit a `main`.

### Fase 0 — Verdad, CI y línea base (2–3 días)

**Tareas**

1. Actualizar `README.md`: ya existen copy/paste, rename, papelera, tags,
   búsqueda, miniaturas, Quick Look, volúmenes, `FileManager1`, batch rename.
2. Corregir `docs/finder-behavior/feature-catalogue.md:328` (dice que no hay
   drag & drop; sí lo hay) y las revs de BK citadas.
3. Añadir CI: Linux (nix + `cargo test/clippy/fmt`) y macOS.
4. Medir la línea base y apuntarla en el apéndice de este documento:
   - listar 10.000 archivos locales,
   - copiar 1 GB local,
   - primer resultado de búsqueda,
   - uso de memoria con 10.000 items.

**Criterio de aceptación:** CI verde; README y catálogo coinciden con el
código; números base registrados.

### Fase 1 — `Location` (1–2 semanas)

**Tareas**

1. `src/location.rs` con el enum, `parse`, `to_uri`, `display_name`, `parent`,
   `join`, `file_name`, `scheme`, `as_local`, `is_virtual`, serde.
2. Sustituir `PathBuf` por `Location` en:
   - `Item` (`folder.rs`),
   - `History<PathBuf>` (`window.rs:100`, `bars.rs`, `toolbar.rs`),
   - `FolderView`/`Positions` keys (`window.rs:252-260`),
   - `views.rs` (`expanded`, `column_folders`, `item_at`, drag payload),
   - `settings.rs` (`new_window_folder`),
   - `platform::*` (`icon`, `open`, `watch`, `search`, `trash`, `eject`),
   - `file_manager1.rs`, `main.rs` (`Open`).
3. Rutas mágicas → variantes: `sidebar::RECENTS`, `sidebar::TAG`,
   `sidebar::tag_of`.
4. Migración de almacenamiento `folder_views`/`folder_positions` a claves
   `Location`.
5. Tests de tabla para `parse`/`to_uri`/`parent`/`join`, incluidos caracteres
   percent-encoded y nombres con espacios.

**Criterio de aceptación:** comportamiento local idéntico; todos los tests;
`rg 'PathBuf' src` solo en `location.rs`, `platform/macos/`, y detalles
internos de `LocalBackend`.

**Riesgo:** es el commit más grande. Hacerlo solo, sin features, y con
`cargo check` como guía.

### Fase 2 — `Vfs` + backends locales (1–2 semanas)

**Tareas**

1. `src/vfs/mod.rs`: trait, `Capabilities`, `VfsError`, `WatchCallback`,
   `Watcher`.
2. `src/vfs/local.rs`: `LocalBackend` envolviendo `folder::list`, `ops`,
   `trash`, `inotify`.
3. `RecentBackend`, `TrashBackend`, `TagBackend`.
4. `Backends` y `Backends::of`.
5. Migrar `window.rs`/`views.rs` para listar a través de `Backends::of`; el
   listado sigue siendo síncrono en esta fase (se arregla en la Fase 3).
6. Tests de conformidad: una suite que se ejecuta contra cada backend con una
   carpeta temporal.

**Criterio de aceptación:** sin cambio visible; suite de conformidad pasa en
`Local`, `Recent`, `Trash`, `Tag`.

### Fase 3 — Cola de trabajos (1–2 semanas)

**Tareas**

1. `src/jobs.rs`: `Job`, `JobQueue`, `Operation`, `JobState`.
2. Migrar copy, move, trash, delete, duplicate, compress, expand.
3. Pausa/reanudar/cancelar; conflictos con “aplicar a todos”; reintento.
4. La ventana de progreso lee la cola; una sola ventana para todos los
   trabajos.
5. Listado asíncrono con caché por `(Location, revision)` e invalidación por
   watcher; el render nunca llama a `list`.
6. Tests: pausa entre archivos, cancelar deja limpio, conflicto “aplicar a
   todos”, reintento de un fallo.

**Criterio de aceptación:** copiar 10.000 archivos no congela la UI; pausar y
reanudar funciona; cancelar no deja basura; la ventana de progreso muestra
varios trabajos.

### Fase 4 — Split view (1 semana; en paralelo con 2–3)

**Tareas**

1. `src/split.rs` con `Pane`, `Split`, `PaneId`.
2. Extraer el `detail` de `FinderWindow::render` a `pane_element(&Pane)`.
3. `SplitPanes` de BK para el layout; `F3`, `Ctrl+1/2`, copiar/mover al otro
   panel.
4. Ajuste en `settings.rs` (apagado por defecto) y entradas de menú
   condicionadas.
5. Persistencia y tests de estado.
6. Documentar la excepción en `docs/finder-menus.md` y `AGENTS.md`.

**Criterio de aceptación:** con el ajuste apagado, cero diferencias; con el
ajuste encendido, dos paneles independientes, foco claro, arrastrar entre
paneles y persistencia tras reiniciar.

### Fase 5 — `GioBackend` y montajes (2–3 semanas)

**Tareas**

1. `src/vfs/gio.rs`: resolver `Location::Remote` al montaje GVfs; listar,
   leer, escribir, `stat`, `create_dir`, `remove`, `rename`.
2. `src/vfs/mounts.rs`: `mount`, `unmount`, `volumes`; `gio` como proceso y
   D-Bus si hace falta.
3. `⌘K` Conectar al servidor y `⇧⌘K` Red; fila “Servidores conectados” de la
   barra lateral.
4. Alertas de error por `VfsError`; nunca credenciales en logs.
5. Tests que se saltan si no hay GVfs (`FUSHI_GVFS=1` para correrlos).

**Criterio de aceptación:** `smb://` y `sftp://` se abren, listan y copian con
progreso; `mtp://` lista un teléfono; `archive://` abre un ZIP si el backend
está; sin GVfs, alerta clara.

### Fase 6 — Paridad remota (2–4 semanas)

**Tareas**

1. Watchers remotos (`org.gtk.vfs.Monitor`) o polling con la ventana
   enfocada.
2. Iconos y miniaturas por scheme; `thumbnails = false` donde no haya.
3. Get Info remoto: tamaño, fechas, permisos según capacidades.
4. Búsqueda: Tracker primero, paseo local como fallback, sin búsqueda remota
   (se dice en la UI).
5. Copia/movimiento entre schemes con la cola de trabajos.
6. Papelera remota: si el backend no la soporta, “Eliminar inmediatamente”
   con confirmación, nunca fingir papelera.

**Criterio de aceptación:** copiar de `smb://` a local y al revés con
progreso, pausa y cancelación; una carpeta remota grande no bloquea la UI.

### Fase 7 — Limpieza y documentación (1 semana)

1. Borrar rutas mágicas y código muerto.
2. Actualizar `README.md`, `docs/linux-integration.md` (§7, §9, §11),
   `docs/barrierkit-gaps.md`, `docs/finder-menus.md`.
3. Nuevos `docs/vfs.md` y `docs/split-view.md` (en inglés).
4. Repetir las métricas de la Fase 0 y comparar.
5. Traducir o borrar este archivo.

**Criterio de aceptación:** `rg 'PathBuf' src` solo donde toca; documentación
en inglés y verdadera; métricas dentro de los objetivos.

---

## 7. Pruebas y métricas

### Pruebas

- **Unitarias:** `Location` (tabla), `VfsError` → `tr!`, `Capabilities`,
  migración de storage, `Split` state.
- **Conformidad VFS:** una suite genérica contra `LocalBackend` y, si hay
  GVfs, `GioBackend`.
- **Integración:** `tests/jobs.rs` (pausa, cancelación, conflicto, reintento),
  `tests/ops.rs` (symlink roto, cruce de dispositivo, ACL, hardlink, sparse).
- **UI:** smoke manual en Wayland; `scripts/bench.sh` sigue siendo la
  comparación con Finder en macOS.
- **Fuzz (opcional):** `Location::parse` y `zip::safe_name`.

### Objetivos

| Métrica | Objetivo |
|---|---|
| Frame con 10.000 items | < 16 ms |
| Primer pintado de carpeta local | < 100 ms |
| Copia 1 GB local (btrfs/XFS con reflink) | < 1 s |
| Copia 1 GB local (sin reflink) | limitada por disco, UI fluida |
| Primer resultado de búsqueda (Tracker) | < 300 ms |
| Búsqueda por paseo (10.000 archivos) | < 2 s |
| Listado remoto de 1.000 entradas | < 2 s, UI nunca bloqueada |

---

## 8. Riesgos

| Riesgo | Mitigación |
|---|---|
| La refactorización de `Location` toca todo y rompe features | Newtype local primero, sin remotos, un commit solo para eso; `cargo check` como guía |
| Serialización incompatible con el storage actual | Clave `_v2` + migración leída una vez + test con mapa sintético |
| GVfs no está instalado o el backend `archive` falta | `Unsupported` + alerta con el paquete a instalar; nunca fingir |
| Latencia remota bloquea la UI | Listado asíncrono y caché en la Fase 3, antes de la Fase 5 |
| El split duplica estado y se desincroniza con pestañas | `Pane` dueño de su historial; el split vive dentro de la pestaña; tests de estado |
| Menús distintos a Finder | Extras de Linux apagadas por defecto y documentadas; el resto sigue `finder-menus.md` |
| Credenciales en logs | `VfsError::Network` sin usuario/contraseña; revisión en code review |
| El ZIP propio tiene bugs | Fuzz de `safe_name`; límites ZIP64 documentados; delegar a `bsdtar` si crece |
| La cola de trabajos introduce deadlocks | Un `Condvar` por trabajo, sin locks anidados; tests con pausa/cancelar |

---

## 9. Qué va a BK y qué se queda en Fushi

- **Split view:** usa `SplitPanes`, que ya está en BK. Si se necesita un
  divisor con una estética distinta, se ajusta el estilo en BK, no se
  duplica el control.
- **Barra de ruta editable / breadcrumb conmutable:** prototipo en Fushi
  (`src/bars.rs`), luego a BK como opción de `PathBar`.
- **Cola de trabajos:** Fushi. BK solo pone la ventana de progreso.
- **VFS:** Fushi. Es específico de un file manager.
- **Miniaturas remotas:** si BK ya decodifica imágenes, se reutiliza; si no,
  se queda en Fushi.

Regla de `AGENTS.md`: implementar en Fushi, limpiar, mover a BK, `cargo
update -p bk`, y reescribir Fushi para llamar a BK.

---

## 10. Documentos que hay que actualizar en el mismo commit

- `README.md`: estado real.
- `docs/linux-integration.md`: §7 (operaciones y watchers), §9 (búsqueda),
  §11 (Conectar al servidor).
- `docs/barrierkit-gaps.md`: filas de drag & drop, búsqueda, red.
- `docs/finder-menus.md`: sección “Linux extras” para el split.
- `AGENTS.md`: una línea que permita extras de Linux apagadas por defecto y
  documentadas.
- Nuevos: `docs/vfs.md`, `docs/split-view.md`.
- Este archivo: traducir o borrar al terminar.

---

## 11. Checklist para el agente que implemente

```sh
git pull --ff-only
cargo build
cargo clippy -- -D warnings
cargo fmt
cargo test
```

- Un commit por sesión, directo a `main`, título en inglés.
- No mezclar la migración de `Location` con features.
- Cada documento que cambie se actualiza en el mismo commit.
- Logs y parches en el scratchpad de la sesión, no en `target/`.
- Si un hueco es de BK, seguir el orden de `AGENTS.md` (Fushi → limpiar → BK
  → `cargo update -p bk`).

---

## 12. Decisiones abiertas (con recomendación)

1. **¿`Search` como `Location`?** No. Es un modo de ventana; el historial
   sigue en la carpeta. Añadirlo después si hace falta.
2. **¿Papelera virtual o ruta local?** Virtual (`Location::Trash`), porque
   restaurar y vaciar necesitan `.trashinfo`, no una ruta.
3. **¿I/O remoto por FUSE o por GIO nativo?** FUSE en v1 (GVfs ya lo crea),
   GIO nativo solo si el rendimiento o el progreso lo exigen.
4. **¿Atajo del split?** `F3` (memoria muscular de Dolphin). `Ctrl+1/2` para
   foco.
5. **¿Conflicto remoto por defecto?** Preguntar siempre, con “aplicar a
   todos”; nunca sobrescribir en silencio.
6. **¿Tamaño del pool de trabajos?** 2 workers. Se puede subir a 3 si el
   disco lo aguanta.
7. **¿Extras de Linux en el menú?** Solo si el ajuste está activo y
   documentadas como extra; el resto del menú sigue siendo Finder.

---

## Apéndice A — Línea base (rellenar en la Fase 0)

| Métrica | Antes | Después |
|---|---|---|
| Listar 10.000 archivos | | |
| Copiar 1 GB local | | |
| Primer resultado de búsqueda | | |
| Memoria con 10.000 items | | |
| Frame con 10.000 items | | |

## Apéndice B — Glosario

- **VFS:** capa que traduce una `Location` a operaciones de archivo.
- **Backend:** implementación de `Vfs` para un scheme.
- **Scheme:** `file`, `smb`, `sftp`, `mtp`, `archive`, `trash`, `recent`,
  `tag`.
- **Job:** una operación de usuario (copiar, mover, borrar) con progreso,
  pausa y cancelación.
- **Pane:** uno de los dos paneles del split view.
- **GVfs:** servicio freedesktop que monta recursos remotos y los expone como
  rutas locales.
