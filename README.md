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

```bash
git clone https://github.com/ronellcl/cab
cd cab
cargo build --release
cargo test
```

## Licencia

MIT — haz lo que quieras, pero da crédito.
