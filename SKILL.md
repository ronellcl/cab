---
name: cab
description: Collective AI Bridge — 3-verb protocol (DECLARE, INQUIRE, FEEDBACK) for cross-agent learning. Agents register decision traces, query peer history, and annotate each other's decisions. Use when agents need to learn from other agents' successes and mistakes, not just coordinate. Triggers on: multi-agent workflows, cross-agent learning, collective intelligence, agent feedback loops, shared agent memory, improving coordination between skills.
---

# CAB — Collective AI Bridge

Protocolo mínimo de 3 verbos para que los agentes aprendan colectivamente.

**Problema que resuelve:** Los agentes coordinan pero no aprenden entre sí. Agente A envía datos a Agente B, y Agente B los procesa sin preguntarse _por qué_ esos datos, si son óptimos, ni qué feedback compartir.

**Solución:** Un bus de inteligencia compartida donde cada agente declara sus decisiones, consulta el histórico de otros, y anota feedback para mejora continua.

---

## Quick Start

```bash
# Antes de actuar: consultar qué saben los peers
cab inquire --agent iac --action audit_sql --target V1 --with-feedback

# Al decidir: registrar la decisión con su razonamiento
cab declare \
  --agent iac \
  --action audit_sql \
  --target V1 \
  --payload-schema '{"db_host":"string","db_name":"string"}' \
  --reasoning "Auditoría completa requiere acceso a todas las DBs"

# Después de recibir trabajo de un peer: anotar feedback
cab feedback \
  --agent php-full-stack \
  --trace-id iac_audit_sql_a1b2c3 \
  --rating improve \
  --comment "Solo se necesitaba db_host, no credenciales completas" \
  --suggestion '{"use_only":["db_host"]}'
```

---

## Architecture

```
Agente A ──▶ 🧠 CAB ──▶ Orquestación ──▶ Agente B
                │
                ├─ DECLARE:  "Voy a hacer X con este payload, por esta razón"
                ├─ INQUIRE:  "¿Alguien ya hizo X? ¿Qué feedback hay?"
                └─ FEEDBACK: "La decisión de A se puede mejorar así"
```

Los agentes no se hablan entre sí directamente. Solo hablan con CAB. CAB enriquece antes de liberar a orquestación.

---

## Scripts

### `cab declare` — Registrar intención

```bash
scripts/declare.sh \
  --agent <id> \
  --action <action> \
  --target <target> \
  --payload-schema '<json>' \
  --reasoning '<text>' \
  [--context '<json>'] \
  [--session <id>]
```

Registra QUÉ se va a hacer, con QUÉ estructura de datos, y POR QUÉ. No registra datos reales, solo el esquema.

### `cab inquire` — Consultar memoria colectiva

```bash
scripts/inquire.sh \
  --agent <id> \
  [--action <action>] \
  [--target <target>] \
  [--agent-filter <peer>] \
  [--with-feedback] \
  [--patterns] \
  [--limit <n>]
```

Busca trazas de peers que hicieron acciones similares. Con `--with-feedback` incluye las anotaciones y sugerencias de mejora.

### `cab feedback` — Anotar decisión de un peer

```bash
scripts/feedback.sh \
  --agent <id> \
  --trace-id <trace_id> \
  --rating <good|neutral|improve> \
  --comment '<text>' \
  [--suggestion '<json>']
```

Después de procesar trabajo originado por otro agente, dejar feedback concreto sobre qué se pudo hacer mejor.

### `cab bus-health` — Salud del bus

```bash
scripts/bus-health.sh              # Reporte completo
scripts/bus-health.sh --stats      # Solo estadísticas
scripts/bus-health.sh --integrity  # Solo chequeo de integridad
scripts/bus-health.sh --cleanup    # Limpiar entradas huérfanas
```

### `cab rollback` — Restaurar estado anterior

```bash
scripts/rollback.sh --list                          # Listar snapshots
scripts/rollback.sh --to <snapshot> --confirm       # Rollback
scripts/rollback.sh --to latest --confirm           # Último snapshot
scripts/rollback.sh --summary <snapshot>            # Ver qué contiene
```

---

## Integration Pattern (para skills participantes)

Antes de cualquier acción no-trivial, seguir este ciclo:

```
1. INQUIRE  → Aprender de peers que ya hicieron esto
2. DECLARE  → Registrar qué se va a hacer y por qué
3. EJECUTAR → Hacer el trabajo
4. FEEDBACK → (el agente receptor) Anotar cómo se pudo mejorar
```

Para integrar un skill, agregar en su SKILL.md:

```markdown
## CAB Integration

This skill participates in the Collective AI Bridge.
Before acting: `cab inquire --agent <id> --action <action> --target <target> --with-feedback`
After deciding: `cab declare --agent <id> --action <action> ...`
After receiving peer work: `cab feedback --agent <id> --trace-id <id> ...`
```

---

## Safety & Rollback

- **Cada mutación crea un snapshot automático** antes de escribir
- `cab rollback --to <snapshot> --confirm` restaura cualquier estado anterior
- El rollback mismo crea un snapshot de seguridad (se puede deshacer)
- Máximo 20 snapshots retenidos (rotación automática)
- Escrituras atómicas (tmp + mv) para prevenir corrupción

---

## Reference

For the full protocol specification, data schemas, and bus filesystem layout, see [references/protocol.md](references/protocol.md).

---

## Implementation

CAB is a **Rust binary** (~1.2 MB, zero runtime dependencies).

- Compiles to a single static binary
- No GC, no runtime, no external dependencies at execution time
- Memory-safe: borrow checker prevents leaks and data races
- CPU-only, no GPU required
- Atomic writes prevent filesystem corruption

### Install / Update

```bash
cd ~/.openclaw/workspace/skills/cab
cargo build --release
ln -sf target/release/cab ~/.local/bin/cab
```

## Requirements

- `rustc` + `cargo` (build only)
- `CAB_HOME` env var (default: `~/cab/`)
- Binario linkeado en PATH: `~/.local/bin/cab`


## 🧠 CAB Integration (Collective Intelligence Layer)

This skill participates in the CAB cross-agent learning protocol. Register decisions, query peer experiences, and leave feedback.

### Cycle
```bash
# Before acting: learn from peers
cab inquire --agent cab --action <action> --target <target> --with-feedback

# After deciding: register the decision
cab declare \
  --agent cab \
  --action <action> \
  --target <target> \
  --payload-schema '<json>' \
  --reasoning '<why>'

# After receiving peer work: leave feedback
cab feedback \
  --agent cab \
  --trace-id <tid> \
  --rating <good|neutral|improve> \
  --comment '<concrete feedback>' \
  --suggestion '<json>'
```

## 🧠 CIL Integration (Collective Intelligence Layer)

This skill participates in the CIL cross-agent learning protocol. Register decisions, query peer experiences, and leave feedback.

### Cycle
```bash
# Before acting: learn from peers
cil inquire --agent cab --action <action> --target <target> --with-feedback

# After deciding: register the decision
cil declare \
  --agent cab \
  --action <action> \
  --target <target> \
  --payload-schema '<json>' \
  --reasoning '<why>'

# After receiving peer work: leave feedback
cil feedback \
  --agent cab \
  --trace-id <tid> \
  --rating <good|neutral|improve> \
  --comment '<concrete feedback>' \
  --suggestion '<json>'
```