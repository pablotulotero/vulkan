# Vulkan

Fork personalizado de [Warp](https://github.com/warpdotdev/warp). El terminal resultante se llama **Vulkan**.

## Ramas

- `master`: espejo de `upstream/master`. No se commitea nada propio aquí.
- `vulkan`: rama de trabajo con todas las personalizaciones.

## Sincronizar con upstream

```bash
git fetch upstream
git checkout master && git merge --ff-only upstream/master && git push origin master
git checkout vulkan && git merge master   # o `git rebase master`
```

El push a `upstream` está deshabilitado a propósito (`git remote -v`).

## Desarrollo

Ver `AGENTS.md` para los comandos completos. Lo básico (Linux):

```bash
./script/bootstrap        # dependencias de sistema (pide confirmación para sudo)
./script/run              # compila y ejecuta
```

Toolchain: Rust 1.94.0 (fijado en `rust-toolchain.toml`).

## Licencia

Warp es AGPL-3.0 (`LICENSE-AGPL`), con los crates de UI (`warpui`, `warpui_core`) bajo MIT
(`LICENSE-MIT`). Un fork distribuido debe seguir publicando su código fuente bajo AGPL-3.0.
Mantén los avisos de copyright originales.

## Branding

El nombre, logo y marca «Warp» pertenecen a Warp; al renombrar a Vulkan hay que retirar
también su logo/iconos y los enlaces a servicios suyos (updates, telemetría, cuentas, servidor).

## Hecho

- [x] Binario `vulkan`, ID `dev.vulkan.Vulkan`, esquema `vulkan://`, `.desktop`
- [x] Datos propios: `~/.config/vulkan`, `~/.local/share/vulkan`, `~/.local/state/vulkan`, `~/.vulkan`
- [x] Textos de interfaz que se refieren a la propia app (título, menús, bienvenida, salir, ajustes)
- [x] Icono propio (volcán con cráter en «V»), generado por script; sustituye al de Warp
- [x] Features de cuenta/nube fuera de `default` en `app/Cargo.toml` (lista en el comentario sobre `default`)

## Decisiones

- **Se mantiene el login y el agente de IA.** Las peticiones del agente (también con endpoint propio/BYOK)
  pasan por los servidores de Warp, que son quienes llaman al modelo, así que exigen sesión.
  Quitar la cuenta del todo implicaría reescribir el backend del agente.
- Telemetría, crash reporting y autoupdate ya vienen apagados en el canal OSS (`oss.rs`).
- **No se renombran** cadenas de telemetría, errores de servicios de Warp, el plugin de Warp para
  Claude Code, ni el `client_name` OAuth de MCP: describen servicios de Warp o identifican la app ante terceros.
- Las claves de API/endpoint propio viven en el almacén seguro del sistema, ligadas al ID de app:
  hay que volver a introducirlas en Vulkan.

## Pendiente

- [ ] Empaquetado (deb/rpm/arch/appimage, `flake.nix`, macOS/Windows): derivan el nombre de paquete
      quitando el prefijo `warp` de `BINARY_NAME`; con `vulkan` salen nombres incorrectos
- [ ] README (sigue siendo el de Warp)
- [ ] Textos restantes de teams/Drive/billing (features apagadas; no visibles)
- [ ] Lanzador de escritorio local con icono para el binario de desarrollo
