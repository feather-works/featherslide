//! O agente do MCP: mantém a sessão de apresentação aberta e o arquivo associado.
//! No modo ao vivo, o aplicativo troca a sessão da janela com a do agente durante a chamada da ferramenta.

use std::path::PathBuf;

use featherslide_core::sessao::Sessao;

#[derive(Default)]
pub struct Agente {
    pub sessao: Sessao,
    pub arquivo: Option<PathBuf>,
    /// A sessão é a da janela aberta: o agente edita, mas não troca o documento por outro.
    pub ao_vivo: bool,
    /// Como gravar `slide_salvar` (`None` = `documentos::salvar`). Ao vivo, o app passa a fila das
    /// gravações dele: um salvamento automático mais velho não cobre o que o agente salvou.
    pub salvar: Option<fn(&featherslide_core::modelo::Apresentacao, &std::path::Path) -> Result<(), String>>,
}
