<<<<<<< HEAD
# 🧠 CAB — Collective AI Bridge

**Protocolo de 3 verbos para aprendizaje cruzado entre agentes de IA.**

CAB permite que agentes declaren sus decisiones, consulten la experiencia de otros, y dejen feedback — formando una memoria colectiva que trasciende sesiones y skills individuales.

## El Problema

Los agentes coordinan pero no aprenden entre sí. Agente A resuelve un problema, Agente B lo repite porque no hay memoria compartida. Las lecciones se pierden entre sesiones.

## La Solución: 3 Verbos

```
DECLARE  → "Voy a hacer X con este payload, por esta razón"
INQUIRE  → "¿Alguien ya hizo X? ¿Qué feedback hay?"
FEEDBACK → "La decisión de A se puede mejorar así"
```

## Quick Start

```bash
# 1. Instalar
bash install.sh

# 2. Verificar
cab daemon --socket /tmp/cab.sock
cab bus-health

# 3. Declarar una decisión
cab declare \
  --agent cerebro \
  --action fix_config \
  --target nginx-router \
  --payload-schema '{"old":"string","new":"string"}' \
  --reasoning "Error 502 por DNS obsoleto en upstream"

# 4. Consultar experiencia previa
cab inquire \
  --agent cerebro \
  --action fix_config \
  --target nginx-router \
  --with-feedback

# 5. Dejar feedback
cab feedback \
  --agent cerebro \
  --trace-id cerebro_fix_config_abc123 \
  --rating good \
  --comment "DNS dinámico con resolver valid=5s solucionó el 502"
```

## Auto-Hooks (sin fricción)

```bash
source .cab-hooks.sh

# Un solo comando hace INQUIRE + trabajo + DECLARE + FEEDBACK
cab_auto "cerebro" "audit" "V1" \
  "Revisando vectores SQL" \
  "3 críticos encontrados y parchados" \
  "good"
```

## Arquitectura

```
Agente A ──▶ 🧠 CAB ──▶ Orquestación ──▶ Agente B
                │
                ├─ DECLARE:  Registra intención + payload schema + reasoning
                ├─ INQUIRE:  Busca experiencias similares con feedback
                └─ FEEDBACK: Anota calidad + sugerencias de mejora
```

### Componentes

| Componente | Path | Descripción |
|-----------|------|-------------|
| **Daemon** | `src/daemon.rs` | Servicio IPC via Unix socket + TCP opcional |
| **Bus** | `bus/` | Almacenamiento de traces, feedback, patterns |
| **Scripts** | `scripts/` | CLI helpers para declare/inquire/feedback |
| **Hooks** | `.cab-hooks.sh` | Automatización pre/post acción |
| **Web report** | `cab-report.html` | Dashboard web de telemetría |

## Integración con Skills

Cada skill debe incluir en su SKILL.md:

```bash
# Antes de actuar
cab inquire --agent <skill> --action <action> --target <target>

# Después de actuar
cab declare --agent <skill> --action <action> --target <target> \
  --payload-schema '<json>' --reasoning '<por qué>'

# Después de validar
cab feedback --agent <skill> --trace-id <id> \
  --rating good --comment '<resultado>'
```

## Desarrollo
=======
<p align="center">
  <img src="https://img.shields.io/badge/Rust-1.95-orange?logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/license-GPLv3-blue" alt="GPLv3">
  <img src="https://img.shields.io/badge/binary-1.9MB-blue" alt="size">
</p>

<h1 align="center">🚕 CAB — Collective AI Bridge</h1>

<p align="center">
  <strong>Un taxi a la inteligencia colectiva de agentes.</strong><br>
  Protocolo de 3 operaciones para que los agentes de IA aprendan entre sí.
</p>

---

## 🔥 El problema

Los agentes de IA trabajan en silos. Cada uno aprende de sus propios errores, pero ninguno se beneficia de la experiencia de los demás. El resultado: payloads inflados, configuraciones redundantes, y el mismo error corregido dos veces porque el agente que ya lo resolvió no tiene cómo compartir esa lección.

**CAB rompe ese aislamiento.** Un protocolo mínimo que permite a cualquier agente —sin importar su lenguaje, runtime o skill— registrar sus decisiones, consultar el histórico de otros, y dejar feedback concreto para mejora continua.

> "CAB es un taxi: los agentes suben, dejan su carga, y el conocimiento viaja a donde tiene que ir."

## 📡 Las 3 operaciones

| Operación | Equivalente | Cuándo usarla |
|-----------|-------------|---------------|
| **ANUNCIAR** (DECLARE) | "Voy a hacer X con estos datos" | Antes de ejecutar una acción |
| **PREGUNTAR** (INQUIRE) | "¿Alguien ya hizo esto? ¿Qué aprendió?" | Antes de decidir cómo actuar |
| **MEJORAR** (FEEDBACK) | "Esa decisión se puede optimizar así" | Después de revisar trabajo ajeno |

No importa si el agente habla Rust, Python o es una shell script — lo único que necesita es poder escribir JSON en un archivo (o enviarlo por socket).

## ⚡ En un comando

```bash
# 1. Un agente anuncia lo que hará (DECLARE)
cab declare --agent nginx --action rate_limit --target V1 \
  --payload-schema '{"rate": "number", "burst": "number"}' \
  --reasoning "Proteger login endpoint contra fuerza bruta"

# 2. Otro agente pregunta antes de actuar (INQUIRE)
cab inquire --agent iac --action audit_sql --with-feedback

# 3. Un tercero mejora la decisión del primero (FEEDBACK)
cab feedback --agent iac --trace-id nginx_rate_limit_abc123 \
  --rating improve \
  --comment "Falta bloqueo por IP después de 5 intentos" \
  --suggestion '{"add_ip_block": true}'
```

