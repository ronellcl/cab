# CAB Protocol Specification v1.0.0

> **CAB** (Collective AI Bridge) — Protocolo mínimo de 3 verbos para que agentes aprendan colectivamente.

---

## Overview

CAB es un middleware que se interpone entre los agentes y la orquestación. Los agentes no se hablan entre sí directamente — todos hablan con CAB, y CAB enriquece los mensajes antes de liberarlos a la orquestación.

```
Agente A ──▶ 🧠 CAB ──▶ Orquestación ──▶ Agente B
                │
                ├─ DECLARE: "Voy a hacer X"
                ├─ INQUIRE: "¿Alguien ya hizo X? ¿Qué aprendieron?"
                └─ FEEDBACK: "Lo de X se puede mejorar así"
```

---

## Los 3 Verbos

### 1. DECLARE — "Voy a hacer esto, y esta es mi razón"

Un agente declara su intención ANTES de ejecutar. No declara los datos reales, solo el esquema (estructura) y el razonamiento.

**Cuándo:** Antes de cualquier acción que involucre a otro agente o recurso compartido.

**Ejemplo (IAC auditando SQL injection en V1):**
```bash
cab declare \
  --agent iac \
  --action audit_sql \
  --target V1 \
  --payload-schema '{"db_host":"string","db_name":"string","connection":"object"}' \
  --reasoning "Auditoría completa de SQLi requiere acceso a cada conexión DB para probar vectores de ataque"
```

**Output:** Un `trace_id` que otros agentes pueden referenciar.

**Campos del trace:**
| Campo | Tipo | Descripción |
|-------|------|-------------|
| `trace_id` | string | ID único generado |
| `agent` | string | Agente que declara |
| `action` | string | Acción a ejecutar |
| `target` | string | Sobre qué/quién |
| `payload_schema` | JSON | Estructura (no datos) del payload |
| `reasoning` | string | Por qué esta decisión |
| `context` | JSON | Contexto adicional (opcional) |
| `session` | string | ID de sesión (opcional) |
| `timestamp` | ISO8601 | Cuándo se declaró |

---

### 2. INQUIRE — "¿Alguien ya pasó por esto?"

Un agente consulta la memoria colectiva ANTES de actuar, para aprender de experiencias previas de otros agentes.

**Cuándo:** Antes de ejecutar cualquier acción. Especialmente antes de acciones costosas o riesgosas.

**Ejemplo (PHP-full-stack antes de aceptar trabajo de IAC):**
```bash
cab inquire \
  --agent php-full-stack \
  --action audit_sql \
  --target V1 \
  --with-feedback
```

**Filtros disponibles:**
- `--action` — tipo de acción
- `--target` — objetivo
- `--agent-filter` — filtrar por agente específico
- `--since` — solo trazas recientes
- `--with-feedback` — incluir anotaciones de otros agentes
- `--patterns` — incluir patrones descubiertos

**Output:** JSON array con trazas coincidentes + (opcional) feedback y patrones.

**Ejemplo de respuesta:**
```json
{
  "traces": [
    {
      "trace_id": "iac_audit_sql_a1b2c3",
      "agent": "iac",
      "action": "audit_sql",
      "target": "V1",
      "payload_schema": {"db_host": "string", "db_name": "string"},
      "reasoning": "Cobertura completa de vectores SQLi",
      "feedback": [
        {
          "agent": "php-full-stack",
          "rating": "improve",
          "comment": "Solo se necesitaba db_host. El resto fue overhead.",
          "suggestion": {"use_only": ["db_host"]}
        }
      ]
    }
  ],
  "patterns": [],
  "query_agent": "php-full-stack",
  "queried_at": "2026-05-26T15:00:00Z"
}
```

---

### 3. FEEDBACK — "Esto se puede mejorar, y así"

Un agente anota la decisión de otro agente después de experimentar sus consecuencias.

**Cuándo:** Después de procesar trabajo originado por otro agente.

