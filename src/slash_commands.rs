#[derive(Debug, Clone)]
pub struct SlashCommand {
    pub trigger: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub category: &'static str,
}

pub fn slash_catalog() -> &'static [SlashCommand] {
    &[
        SlashCommand {
            trigger: "/plan",
            label: "/plan",
            description: "Planifica paso a paso con update_steps antes de editar código.",
            category: "Flujo",
        },
        SlashCommand {
            trigger: "/goal",
            label: "/goal",
            description: "Ejecuta una tarea larga y exhaustiva hasta completarla y verificarla.",
            category: "Flujo",
        },
        SlashCommand {
            trigger: "/schedule",
            label: "/schedule",
            description: "Crea o abre una tarea programada (one-off o cron).",
            category: "Automatización",
        },
        SlashCommand {
            trigger: "/learn",
            label: "/learn",
            description: "Extrae el aprendizaje y propone guardarlo como Skill o Rule.",
            category: "Personalización",
        },
        SlashCommand {
            trigger: "/teamwork",
            label: "/teamwork",
            description: "Coordina múltiples subagentes en paralelo para dividir el trabajo.",
            category: "Agentes",
        },
        SlashCommand {
            trigger: "/replica",
            label: "/replica",
            description: "Inicia un flujo clean-room (recon → architect → design → build → test → diff).",
            category: "Skills",
        },
        SlashCommand {
            trigger: "/ls",
            label: "/ls",
            description: "Lista archivos del directorio local sin usar la API.",
            category: "Local",
        },
        SlashCommand {
            trigger: "/read",
            label: "/read",
            description: "Lee un archivo local directamente (/read ruta).",
            category: "Local",
        },
        SlashCommand {
            trigger: "/search",
            label: "/search",
            description: "Busca texto en el workspace sin usar la API (/search texto).",
            category: "Local",
        },
        SlashCommand {
            trigger: "/run",
            label: "/run",
            description: "Ejecuta un comando en el sandbox local (/run cmd).",
            category: "Local",
        },
    ]
}

/// If the input starts with `/` (single token, no space yet), return matching commands.
pub fn filter_slash_commands(input: &str) -> Vec<&'static SlashCommand> {
    let trimmed = input.trim_start();
    if !trimmed.starts_with('/') {
        return Vec::new();
    }
    if trimmed.contains(' ') || trimmed.contains('\n') {
        return Vec::new();
    }
    let query = trimmed.to_lowercase();
    let needle = query.trim_start_matches('/');
    let prefix_matches: Vec<&'static SlashCommand> = slash_catalog()
        .iter()
        .filter(|c| c.trigger.to_lowercase().starts_with(&query))
        .collect();
    if !prefix_matches.is_empty() {
        return prefix_matches;
    }
    slash_catalog()
        .iter()
        .filter(|c| !needle.is_empty() && c.description.to_lowercase().contains(needle))
        .collect()
}

/// Expand high-level slash commands into structured prompt guidance for the agent.
pub fn expand_slash_prompt(input: &str) -> String {
    let trimmed = input.trim();
    if let Some(rest) = trimmed.strip_prefix("/plan") {
        return format!(
            "[Modo /plan] Primero inspecciona los archivos relevantes y crea un plan ordenado usando `update_steps`. No realices cambios destructivos sin planificar.\n\nSolicitud: {}",
            rest.trim()
        );
    }
    if let Some(rest) = trimmed.strip_prefix("/goal") {
        return format!(
            "[Modo /goal] Trabaja de forma exhaustiva, verifica con herramientas y pruebas reales, y reporta el resultado completo.\n\nObjetivo: {}",
            rest.trim()
        );
    }
    if let Some(rest) = trimmed.strip_prefix("/teamwork") {
        return format!(
            "[Modo /teamwork] Divide el problema en subtareas independientes y delega con `invoke_subagent` cuando sea útil.\n\nSolicitud: {}",
            rest.trim()
        );
    }
    if let Some(rest) = trimmed.strip_prefix("/learn") {
        return format!(
            "[Modo /learn] Identifica la convención o flujo resuelto y sugiere una regla `AGENTS.md` o skill `SKILL.md` reutilizable.\n\nContexto: {}",
            rest.trim()
        );
    }
    if let Some(rest) = trimmed.strip_prefix("/replica") {
        return format!(
            "[Modo /replica] Sigue el flujo clean-room: recon → architect → design → build → test → diff (sin copiar código ni marcas propietarias).\n\nObjetivo: {}",
            rest.trim()
        );
    }
    input.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_slash_commands_correctly() {
        let all = filter_slash_commands("/");
        assert!(all.len() >= 8);
        let p = filter_slash_commands("/pl");
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].trigger, "/plan");
        assert!(filter_slash_commands("/plan hola").is_empty());
        assert!(filter_slash_commands("hola mundo").is_empty());
    }

    #[test]
    fn expands_high_level_slash_prompts() {
        let exp = expand_slash_prompt("/plan refactorizar auth");
        assert!(exp.contains("update_steps"));
        assert!(exp.contains("refactorizar auth"));
        assert_eq!(expand_slash_prompt("mensaje normal"), "mensaje normal");
    }
}