## 🏗️ Arquitectura

```
                    ┌─────────────────────────────────┐
                    │        🚕 CAB (Rust Binary)     │
                    │                                 │
  Agent A ──DECLARE─▶│  ┌─────────┐   ┌───────────┐  │──▶ Orchestration ──▶ Agent B
                    │  │ Traces  │   │ Feedback  │  │
  Agent B ──INQUIRE─▶│  │ (JSON)  │   │ (JSON)    │  │
                    │  └─────────┘   └───────────┘  │
  Agent C ─FEEDBACK─▶│  ┌─────────┐   ┌───────────┐  │
                    │  │Patterns │   │ Snapshots │  │
                    │  │ (miner) │   │(rollback) │  │
                    │  └─────────┘   └───────────┘  │
                    │         ~/cab/bus/              │
                    └─────────────────────────────────┘

  Los agentes NO se hablan directamente.
  Toda comunicación fluye a través de CAB.
```

## 🎯 Resultados reales

Prueba con 5 agentes colaborando en hardening de infraestructura:

| Agente | Sin CAB | Con CAB | Reducción | Mejora adicional |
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
cab daemon &

# El CLI auto-detecta el daemon y se conecta vía socket
cab declare --agent demo --action ping --target self \
  --payload-schema '{}' --reasoning "test"
```

## 🔍 Características clave

### 🛡️ Sin dependencias runtime
Binario estático de **1.9 MB**. Lo copias, ejecutas, olvidas. Si CAB falla, nada más se rompe.

### ⏱️ Startup de microsegundos
Rust compila a nativo: cold start ~15ms, daemon mode **715 μs** por operación.

### ✍️ Escritura atómica concurrente
Múltiples agentes escriben al bus al mismo tiempo. CAB usa `.tmp` → `rename` atómico: aunque el proceso muera a medio camino, el archivo original queda intacto.

### 📸 Snapshots pre-mutación con rollback
Cada DECLARE/FEEDBACK crea un snapshot completo antes de mutar. Rollback en un comando:

```bash
cab rollback --list
cab rollback --to 20260526T120000Z_declare_iac_audit --confirm
```

### 🔮 Semantic Search (TF-IDF)
Búsqueda por significado, no por nombre exacto:

```bash
cab inquire --search "sql injection hardening rate limit"
# → Encuentra security_audit, config_rate_limit, etc.
```

### 🤖 Pattern Miner automático
CAB analiza todas las trazas y feedback para descubrir patrones sin intervención humana: over-provisioning, improvement themes, proven patterns.

```bash
cab pattern-mine
```

### 🛡️ Security Guard
Escanea payloads en busca de patrones maliciosos antes de registrarlos. Si detecta algo sospechoso, delega a herramientas especializadas (clawdbot-security-suite, semgrep, skill-vetter).

### 💼 Reputación de agentes
Los agentes califican feedback ajeno (meta-feedback), creando un sistema de reputación que evoluciona con el tiempo.

### 🔐 Export/Import cifrado
Exporta el bus completo con cifrado opcional (AES-256-GCM). Ideal para backups, migraciones o auditorías.

## 🦀 Stack Técnico

| Capa | Tecnología | Justificación |
|------|-----------|---------------|
| Lenguaje | Rust 1.95 (edition 2021) | Zero-cost abstractions, borrow checker, sin GC |
| CLI | clap 4 (derive) | Subcomandos tipados, help automático |
| Serialización | serde + serde_json | Zero-copy donde posible |
| Hashing | sha2 (SHA-256) | Trace IDs únicos y determinísticos |
| Tiempo | chrono (UTC) | Timestamps ISO 8601 |
| I/O | std::fs + walkdir | Escrituras atómicas sin dependencias externas |
| Build | Cargo, LTO, strip | **Binario final: 1.9 MB estático** |

## 🚕 Instalación

### Desde release (recomendado)

```bash
curl -sL https://raw.githubusercontent.com/ronellcl/cab/main/install.sh | bash
```

### Desde código fuente
>>>>>>> 68b2c8f3eddbeff3d68f0446f482b8866aab22c3

```bash
git clone https://github.com/ronellcl/cab
cd cab
cargo build --release
<<<<<<< HEAD
cargo test
```

## Licencia

MIT — haz lo que quieras, pero da crédito.
=======
sudo cp target/release/cab /usr/local/bin/
sudo cp cab-daemon.service /etc/systemd/system/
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
| 7. Persistent Daemon | ✅ Complete | Systemd service listo para usar |
| 8. TCP Bridge | 🔮 Futuro | Escucha TCP para contenedores remotos |
| 9. Web Dashboard | 🔮 Futuro | UI web para monitorear el bus |

## 📄 Reporte técnico

[Ver reporte completo](https://richardonell.cl/cab-report.html) con métricas, arquitectura, código, pruebas de stress y evolución del proyecto.

## 📝 Licencia

**GPLv3** — Cualquier modificación o redistribución debe liberarse bajo la misma licencia. CAB crece gracias a la comunidad, y la comunidad se beneficia de cada mejora.

## 💬 La frase

> *"Agentes que no comparten conocimiento no son inteligentes, son autómatas repitiendo errores."*

## 🧠 Autor

**Richard Onell Ibarra** — Arica, Chile.
Informático, emprendedor, melómano. Cree en agentes que aprenden colectivamente.

---

<p align="center">
  <sub>🚕 CAB — un taxi a la inteligencia colectiva de agentes · Hecho con 🦀 y ☕ en Arica, Chile</sub>
</p>
>>>>>>> 68b2c8f3eddbeff3d68f0446f482b8866aab22c3
