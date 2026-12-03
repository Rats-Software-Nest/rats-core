//! Contratos independentes de interface e renderização.

/// Identificação de uma aplicação.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub version: &'static str,
}

/// Efeito de uma atualização sobre o ciclo da aplicação.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Update {
    #[default]
    Idle,
    Draw,
    Exit,
}

/// Lógica compartilhada pelos modos de execução.
pub trait Application {
    type Event;

    fn info(&self) -> AppInfo;
    fn update(&mut self, event: Self::Event) -> Update;
}

/// Erro transferível entre a interface e tarefas de fundo.
pub type Error = Box<dyn std::error::Error + Send + Sync>;

#[cfg(test)]
mod tests {
    #[test]
    fn updates_are_idle_by_default() {
        assert_eq!(super::Update::default(), super::Update::Idle);
    }
}
