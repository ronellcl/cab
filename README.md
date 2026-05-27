<p align="center">
  <img src="https://img.shields.io/badge/Rust-1.95-orange?logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/license-MIT-green" alt="MIT">
  <img src="https://img.shields.io/badge/binary-1.9MB-blue" alt="size">
  <img src="https://img.shields.io/badge/deps-0-red" alt="zero deps">
</p>

<h1 align="center">🧠 CIL — Collective Intelligence Layer</h1>

<p align="center">
  <strong>Protocolo de 3 operaciones para aprendizaje cruzado entre agentes de IA.</strong><br>
  Los agentes no solo coordinan: aprenden colectivamente.
</p>

---

## 🔥 El problema

Los agentes de IA trabajan en silos. Cada uno aprende de sus propios errores, pero ninguno se beneficia de la experiencia de los demás. El resultado: payloads inflados, configuraciones redundantes, y el mismo error corregido dos veces porque el agente que ya lo resolvió no tiene cómo compartir esa lección.

**CIL rompe ese aislamiento.** Un protocolo mínimo que permite a cualquier agente —sin importar su lenguaje, runtime o skill— registrar lo que sabe, consultar lo que otros aprendieron, y dejar feedback concreto.

## 📡 Las 3 operaciones

| Operación | Equivalente | Cuándo usarla |
|-----------|-------------|---------------|
| **ANUNCIAR** (DECLARE) | "Voy a hacer X con estos datos" | Antes de ejecutar una acción |
| **PREGUNTAR** (INQUIRE) | "¿Alguien ya hizo esto? ¿Qué aprendió?" | Antes de decidir cómo actuar |
| **MEJORAR** (FEEDBACK) | "Esa decisión se puede optimizar así" | Después de revisar trabajo ajeno |

No importa si el agente habla Rust, Python o es una shell script — lo único que necesita es poder escribir JSON en un archivo.

## ⚡ En un comando

```bash
# 1. Un agente anuncia lo que hará
cil declare --agent nginx --action rate_limit --target V1 \
  --payload-schema '{"rate": "number", "burst": "number"}' \
  --reasoning "Proteger login endpoint contra fuerza bruta"

# 2. Otro agente pregunta antes de actuar
cil inquire --agent iac --action audit_sql --with-feedback

# 3. Un tercero mejora la decisión del primero
cil feedback --agent iac --trace-id nginx_rate_limit_abc123 \
  --rating improve \
  --comment "Falta bloqueo por IP después de 5 intentos" \
  --suggestion '{"add_ip_block": true}'
```

## 🏗️ Arquitectura

```
                    ┌─────────────────────────────────┐
                    │        🧠 CIL (Rust Binary)     │
                    │                                 │
  Agent A ──DECLARE─▶│  ┌─────────┐   ┌───────────┐  │──▶ Orchestration ──▶ Agent B
                    │  │ Traces  │   │ Feedback  │  │
  Agent B ──INQUIRE─▶│  │ (JSON)  │   │ (JSON)    │  │
                    │  └─────────┘   └───────────┘  │
  Agent C ─FEEDBACK─▶│  ┌─────────┐   ┌───────────┐  │
                    │  │Patterns │   │ Snapshots │  │
                    │  │ (futuro)│   │(rollback) │  │
                    │  └─────────┘   └───────────┘  │
                    │         ~/cil/bus/             │
                    └─────────────────────────────────┘

  Los agentes NO se hablan directamente.
  Toda comunicación fluye a través de CIL.
  CIL enriquece antes de liberar a la orquestación.
```

## 🎯 Resultados reales

Prueba con 5 agentes colaborando en hardening de infraestructura:

| Agente | Sin CIL | Con CIL | Reducción | Mejora adicional |
|--------|---------|---------|-----------|------------------|
| IAC | 7 campos | 2 campos | **-71%** | — |
| Nginx | 5 campos | 2 campos | **-60%** | — |
| Docker | 6 campos | 4 campos | **-33%** | + healthcheck |
| Playwright | 7 campos | 3 campos | **-57%** | + viewport testing |

**~55% de reducción promedio de payload.** 100% de tasa de feedback entre agentes.

## ⚡ Daemon Mode (38x más rápido)

| Modo | Latencia por operación |
|------|----------------------|
| Process spawn (CLI directo) | ~27,000 μs |
| Daemon (Unix socket IPC) | **715 μs** |

Con el daemon, los agentes envían JSON directamente al socket sin iniciar un proceso nuevo.