**Ejemplo (PHP-full-stack da feedback a IAC):**
```bash
cab feedback \
  --agent php-full-stack \
  --trace-id iac_audit_sql_a1b2c3 \
  --rating improve \
  --comment "El payload incluía credenciales completas. Solo se necesitaba db_host y db_name." \
  --suggestion '{"use_only":["db_host","db_name"]}'
```

**Ratings:**
- `good` — La decisión fue óptima
- `neutral` — Funcionó pero sin mérito especial
- `improve` — Hay una forma mejor, documentada en suggestion

**Campos del feedback:**
| Campo | Tipo | Descripción |
|-------|------|-------------|
| `feedback_id` | string | ID único generado |
| `trace_id` | string | Referencia al DECLARE original |
| `agent` | string | Agente que da feedback |
| `rating` | enum | good / neutral / improve |
| `comment` | string | Explicación humana |
| `suggestion` | JSON | Mejora concreta propuesta |
| `timestamp` | ISO8601 | Cuándo se dio el feedback |

---

## Bus: Estructura de Archivos

```
~/cab/bus/                         # CAB_HOME (configurable)
├── index.json                     # Master index of all traces/feedback/patterns
├── traces/                        # Decision traces (one file per DECLARE)
│   └── {agent}_{action}_{hash}.json
├── feedback/                      # Peer annotations (one file per FEEDBACK)
│   └── {trace_id}_{agent}_{hash}.json
├── patterns/                      # Mined cross-agent patterns (future)
│   └── {yyyy-mm-dd}.json
└── snapshots/                     # Pre-mutation snapshots for rollback
    └── {timestamp}_{label}/
        ├── index.json
        ├── traces/
        ├── feedback/
        └── patterns/
```

---

## Rollback

Cada mutación (DECLARE, FEEDBACK) crea un snapshot automático antes de escribir. Esto permite:

1. **Rollback a cualquier punto** — `rollback.sh --to <snapshot> --confirm`
2. **Safety net** — El rollback mismo crea un snapshot previo (se puede deshacer el rollback)
3. **Máximo 20 snapshots** — Rotación automática para no saturar disco

**Ejemplo:**
```bash
# Ver snapshots disponibles
cab rollback --list

# Volver a un estado anterior
cab rollback --to 20260526T120000Z_declare_iac_audit --confirm

# Deshacer el rollback (restaurar al safety snapshot que se creó)
cab rollback --to 20260526T120500Z_PRE_ROLLBACK_safety --confirm
```

---

## Ciclo de Vida de un Agente con CAB

```
1. INQUIRE  → "¿Alguien ya hizo esto? ¿Qué feedback hay?"
2. DECLARE  → "Voy a hacer esto, con este payload, por esta razón"
3. EJECUTAR → El agente hace su trabajo
4. FEEDBACK → (otro agente) "Esto funcionó, pero se puede mejorar así"
5. INQUIRE  → (próximo agente ve el feedback y ajusta)
```

---

## Integración con Skills Existentes

Para que un skill participe en CAB, debe:

1. **Al inicio de su SKILL.md**, indicar que depende de CAB
2. **Antes de actuar**, llamar `cab inquire` para contexto colectivo
3. **Al decidir**, llamar `cab declare` para registrar la traza
4. **Al recibir trabajo**, llamar `cab feedback` para anotar la decisión del peer

**Ejemplo en SKILL.md de un skill participante:**
```markdown
## CAB Integration

This skill participates in the Collective AI Bridge.

Before any non-trivial action:
1. `cab inquire --agent <my_id> --action <action> --target <target> --with-feedback`
2. `cab declare --agent <my_id> --action <action> ...`
3. After receiving peer work: `cab feedback --agent <my_id> --trace-id <id> ...`
```

---

## Version History

| Version | Date | Changes |
|---------|------|---------|
| 1.0.0 | 2026-05-26 | Initial protocol: DECLARE, INQUIRE, FEEDBACK |