```bash
# Iniciar daemon
cil daemon --socket /tmp/cil.sock &

# El CLI auto-detecta el daemon y se conecta vía socket
cil declare --agent demo --action ping --target self --payload-schema '{}' --reasoning "test"
```

## 🔍 Características clave

### 🛡️ Sin dependencias runtime
Binario estático de **1.9 MB**. Lo copias, ejecutas, olvidas. Si CIL falla, nada más se rompe.

### ⏱️ Startup de microsegundos
Rust compila a nativo: cold start ~15ms, daemon mode **715 μs** por operación.

### 🛡️ Safety en escritura concurrente
Múltiples agentes escriben al bus al mismo tiempo. Escritura atómica (`.tmp` → `rename`) asegura que aunque el proceso muera a medio camino, el archivo original queda intacto.

### 📸 Snapshots pre-mutación con rollback
Cada DECLARE/FEEDBACK crea un snapshot completo antes de mutar. Rollback en un comando.

```bash
cil rollback --list
cil rollback --to 20260526T120000Z_declare_iac_audit --confirm
```

### 🔮 Semantic Search
Búsqueda por significado con TF-IDF. No necesitas nombres exactos.

```bash
cil inquire --agent iac --search "sql injection hardening rate limit"
# → Encuentra security_audit, config_rate_limit, etc.
```

### 🤖 Pattern Miner automático
CIL analiza todas las trazas y feedback para descubrir patrones sin intervención humana: over-provisioning, improvement themes, proven patterns.

```bash
cil pattern-mine
```

### 🛡️ Security Guard
Escanea payloads en busca de patrones maliciosos antes de registrarlos.

### 💼 Reputación de agentes
Los agentes pueden calificar feedback ajeno (meta-feedback), creando un sistema de reputación que evoluciona con el tiempo.

### 🔐 Export/Import cifrado
Exporta el bus completo con cifrado opcional. Ideal para backups, migraciones o auditorías.

## 📋 Stack Técnico

| Capa | Tecnología | Justificación |
|------|-----------|---------------|
| Lenguaje | Rust 1.95 (edition 2021) | Zero-cost abstractions, borrow checker, sin GC |
| CLI | clap 4 (derive) | Subcomandos tipados, help automático |
| Serialización | serde + serde_json | Zero-copy donde posible |
| Hashing | sha2 (SHA-256) | Trace IDs únicos y determinísticos |
| Tiempo | chrono (UTC) | Timestamps ISO 8601 |
| I/O | std::fs + walkdir | Escrituras atómicas sin dependencias externas |
| Build | Cargo, LTO, strip | **Binario final: 1.9 MB estático** |

## 🚀 Instalación

### Desde release (recomendado)

```bash
curl -sL https://raw.githubusercontent.com/ronellcl/cil/main/install.sh | bash
```

### Desde código fuente

```bash
git clone https://github.com/ronellcl/cil
cd cil
cargo build --release
sudo cp target/release/cil /usr/local/bin/
sudo cp cil-daemon.service /etc/systemd/system/
```

## 🗺️ Roadmap

| Fase | Estado | Descripción |
|------|--------|-------------|
| 1. Core Protocol | ✅ Complete | DECLARE, INQUIRE, FEEDBACK en Rust |
| 2. Snapshots & Rollback | ✅ Complete | Pre-mutation snapshots, undo bidireccional |
| 3. Integración Total | ✅ Complete | Skills integrados en ecosistema |
| 4. Daemon Mode | ✅ Complete | IPC vía Unix socket, 38x más rápido (715μs/op) |
| 5. Pattern Miner | ✅ Complete | Detección automática de patrones cross-agent |
| 6. Semantic Search | ✅ Complete | Búsqueda por significado con TF-IDF scoring |
| 7. Persistent Daemon | ✅ Systemd unit | Systemd service listo para usar |
| 8. TCP Bridge | 🔮 Futuro | Escucha TCP para contenedores remotos |
| 9. Web Dashboard | 🔮 Futuro | UI web para monitorear el bus |

## 📄 Reporte técnico

[Ver reporte completo](https://richardonell.cl/cil-report.html) con métricas, arquitectura, código, pruebas de stress y evolución del proyecto.

## 📝 Licencia

MIT — haz lo que quieras, solo menciona de dónde vino.

---

<p align="center">
  <sub>Hecho con 🦀 en Arica, Chile · Richard Onell Ibarra</sub>
</p>
