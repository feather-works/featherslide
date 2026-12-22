//! Gestão de apresentações abertas, rascunhos, histórico e locais do usuário.
use crate::localidade::tr;
use crate::app::{FeatherSlideApp, Mensagem};
use crate::registro;
use crate::icones::*;
use crate::tema::*;
use featherslide_core::sessao::Sessao;
use featherslide_io::documentos::{historico, id, ler, listar, pesquisar, salvar};
use featherslide_io::fsdz;
use pelicano::*;
use pelicano::column;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Diálogo "Abrir" de apresentação: "Todas as apresentações" e um filtro por formato lido.
pub(crate) fn dialogo_abrir() -> rfd::AsyncFileDialog {
    rfd::AsyncFileDialog::new()
        .add_filter(tr("Todas as apresentações"), &["fsdz", "pptx", "ppsx", "potx", "pptm", "ppsm", "potm", "odp", "otp"])
        .add_filter(tr("FeatherSlide (*.fsdz)"), &["fsdz"])
        .add_filter(tr("PowerPoint (*.pptx)"), &featherslide_io::documentos::DO_POWERPOINT)
        .add_filter(tr("OpenDocument (*.odp)"), &featherslide_io::documentos::DO_IMPRESS)
}

/// O `.fsdz` que guarda um `.pptx`/`.odp` editado, ao lado dele: se já existe um `.fsdz` com
/// esse nome (outro trabalho da pessoa), um nome livre — `nome (2).fsdz` — em vez de gravar por cima.
pub(crate) fn fsdz_ao_lado(original: &Path) -> PathBuf {
    let destino = original.with_extension("fsdz");
    if !destino.exists() {
        return destino;
    }
    let base = original.file_stem().unwrap_or_default().to_string_lossy();
    (2..)
        .map(|n| original.with_file_name(format!("{base} ({n}).fsdz")))
        .find(|p| !p.exists())
        .expect("algum nome livre")
}

/// Onde o salvamento automático grava: o arquivo da pessoa (um `.pptx`/`.odp` vai para um
/// `.fsdz` ao lado) ou, sem arquivo ainda, o rascunho de recuperação. `true` = arquivo da pessoa.
pub(crate) fn destino_automatico(caminho: Option<&Path>, rascunho: &Path) -> (PathBuf, bool) {
    match caminho {
        Some(p) if featherslide_io::documentos::de_fora(p) => (fsdz_ao_lado(p), true),
        Some(p) => (p.to_path_buf(), true),
        None => (rascunho.to_path_buf(), false),
    }
}

/// Quantos rascunhos a Recuperação mostra antes do "Mostrar todos".
const RECUPERACOES_VISIVEIS: usize = 6;

/// A senha de um pedido de gravação, tirada na thread da janela: senha maior = conteúdo mais novo.
static SENHAS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// A maior senha já gravada em cada caminho. O cadeado também põe as gravações em fila.
static GRAVADAS: std::sync::Mutex<Vec<(PathBuf, u64)>> = std::sync::Mutex::new(Vec::new());

pub(crate) fn senha() -> u64 {
    SENHAS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1
}

/// O erro de uma gravação pulada porque outra, mais nova, já gravou o mesmo arquivo.
pub(crate) const GRAVACAO_PULADA: &str = "um salvamento mais novo já gravou este arquivo";

/// Grava só se nada mais novo já foi gravado em `destino`: o salvamento automático que termina
/// depois de um Ctrl+S não pode pôr a versão velha por cima (perdia as últimas edições).
pub(crate) fn gravar_em_ordem(destino: &Path, senha: u64, gravar: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    let mut gravadas = GRAVADAS.lock().unwrap_or_else(|e| e.into_inner());
    let i = gravadas.iter().position(|(p, _)| p == destino);
    if i.is_some_and(|i| gravadas[i].1 > senha) {
        // Não é "ok": quem pediu não pode se marcar como salvo (outra aba pode ter gravado por cima).
        return Err(GRAVACAO_PULADA.into());
    }
    gravar()?;
    match i {
        Some(i) => gravadas[i].1 = senha,
        None => gravadas.push((destino.to_path_buf(), senha)),
    }
    Ok(())
}

/// O Ctrl+S, o Salvar como e o Salvar cópia: com histórico, na fila das gravações em fundo.
pub(crate) fn salvar_em_ordem(ap: &featherslide_core::modelo::Apresentacao, destino: &Path) -> Result<(), String> {
    gravar_em_ordem(destino, senha(), || salvar(ap, destino).map(|_| ()))
}

/// A gravação em si: no arquivo da pessoa (com histórico) ou no rascunho de recuperação.
fn gravar_pedido(ap: &featherslide_core::modelo::Apresentacao, destino: &Path, no_arquivo: bool, senha: u64) -> Result<(), String> {
    gravar_em_ordem(destino, senha, || {
        if no_arquivo {
            return salvar(ap, destino).map(|_| ());
        }
        let pasta = destino.parent().ok_or_else(|| tr("Pasta do rascunho inválida").to_string())?;
        std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
        fsdz::salvar(ap, destino).map(|_| ())
    })
}

/// O fim de uma gravação em fundo, para anotar no documento que a pediu (achado pelo rascunho).
#[derive(Debug, Clone)]
pub struct Gravacao {
    pub rascunho: PathBuf,
    pub destino: PathBuf,
    pub no_arquivo: bool,
    pub versao: u64,
    pub resultado: Result<(), String>,
    /// O caminho do documento quando a gravação foi pedida.
    pub origem: Option<PathBuf>,
}

pub struct Documento {
    pub sessao: Sessao,
    pub caminho: Option<PathBuf>,
    pub nome: String,
    pub rascunho: PathBuf,
    pub leitura: bool,
    pub auto_versao: Option<u64>,
    pub auto_inicio: Instant,
}

#[derive(Clone, Debug)]
pub enum Acao {
    Painel,
    Voltar,
    EmBranco,
    Abrir(bool),
    Escolhido(Option<PathBuf>, bool),
    Trocar(usize),
    Fechar,
    /// O X de uma aba de documento que não é a ativa.
    FecharAba(usize),
    FecharTodas,
    Reverter,
    Duplicar,
    Renomear,
    RenomearEscolhido(Option<PathBuf>),
    Excluir,
    Confirmar,
    Cancelar,
    Sair,
    Busca(String),
    Pasta,
    PastaEscolhida(Option<PathBuf>),
    Favorito,
    Local(PathBuf),
    Recuperar(PathBuf),
    /// Apaga um rascunho de Recuperação (None: todos).
    Descartar(Option<PathBuf>),
    RecuperacoesTodas,
    Versao(PathBuf),
    Importar,
    ImportarEscolhido(Option<PathBuf>),
}

pub struct Estado {
    pub abertos: Vec<Documento>,
    pub ativo: bool,
    pub leitura: bool,
    pub painel: bool,
    pub busca: String,
    pub pasta: PathBuf,
    pub lista: Vec<PathBuf>,
    pub recuperacoes: Vec<PathBuf>,
    recuperacoes_todas: bool,
    nomes_recuperacoes: std::collections::HashMap<PathBuf, String>,
    pub versoes: Vec<PathBuf>,
    pub pendente: Option<Acao>,
    pub checkpoint: Instant,
}
impl Default for Estado {
    fn default() -> Self {
        Self {
            abertos: Vec::new(),
            ativo: true,
            leitura: false,
            painel: false,
            busca: String::new(),
            pasta: crate::configuracao::pasta_das_apresentacoes()
                .unwrap_or_else(|| PathBuf::from(".")),
            lista: Vec::new(),
            recuperacoes: Vec::new(),
            recuperacoes_todas: false,
            nomes_recuperacoes: Default::default(),
            versoes: Vec::new(),
            pendente: None,
            checkpoint: Instant::now(),
        }
    }
}

/// Rascunhos nunca mudam o arquivo original nem o estado de edição.
pub fn checkpoint(sessao: &Sessao, path: &Path) -> Result<(), String> {
    if !sessao.estado().sujo {
        return Ok(());
    }
    std::fs::create_dir_all(path.parent().ok_or(tr("Pasta do rascunho inválida"))?)
        .map_err(|e| e.to_string())?;
    gravar_em_ordem(path, senha(), || fsdz::salvar(sessao.apresentacao(), path).map(|_| ()))
}

impl FeatherSlideApp {
    /// Abre todos os arquivos recebidos pelo executável, preservando as sessões.
    pub(crate) fn abrir_argumentos(&mut self, args: impl IntoIterator<Item = std::ffi::OsString>) {
        for argumento in args {
            if let Err(e) = self.abrir_documento(PathBuf::from(argumento), false) {
                self.status = e;
            }
        }
    }

    pub(crate) fn guardar_documento(&mut self) {
        if !self.arquivos.ativo {
            return;
        }
        self.sessao.confirmar_previa();
        self.arquivos.abertos.push(Documento {
            sessao: std::mem::take(&mut self.sessao),
            caminho: self.caminho_arquivo.take(),
            nome: std::mem::take(&mut self.nome_arquivo),
            rascunho: self.rascunho.clone(),
            leitura: self.arquivos.leitura,
            auto_versao: self.auto_versao,
            auto_inicio: self.auto_inicio,
        });
        self.arquivos.ativo = false;
    }
    fn ativar_documento(&mut self, doc: Documento) {
        self.sessao = doc.sessao;
        self.caminho_arquivo = doc.caminho;
        self.nome_arquivo = doc.nome;
        self.rascunho = doc.rascunho;
        self.arquivos.leitura = doc.leitura;
        self.auto_versao = doc.auto_versao;
        self.auto_inicio = doc.auto_inicio;
        self.arquivos.ativo = true;
        self.em_tela_inicio = false;
        self.arquivos.painel = false;
        self.limpar_interface_documento();
    }
    pub(crate) fn limpar_interface_documento(&mut self) {
        self.editor_diagrama = None;
        self.ferramentas_texto = None;
        self.pincel = None;
        self.configuracao_slide = None;
        self.cache_quadros.borrow_mut().clear();
        self.editando_id = None;
        self.editando_celula = None;
        self.dados_id = None;
        self.slides_sel.clear();
        self.secoes_recolhidas.clear();
        self.pan = (0.0, 0.0);
        self.previa = None;
        self.menu = None;
        self.revisao = None;
        self.propriedades = None;
        self.reutilizacao = None;
        self.imagem_alt_rascunho.clear();
        self.ir_numero = None;
        self.foco_miniaturas = false;
        self.ortografia = None;
        self.seletor_cor = None;
        self.galeria_layouts = None;
        self.impressao = None;
        self.texto_edicao.clear();
        self.ancora_edicao = None;
        self.painel_selecao = false;
    }
    pub(crate) fn abrir_documento(&mut self, path: PathBuf, leitura: bool) -> Result<(), String> {
        if self
            .caminho_arquivo
            .as_ref()
            .is_some_and(|p| mesmo_arquivo(p, &path))
            && self.arquivos.ativo
        {
            self.arquivos.leitura |= leitura;
            self.arquivos.painel = false;
            self.em_tela_inicio = false;
            return Ok(());
        }
        if let Some(i) = self
            .arquivos
            .abertos
            .iter()
            .position(|d| d.caminho.as_ref().is_some_and(|p| mesmo_arquivo(p, &path)))
        {
            self.trocar_documento(i);
            self.arquivos.leitura |= leitura;
            return Ok(());
        }
        let ap = ler(&path)?;
        self.trocar_sessao(Sessao::nova(ap));
        self.caminho_arquivo = Some(path.clone());
        self.nome_arquivo = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into();
        self.arquivos.leitura =
            leitura || std::fs::metadata(&path).is_ok_and(|m| m.permissions().readonly());
        self.arquivos.painel = false;
        self.em_tela_inicio = false;
        self.pode_continuar = false;
        self.aplicar_dicas();
        self.config.registrar_recente(&path);
        self.status = if self.arquivos.leitura {
            tr("Apresentação aberta somente para leitura")
        } else {
            tr("Apresentação aberta")
        }
        .into();
        Ok(())
    }
    pub(crate) fn trocar_documento(&mut self, i: usize) {
        if i >= self.arquivos.abertos.len() {
            return;
        }
        let doc = self.arquivos.abertos.remove(i);
        self.guardar_documento();
        self.ativar_documento(doc);
    }
    pub(crate) fn salvar_documentos_em_segundo_plano(&mut self, agora: Instant) -> Vec<Task<Mensagem>> {
        if !self.config.auto_salvar {
            return Vec::new();
        }
        let mut pedidos = Vec::new();
        for doc in &mut self.arquivos.abertos {
            let estado = doc.sessao.estado();
            if doc.leitura
                || !estado.sujo
                || doc.auto_versao == Some(estado.versao)
                || agora.saturating_duration_since(doc.auto_inicio).as_secs()
                    < self.config.intervalo.max(1)
            {
                continue;
            }
            let (destino, no_arquivo) = destino_automatico(doc.caminho.as_deref(), &doc.rascunho);
            // Ainda gravando lá: tenta no próximo tique (marcar a versão como tratada a perdia).
            if self.gravando.contains(&destino) {
                continue;
            }
            let versao = estado.versao;
            doc.auto_inicio = agora;
            doc.auto_versao = Some(versao);
            pedidos.push((doc.sessao.apresentacao().clone(), doc.rascunho.clone(), destino, no_arquivo, versao));
        }
        pedidos.into_iter().map(|(ap, r, d, a, v)| self.gravar_em_fundo(ap, r, d, a, v)).collect()
    }

    /// O ponto de recuperação de cada documento alterado, de 30 em 30 s, gravado em fundo.
    pub(crate) fn checkpoints_em_fundo(&mut self) -> Vec<Task<Mensagem>> {
        self.arquivos.checkpoint = Instant::now();
        let mut pedidos = Vec::new();
        if self.arquivos.ativo && !self.arquivos.leitura && self.sessao.estado().sujo {
            pedidos.push((self.sessao.apresentacao().clone(), self.rascunho.clone(), self.sessao.estado().versao));
        }
        for doc in self.arquivos.abertos.iter().filter(|d| !d.leitura && d.sessao.estado().sujo) {
            pedidos.push((doc.sessao.apresentacao().clone(), doc.rascunho.clone(), doc.sessao.estado().versao));
        }
        pedidos.into_iter().map(|(ap, r, v)| self.gravar_em_fundo(ap, r.clone(), r, false, v)).collect()
    }

    /// Grava uma cópia da apresentação numa thread à parte; o fim chega em [`Mensagem::GravadoEmFundo`].
    /// `no_arquivo`: no arquivo da pessoa (com histórico), senão no rascunho de recuperação.
    pub(crate) fn gravar_em_fundo(&mut self, ap: featherslide_core::modelo::Apresentacao, rascunho: PathBuf, destino: PathBuf, no_arquivo: bool, versao: u64) -> Task<Mensagem> {
        if !self.gravando.insert(destino.clone()) {
            return Task::none();
        }
        let senha = senha();
        let origem = if self.rascunho == rascunho { self.caminho_arquivo.clone() } else { self.arquivos.abertos.iter().find(|d| d.rascunho == rascunho).and_then(|d| d.caminho.clone()) };
        // Nos testes, na mesma thread: o mesmo código e a mesma anotação, sem esperar a tarefa.
        if cfg!(test) {
            let resultado = gravar_pedido(&ap, &destino, no_arquivo, senha);
            self.gravado_em_fundo(Gravacao { rascunho, destino, no_arquivo, versao, resultado, origem });
            return Task::none();
        }
        Task::perform(
            async move {
                let d = destino.clone();
                let resultado = tokio::task::spawn_blocking(move || gravar_pedido(&ap, &d, no_arquivo, senha))
                    .await
                    .unwrap_or_else(|e| Err(e.to_string()));
                Gravacao { rascunho, destino, no_arquivo, versao, resultado, origem }
            },
            Mensagem::GravadoEmFundo,
        )
    }

    /// Anota o fim de uma gravação em fundo no documento certo (pode ter trocado de aba no meio).
    pub(crate) fn gravado_em_fundo(&mut self, g: Gravacao) {
        self.gravando.remove(&g.destino);
        let nome: String = g.destino.file_name().unwrap_or_default().to_string_lossy().into();
        let ativo = self.rascunho == g.rascunho;
        if let Err(e) = g.resultado {
            if e != GRAVACAO_PULADA {
                self.status = crate::localidade::trf("Não consegui salvar automaticamente {}: {}", &[&nome, &e]);
            }
            // Tenta de novo no próximo intervalo.
            if ativo {
                self.auto_versao = None;
            } else if let Some(doc) = self.arquivos.abertos.iter_mut().find(|d| d.rascunho == g.rascunho) {
                doc.auto_versao = None;
            }
            return;
        }
        if !g.no_arquivo {
            return;
        }
        registro::registrar(format!("[salvar] salvamento automático concluído: {nome}"));
        let (sessao, caminho, nome_doc) = if ativo {
            (&mut self.sessao, &mut self.caminho_arquivo, &mut self.nome_arquivo)
        } else if let Some(doc) = self.arquivos.abertos.iter_mut().find(|d| d.rascunho == g.rascunho) {
            (&mut doc.sessao, &mut doc.caminho, &mut doc.nome)
        } else {
            return;
        };
        // Um "Salvar como" no meio da gravação já trocou o caminho: o novo fica.
        if *caminho != g.origem {
            return;
        }
        *caminho = Some(g.destino.clone());
        *nome_doc = nome;
        // Editou enquanto gravava: continua "não salvo", e o rascunho fica com o mais novo.
        if sessao.estado().versao == g.versao {
            sessao.marcar_gravado();
            let _ = std::fs::remove_file(&g.rascunho);
        }
    }

    pub(crate) fn checkpoints(&mut self) -> Result<(), String> {
        if self.arquivos.ativo && !self.arquivos.leitura {
            checkpoint(&self.sessao, &self.rascunho)?;
        }
        for doc in &self.arquivos.abertos {
            if !doc.leitura {
                checkpoint(&doc.sessao, &doc.rascunho)?;
            }
        }
        self.arquivos.checkpoint = Instant::now();
        Ok(())
    }
    pub(crate) fn atualizar_arquivos(&mut self) {
        self.arquivos.lista = listar(&self.arquivos.pasta);
        let pasta = crate::configuracao::novo_rascunho()
            .parent()
            .unwrap()
            .to_path_buf();
        let ativos: Vec<_> = self
            .arquivos
            .abertos
            .iter()
            .map(|d| &d.rascunho)
            .chain(self.arquivos.ativo.then_some(&self.rascunho))
            .collect();
        self.arquivos.recuperacoes = listar(&pasta)
            .into_iter()
            .filter(|p| !ativos.contains(&p) && !crate::configuracao::rascunho_de_outra_janela(p))
            .collect();
        // Mais recente primeiro: o rascunho que a pessoa procura costuma ser o último.
        self.arquivos.recuperacoes.sort_by_key(|p| {
            std::cmp::Reverse(std::fs::metadata(p).and_then(|m| m.modified()).ok())
        });
        // Só os que aparecem na lista, e só o cabeçalho: a lista também é montada na abertura do app.
        let visiveis = if self.arquivos.recuperacoes_todas { usize::MAX } else { RECUPERACOES_VISIVEIS };
        self.arquivos.nomes_recuperacoes = self
            .arquivos
            .recuperacoes
            .iter()
            .take(visiveis)
            .map(|path| {
                let nome = fsdz::titulo_e_slides(path)
                    .map(|(titulo, slides)| {
                        if titulo.trim().is_empty() {
                            crate::localidade::trf("Apresentação · {} slides", &[&slides])
                        } else {
                            titulo
                        }
                    })
                    .unwrap_or_else(|_| tr("Rascunho recuperável").to_string());
                (path.clone(), nome)
            })
            .collect();
        self.arquivos.versoes = self
            .caminho_arquivo
            .as_deref()
            .map(historico)
            .unwrap_or_default();
        if let Some(p) = &self.caminho_arquivo {
            if p.exists() {
                self.arquivos.versoes.insert(0, p.clone());
            }
        }
    }
    fn fechar_documento(&mut self) -> Result<(), String> {
        if self.arquivos.ativo && !self.arquivos.leitura {
            checkpoint(&self.sessao, &self.rascunho)?;
        }
        self.arquivos.ativo = false;
        self.arquivos.painel = false;
        if let Some(doc) = self.arquivos.abertos.pop() {
            self.ativar_documento(doc);
        } else {
            self.sessao = Sessao::default();
            self.caminho_arquivo = None;
            self.nome_arquivo = tr("Apresentação sem título").into();
            self.em_tela_inicio = true;
            self.pode_continuar = false;
            self.limpar_interface_documento();
        }
        Ok(())
    }
    pub(crate) fn tratar_arquivos(&mut self, acao: Acao) -> Task<Mensagem> {
        use Acao::*;
        if self.arquivos.pendente.is_some() && !matches!(acao, Confirmar | Cancelar) {
            return Task::none();
        }
        let precisa_confirmar = match &acao {
            Fechar | Reverter => self.arquivos.ativo && self.sessao.estado().sujo,
            FecharTodas | Sair => {
                (self.arquivos.ativo && self.sessao.estado().sujo)
                    || self.arquivos.abertos.iter().any(|d| d.sessao.estado().sujo)
            }
            Excluir => self.caminho_arquivo.is_some(),
            Descartar(_) => true,
            _ => false,
        };
        if precisa_confirmar {
            self.arquivos.pendente = Some(acao);
            self.arquivos.painel = true;
            return Task::none();
        }
        self.executar_arquivo(acao)
    }
    fn executar_arquivo(&mut self, acao: Acao) -> Task<Mensagem> {
        use Acao::*;
        let recuperar = matches!(acao, Recuperar(_));
        let resultado: Result<(), String> = match acao {
            Painel => {
                self.atualizar_arquivos();
                self.arquivos.painel = true;
                Ok(())
            }
            Voltar => {
                self.arquivos.painel = false;
                Ok(())
            }
            EmBranco => {
                let mut nova = Sessao::default();
                let _ = nova.slide_layout("em_branco");
                self.trocar_sessao(nova);
                self.caminho_arquivo = None;
                self.nome_arquivo = tr("Apresentação em branco").into();
                self.arquivos.painel = false;
                self.em_tela_inicio = false;
                Ok(())
            }
            Cancelar => {
                self.arquivos.pendente = None;
                // A lista pode estar velha (um rascunho recuperado enquanto o aviso estava aberto).
                self.atualizar_arquivos();
                Ok(())
            }
            Confirmar => {
                if let Some(a) = self.arquivos.pendente.take() {
                    return self.executar_arquivo(a);
                }
                Ok(())
            }
            Abrir(leitura) => {
                return Task::perform(
                    async move {
                        crate::arquivos::dialogo_abrir()
                            .pick_file()
                            .await
                            .map(|f| f.path().to_path_buf())
                    },
                    move |p| Mensagem::Arquivos(Escolhido(p, leitura)),
                )
            }
            Escolhido(Some(p), leitura) => self.abrir_documento(p, leitura),
            Escolhido(None, _)
            | PastaEscolhida(None)
            | RenomearEscolhido(None)
            | ImportarEscolhido(None) => Ok(()),
            Trocar(i) => {
                self.trocar_documento(i);
                Ok(())
            }
            Fechar => self.fechar_documento(),
            FecharAba(i) if i < self.arquivos.abertos.len() => {
                // Como o Fechar: o que não foi salvo fica preservado em Recuperação.
                let doc = &self.arquivos.abertos[i];
                let r = if doc.leitura { Ok(()) } else { checkpoint(&doc.sessao, &doc.rascunho) };
                if r.is_ok() {
                    self.arquivos.abertos.remove(i);
                }
                r
            }
            FecharAba(_) => Ok(()),
            FecharTodas | Sair => {
                if let Err(e) = self.checkpoints() {
                    self.status = e;
                    return Task::none();
                }
                if matches!(acao, Sair) {
                    crate::mcp_vivo::encerrar();
                    return Task::window(WindowCmd::Exit);
                }
                self.arquivos.abertos.clear();
                self.fechar_documento()
            }
            Reverter => {
                match self
                    .caminho_arquivo
                    .clone()
                    .ok_or(tr("Salve a apresentação antes de reverter").to_string())
                    .and_then(|p| ler(&p))
                {
                    Ok(ap) => {
                        if let Err(e) = checkpoint(&self.sessao, &self.rascunho) {
                            self.status = e;
                            return Task::none();
                        }
                        // O rascunho com as alterações fica para a Recuperação; a versão revertida
                        // ganha outro (senão o próximo salvamento apagava o que prometemos guardar).
                        self.rascunho = crate::configuracao::novo_rascunho();
                        crate::desenho::medir_fontes_do_sistema(&ap);
                        self.sessao = Sessao::nova(ap);
                        self.aplicar_dicas();
                        self.limpar_interface_documento();
                        self.auto_versao = None;
                        self.status = tr("Versão salva restaurada; alterações anteriores preservadas no rascunho").into();
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
            }
            Duplicar => {
                let mut ap = self.sessao.apresentacao().clone();
                // Uma apresentação duplicada é outro documento: novo ID, criação e revisão.
                ap.metadados.identificador = featherslide_core::metadados::novo_identificador();
                ap.metadados.criado_em_utc = featherslide_core::metadados::agora_utc();
                ap.metadados.modificado_em_utc = ap.metadados.criado_em_utc;
                ap.metadados.revisoes = 0;
                ap.metadados.tempo_edicao_segundos = 0;
                ap.metadados.ultimo_autor.clone_from(&ap.autor);
                let nome = format!("{} - cópia", self.nome_arquivo);
                self.trocar_sessao(Sessao::nova(ap));
                self.nome_arquivo = nome;
                self.caminho_arquivo = None;
                self.sessao.marcar_alterado();
                self.arquivos.painel = false;
                self.em_tela_inicio = false;
                Ok(())
            }
            Renomear => {
                if self.arquivos.leitura {
                    Err(tr("Arquivo aberto somente para leitura").into())
                } else {
                    return Task::perform(
                        async {
                            rfd::AsyncFileDialog::new()
                                .set_title(tr("Renomear apresentação"))
                                .add_filter("FeatherSlide", &["fsdz"])
                                .save_file()
                                .await
                                .map(|f| f.path().to_path_buf())
                        },
                        |p| Mensagem::Arquivos(RenomearEscolhido(p)),
                    );
                }
            }
            RenomearEscolhido(Some(p)) => self.renomear_documento(p),
            Excluir => self.excluir_documento(),
            Busca(q) => {
                self.arquivos.busca = q;
                Ok(())
            }
            Pasta => {
                return Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .pick_folder()
                            .await
                            .map(|f| f.path().to_path_buf())
                    },
                    |p| Mensagem::Arquivos(PastaEscolhida(p)),
                )
            }
            PastaEscolhida(Some(p)) | Local(p) => {
                self.arquivos.pasta = p;
                self.atualizar_arquivos();
                Ok(())
            }
            Favorito => {
                let p = self.arquivos.pasta.to_string_lossy().to_string();
                if self.config.favoritos.contains(&p) {
                    self.config.favoritos.retain(|s| s != &p);
                } else {
                    self.config.favoritos.push(p);
                }
                self.config.gravar();
                Ok(())
            }
            Descartar(alvo) => {
                if alvo.is_none() {
                    self.atualizar_arquivos();
                }
                for p in alvo.map_or_else(|| self.arquivos.recuperacoes.clone(), |p| vec![p]) {
                    let _ = std::fs::remove_file(&p);
                }
                self.atualizar_arquivos();
                Ok(())
            }
            RecuperacoesTodas => {
                self.arquivos.recuperacoes_todas = true;
                self.atualizar_arquivos();
                Ok(())
            }
            Recuperar(p) if p == self.rascunho || self.arquivos.abertos.iter().any(|d| d.rascunho == p) || crate::configuracao::rascunho_de_outra_janela(&p) => {
                self.atualizar_arquivos();
                Err(tr("Esse rascunho já está aberto").into())
            }
            Recuperar(p) | Versao(p) => match ler(&p) {
                Ok(ap) => {
                    self.trocar_sessao(Sessao::nova(ap));
                    // Continua no mesmo rascunho (recuperar não deixa uma cópia a mais na lista), com o
                    // nome deste processo: outra janela do app passa a vê-lo como em uso.
                    // Só um `.fsdz`: o ponto de recuperação grava `.fsdz` e não pode cair num `.pptx` guardado.
                    if recuperar && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("fsdz")) {
                        let novo = crate::configuracao::novo_rascunho();
                        self.rascunho = if std::fs::rename(&p, &novo).is_ok() { novo } else { p.clone() };
                    }
                    self.caminho_arquivo = None;
                    self.nome_arquivo = tr("Apresentação recuperada").into();
                    self.sessao.marcar_alterado();
                    self.em_tela_inicio = false;
                    self.arquivos.painel = false;
                    self.status = tr("Recuperada como nova apresentação; use Salvar como").into();
                    Ok(())
                }
                Err(e) => Err(e),
            },
            Importar => {
                return Task::perform(
                    async {
                        crate::arquivos::dialogo_abrir()
                            .set_title(tr("Importar slides"))
                            .pick_file()
                            .await
                            .map(|f| f.path().to_path_buf())
                    },
                    |p| Mensagem::Arquivos(ImportarEscolhido(p)),
                )
            }
            ImportarEscolhido(Some(p)) => {
                ler(&p).and_then(|ap| self.sessao.apresentacao_importar(&ap).map(|_| ()))
            }
        };
        if let Err(e) = resultado {
            self.status = e;
        }
        Task::none()
    }
    /// Se outra aba aberta usa o arquivo `p`.
    pub(crate) fn aberto_em_outra_aba(&self, p: &Path) -> bool {
        self.arquivos.abertos.iter().any(|d| d.caminho.as_deref().is_some_and(|c| mesmo_arquivo(c, p)))
    }

    /// Recusa mexer num arquivo que uma gravação em fundo ainda vai pôr no lugar (ele voltava).
    fn sem_gravacao_em(&self, p: &Path) -> Result<(), String> {
        if self.gravando.iter().any(|g| mesmo_arquivo(g, p)) {
            return Err(tr("Ainda gravando este arquivo; tente de novo em instantes").into());
        }
        Ok(())
    }

    fn renomear_documento(&mut self, mut novo: PathBuf) -> Result<(), String> {
        if self.arquivos.leitura {
            return Err(tr("Arquivo aberto somente para leitura").into());
        }
        let origem = self
            .caminho_arquivo
            .clone()
            .ok_or(tr("Salve a apresentação antes de renomear"))?;
        self.sem_gravacao_em(&origem)?;
        novo.set_extension(origem.extension().unwrap_or_default());
        if novo.exists() {
            return Err(tr("O destino já existe; escolha outro nome").into());
        }
        // Renomeação no mesmo diretório mantém arquivo e histórico juntos, sem cópia parcial.
        if origem.parent().map(|p| p.canonicalize().ok())
            != novo.parent().map(|p| p.canonicalize().ok())
        {
            return Err(tr("Escolha um nome na mesma pasta; use Salvar cópia para outra pasta").into());
        }
        std::fs::rename(&origem, &novo).map_err(|e| e.to_string())?;
        if featherslide_io::documentos::pasta_historico(&origem).exists() {
            if let Err(e) = std::fs::rename(
                featherslide_io::documentos::pasta_historico(&origem),
                featherslide_io::documentos::pasta_historico(&novo),
            ) {
                let _ = std::fs::rename(&novo, &origem);
                return Err(e.to_string());
            }
        }
        self.config.recentes.retain(|p| Path::new(p) != origem);
        self.config.registrar_recente(&novo);
        self.caminho_arquivo = Some(novo.clone());
        self.nome_arquivo = novo
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into();
        self.status = tr("Apresentação renomeada").into();
        self.atualizar_arquivos();
        Ok(())
    }
    fn excluir_documento(&mut self) -> Result<(), String> {
        if self.arquivos.leitura {
            return Err(tr("Arquivo aberto somente para leitura").into());
        }
        let origem = self
            .caminho_arquivo
            .clone()
            .ok_or(tr("A apresentação ainda não tem arquivo"))?;
        self.sem_gravacao_em(&origem)?;
        // Preserva o arquivo em lixeira própria e oferece recuperação pelo painel.
        let pasta = self
            .rascunho
            .parent()
            .ok_or(tr("Pasta de recuperação inválida"))?;
        std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
        // Os bytes do original, com a extensão dele: um `.pptx` convertido para `.fsdz` perdia o que não importamos.
        let extensao = origem.extension().map(|e| e.to_string_lossy().to_lowercase()).filter(|_| featherslide_io::documentos::de_fora(&origem)).unwrap_or_else(|| "fsdz".into());
        let recuperacao = pasta.join(format!("excluida-{}.{extensao}", id()));
        std::fs::copy(&origem, &recuperacao).map_err(|e| e.to_string())?;
        checkpoint(&self.sessao, &self.rascunho)?;
        std::fs::remove_file(&origem).map_err(|e| e.to_string())?;
        self.config.recentes.retain(|p| Path::new(p) != origem);
        self.config.gravar();
        self.caminho_arquivo = None;
        self.nome_arquivo = tr("Apresentação excluída — cópia aberta").into();
        self.status = tr("Arquivo excluído; cópia disponível em Recuperação").into();
        self.atualizar_arquivos();
        Ok(())
    }
    pub(crate) fn barra_documentos(&self) -> Element<'_, Mensagem> {
        if self.arquivos.abertos.is_empty() {
            return Space::new(Length::Shrink, 0).into();
        }
        let rotulo = |nome: &str, leitura: bool, sujo: bool| {
            row![
                icone_apresentar(15.0, "#5f6368"),
                text(format!(
                    "{nome}{}{}",
                    if leitura { tr(" · somente leitura") } else { "" },
                    if sujo { " •" } else { "" }
                ))
                .size(12)
            ]
            .spacing(8)
            .align(Align::Center)
        };
        let fechar = |acao: Acao| {
            button(icone_fechar_janela(12.0, "#5f6368"))
                .padding([2, 3])
                .style(estilo_botao_pequeno(false))
                .on_press(Mensagem::Arquivos(acao))
        };
        let mut linha = row![].spacing(4).align(Align::Center);
        if self.arquivos.ativo {
            linha = linha.push(
                container(row![
                    rotulo(&self.nome_arquivo, self.arquivos.leitura, self.sessao.estado().sujo),
                    fechar(Acao::Fechar),
                ].spacing(6).align(Align::Center))
                .padding([5, 8])
                .style(|_| Style {
                    background: Some(COR_AZUL_FUNDO().into()),
                    text_color: Some(COR_AZUL_ACENTO()),
                    border: Border {
                        color: COR_AZUL_ACENTO(),
                        width: 1.0,
                        radius: [5.0; 4],
                    },
                    ..Default::default()
                }),
            );
        }
        for (i, doc) in self.arquivos.abertos.iter().enumerate() {
            linha = linha.push(
                row![
                    button(rotulo(&doc.nome, doc.leitura, doc.sessao.estado().sujo))
                        .padding([7, 12])
                        .on_press(Mensagem::Arquivos(Acao::Trocar(i)))
                        .style(estilo_botao_pequeno(false)),
                    fechar(Acao::FecharAba(i)),
                ].spacing(0).align(Align::Center),
            );
        }
        container(
            scrollable(linha).scrollbar_track(COR_TRILHO_ROLAGEM()).scrollbar_color(COR_POLEGAR_ROLAGEM()).direction(Direction::Horizontal).scrollbar_width(3),
        )
        .height(Length::Fixed(44.0))
        .padding([4, 10])
        .style(estilo_container_topo)
        .into()
    }
    pub(crate) fn view_arquivos(&self) -> Element<'_, Mensagem> {
        let barra = self
            .barra_da_janela_simples()
            .unwrap_or_else(|| Space::new(Length::Shrink, 0).into());
        let acao = |rotulo: &str, acao: Acao| {
            button(text(rotulo.to_owned()).size(13))
                .padding([9, 14])
                .on_press(Mensagem::Arquivos(acao))
                .style(estilo_botao_secundario)
        };
        if let Some(pendente) = &self.arquivos.pendente {
            let aviso = if matches!(pendente, Acao::Excluir) {
                tr("Excluir o arquivo? Uma cópia será mantida em Recuperação.")
            } else if matches!(pendente, Acao::Descartar(Some(_))) {
                tr("Descartar este rascunho? Ele não poderá ser recuperado.")
            } else if matches!(pendente, Acao::Descartar(None)) {
                tr("Descartar todos os rascunhos de Recuperação? Eles não poderão ser recuperados.")
            } else {
                tr("Há alterações não salvas. Ao continuar, elas serão preservadas em Recuperação.")
            };
            let cartao = container(
                column![
                    text(tr("Confirmar ação")).size(24),
                    text(aviso).size(15),
                    row![
                        Space::new(Length::FILL, Length::Shrink),
                        acao(tr("Cancelar"), Acao::Cancelar),
                        acao(tr("Continuar"), Acao::Confirmar).style(estilo_botao_primario)
                    ]
                    .spacing(10),
                    text(&self.status).size(12).color(COR_TEXTO_MUTED()),
                ]
                .spacing(20),
            )
            .padding(28)
            .max_width(540.0)
            .style(estilo_cartao_arquivos);
            return column![
                barra,
                container(cartao)
                    .width(Length::FILL).height(Length::FILL).center()
                    .style(estilo_fundo_arquivos)
            ]
            .into();
        }
        let menu = |nome: &str, icone, mensagem| {
            button(
                row![icone, text(nome.to_owned()).size(13)]
                    .spacing(12)
                    .align(Align::Center),
            )
            .padding([9, 12])
            .width(Length::FILL)
            .on_press(mensagem)
            .style(estilo_botao_pequeno(false))
        };
        let cinza = "#5f6368";
        let mut lateral = column![
            menu(
                tr("Voltar"),
                icone_voltar(18.0, cinza),
                Mensagem::Arquivos(Acao::Voltar)
            ),
            horizontal_rule(1.0),
            container(text(crate::localidade::tr("Arquivos").to_uppercase()).size(11).color(COR_TEXTO_MUTED())).padding([8, 12]),
            menu(
                tr("Nova apresentação"),
                icone_mais(18.0, cinza),
                Mensagem::NovaApresentacao
            ),
            menu(
                tr("Em branco"),
                icone_novo_slide(18.0, cinza),
                Mensagem::Arquivos(Acao::EmBranco)
            ),
            menu(
                tr("Abrir…"),
                icone_pasta(18.0, cinza),
                Mensagem::Arquivos(Acao::Abrir(false))
            ),
            menu(
                tr("Abrir somente leitura…"),
                icone_apresentar(18.0, cinza),
                Mensagem::Arquivos(Acao::Abrir(true))
            ),
            // Antes dos comandos da apresentação: no fim da lista ficaria escondida pela rolagem.
            menu(
                tr("Enviar opinião…"),
                icone_comentario(18.0, cinza),
                Mensagem::OpiniaoAbrir
            ),
        ]
        .spacing(3);
        if self.arquivos.ativo {
            lateral = lateral.push(horizontal_rule(1.0)).push(
                container(text(tr("APRESENTAÇÃO ATUAL")).size(11).color(COR_TEXTO_MUTED()))
                    .padding([8, 12]),
            );
            for (nome, icone, mensagem) in [
                (
                    tr("Salvar"),
                    icone_salvar(18.0, cinza),
                    Mensagem::Faixa(crate::faixa::FaixaMensagem::Salvar),
                ),
                (
                    tr("Salvar como…"),
                    icone_lapis(18.0, cinza),
                    Mensagem::Faixa(crate::faixa::FaixaMensagem::SalvarComo),
                ),
                (
                    tr("Salvar cópia…"),
                    icone_copiar(18.0, cinza),
                    Mensagem::Faixa(crate::faixa::FaixaMensagem::SalvarCopia),
                ),
                (
                    tr("Duplicar"),
                    icone_duplicar(18.0, cinza),
                    Mensagem::Arquivos(Acao::Duplicar),
                ),
                (
                    tr("Importar slides…"),
                    icone_novo_slide(18.0, cinza),
                    Mensagem::Arquivos(Acao::Importar),
                ),
                (
                    tr("Renomear…"),
                    icone_lapis(18.0, cinza),
                    Mensagem::Arquivos(Acao::Renomear),
                ),
                (
                    tr("Reverter para salva"),
                    icone_desfazer(18.0, cinza),
                    Mensagem::Arquivos(Acao::Reverter),
                ),
                (
                    tr("Excluir…"),
                    icone_excluir(18.0, cinza),
                    Mensagem::Arquivos(Acao::Excluir),
                ),
                (
                    tr("Fechar"),
                    icone_fechar_janela(18.0, cinza),
                    Mensagem::Arquivos(Acao::Fechar),
                ),
                (
                    tr("Fechar todas"),
                    icone_fechar_janela(18.0, cinza),
                    Mensagem::Arquivos(Acao::FecharTodas),
                ),
            ] {
                lateral = lateral.push(menu(nome, icone, mensagem));
            }
        }
        let mut conteudo = column![row![
            column![
                text(tr("Arquivos")).size(30),
                text(tr("Suas apresentações, em um só lugar."))
                    .size(14)
                    .color(COR_TEXTO_MUTED())
            ]
            .spacing(6),
            Space::new(Length::FILL, Length::Shrink),
            acao(tr("Abrir arquivo…"), Acao::Abrir(false)).style(estilo_botao_primario)
        ]
        .align(Align::Center)
        .spacing(16),]
        .spacing(24);
        if self.arquivos.ativo {
            let situacao = if self.arquivos.leitura {
                tr("Somente leitura")
            } else if self.sessao.estado().sujo {
                tr("Alterações não salvas")
            } else {
                tr("Salvo")
            };
            conteudo = conteudo.push(
                container(
                    row![
                        icone_apresentar(24.0, cinza),
                        column![
                            text(tr("EM EDIÇÃO")).size(10).color(COR_TEXTO_MUTED()),
                            text(&self.nome_arquivo).size(15)
                        ]
                        .spacing(4),
                        Space::new(Length::FILL, Length::Shrink),
                        text(situacao).size(12).color(COR_TEXTO_MUTED()),
                    ]
                    .spacing(16)
                    .align(Align::Center),
                )
                .padding(18)
                .width(Length::FILL)
                .style(estilo_cartao_arquivos),
            );
        }
        let favorito = self
            .config
            .favoritos
            .contains(&self.arquivos.pasta.to_string_lossy().to_string());
        let mut lista = column![
            row![
                icone_pasta(22.0, cinza),
                column![
                    text(tr("Neste computador")).size(18),
                    text(self.arquivos.pasta.to_string_lossy().to_string())
                        .size(12)
                        .color(COR_TEXTO_MUTED())
                ]
                .spacing(4),
            ]
            .spacing(12)
            .align(Align::Center),
            row![
                acao(tr("Escolher pasta…"), Acao::Pasta),
                acao(
                    if favorito {
                        tr("Remover favorito")
                    } else {
                        tr("Adicionar favorito")
                    },
                    Acao::Favorito
                ),
            ]
            .spacing(8),
            text_input(tr("Pesquisar nesta pasta"), &self.arquivos.busca)
                .on_input(|q| Mensagem::Arquivos(Acao::Busca(q)))
                .padding([11, 14])
                .size(14),
        ]
        .spacing(14);
        if !self.config.favoritos.is_empty() {
            let mut locais =
                column![text(tr("Favoritos")).size(12).color(COR_TEXTO_MUTED())].spacing(6);
            for local in &self.config.favoritos {
                locais = locais.push(
                    acao(local, Acao::Local(PathBuf::from(local)))
                        .style(estilo_botao_pequeno(false)),
                );
            }
            lista = lista.push(locais);
        }
        let arquivos = pesquisar(&self.arquivos.lista, &self.arquivos.busca);
        lista = lista.push(row![
            text(crate::localidade::trf("{} apresentações", &[&arquivos.len()]))
                .size(12)
                .color(COR_TEXTO_MUTED()),
            Space::new(Length::FILL, Length::Shrink),
            text(crate::localidade::tr("Formato").to_uppercase()).size(10).color(COR_TEXTO_MUTED())
        ]);
        if arquivos.is_empty() {
            lista = lista.push(
                container(
                    column![
                        text(if self.arquivos.busca.is_empty() {
                            tr("Nenhuma apresentação nesta pasta")
                        } else {
                            tr("Nenhum arquivo encontrado")
                        })
                        .size(16),
                        text(tr("Escolha outra pasta ou ajuste a pesquisa."))
                            .size(13)
                            .color(COR_TEXTO_MUTED()),
                    ]
                    .spacing(8),
                )
                .padding([24, 12]),
            );
        }
        for path in arquivos {
            let nome = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            let formato = path
                .extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_uppercase();
            lista = lista.push(horizontal_rule(1.0)).push(
                button(
                    row![
                        container(icone_apresentar(22.0, cinza))
                            .padding(10)
                            .style(estilo_selo_arquivos),
                        text(nome).size(14).width(Length::FILL),
                        text(formato).size(11).color(COR_TEXTO_MUTED()),
                    ]
                    .spacing(14)
                    .align(Align::Center),
                )
                .on_press(Mensagem::Arquivos(Acao::Escolhido(
                    Some(path.clone()),
                    false,
                )))
                .padding([8, 4])
                .width(Length::FILL)
                .style(estilo_botao_pequeno(false)),
            );
        }
        conteudo = conteudo.push(
            container(lista)
                .padding(22)
                .width(Length::FILL)
                .style(estilo_cartao_arquivos),
        );
        if !self.arquivos.recuperacoes.is_empty() {
            let mut recuperacao = column![
                row![
                    icone_relogio(22.0, cinza),
                    text(tr("Recuperação")).size(18),
                    Space::new(Length::FILL, Length::Shrink),
                    acao(tr("Descartar todos"), Acao::Descartar(None))
                        .style(estilo_botao_pequeno(false)),
                ]
                .spacing(10)
                .align(Align::Center),
                text(tr("Retome um rascunho ou abra uma cópia de um arquivo excluído."))
                    .size(13)
                    .color(COR_TEXTO_MUTED()),
            ]
            .spacing(12);
            let total = self.arquivos.recuperacoes.len();
            let mostrar = if self.arquivos.recuperacoes_todas { total } else { RECUPERACOES_VISIVEIS };
            for path in self.arquivos.recuperacoes.iter().take(mostrar) {
                let nome = self
                    .arquivos
                    .nomes_recuperacoes
                    .get(path)
                    .map(String::as_str)
                    .unwrap_or(tr("Rascunho recuperável"));
                recuperacao = recuperacao.push(horizontal_rule(1.0)).push(
                    row![
                        button(
                            row![
                                container(icone_apresentar(22.0, cinza))
                                    .padding(10)
                                    .style(estilo_selo_arquivos),
                                column![
                                    text(nome.to_owned()).size(14),
                                    text(rotulo_versao(path, tr("Rascunho")))
                                        .size(12)
                                        .color(COR_TEXTO_MUTED()),
                                ]
                                .spacing(2)
                                .width(Length::FILL),
                            ]
                            .spacing(14)
                            .align(Align::Center),
                        )
                        .on_press(Mensagem::Arquivos(Acao::Recuperar(path.clone())))
                        .padding([8, 4])
                        .width(Length::FILL)
                        .style(estilo_botao_pequeno(false)),
                        acao(tr("Descartar"), Acao::Descartar(Some(path.clone())))
                            .style(estilo_botao_pequeno(false)),
                    ]
                    .spacing(8)
                    .align(Align::Center),
                );
            }
            if total > mostrar {
                recuperacao = recuperacao.push(horizontal_rule(1.0)).push(
                    acao(&crate::localidade::trf("Mostrar todos ({})", &[&total]), Acao::RecuperacoesTodas)
                        .style(estilo_botao_pequeno(false)),
                );
            }
            conteudo = conteudo.push(
                container(recuperacao)
                    .padding(22)
                    .width(Length::FILL)
                    .style(estilo_cartao_arquivos),
            );
        }
        if !self.arquivos.versoes.is_empty() {
            let mut versoes = column![
                text(tr("Histórico de versões")).size(18),
                text(tr("Abra uma versão salva como cópia."))
                    .size(13)
                    .color(COR_TEXTO_MUTED())
            ]
            .spacing(12);
            for (i, path) in self.arquivos.versoes.iter().enumerate() {
                versoes = versoes.push(
                    acao(
                        &rotulo_versao(
                            path,
                            if i == 0 {
                                tr("Versão salva atual")
                            } else {
                                tr("Versão anterior")
                            },
                        ),
                        Acao::Versao(path.clone()),
                    )
                    .width(Length::FILL)
                    .style(estilo_botao_pequeno(false)),
                );
            }
            conteudo = conteudo.push(
                container(versoes)
                    .padding(22)
                    .width(Length::FILL)
                    .style(estilo_cartao_arquivos),
            );
        }
        let lateral = container(crate::tema::rolagem(lateral))
            .padding([18, 12])
            .width(230)
            .height(Length::FILL)
            .style(estilo_container_topo);
        let principal = container(crate::tema::rolagem(
            container(conteudo).padding(30).max_width(1100.0),
        ))
        .width(Length::FILL)
        .height(Length::FILL)
        .style(estilo_fundo_arquivos);
        let rodape = container(text(&self.status).size(12).color(COR_TEXTO_MUTED()))
            .padding([8, 18])
            .width(Length::FILL)
            .style(estilo_container_topo);
        column![barra, row![lateral, principal].height(Length::FILL), rodape].into()
    }
}

fn estilo_fundo_arquivos(_: &Theme) -> Style {
    Style {
        background: Some(COR_FUNDO_JANELA().into()),
        ..Default::default()
    }
}

fn estilo_cartao_arquivos(_: &Theme) -> Style {
    Style {
        background: Some(COR_PAINEL().into()),
        border: Border {
            color: COR_BORDA_SUAVE(),
            width: 1.0,
            radius: [10.0; 4],
        },
        ..Default::default()
    }
}

fn estilo_selo_arquivos(_: &Theme) -> Style {
    Style {
        background: Some(COR_AZUL_FUNDO().into()),
        border: Border {
            radius: [8.0; 4],
            ..Default::default()
        },
        ..Default::default()
    }
}

fn rotulo_versao(path: &Path, prefixo: &str) -> String {
    let tempo = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .map_or(0, |d| d.as_secs());
    let data = if tempo < 60 {
        "agora".to_string()
    } else if tempo < 3600 {
        crate::localidade::trf("há {} min", &[&(tempo / 60)])
    } else if tempo < 86400 {
        crate::localidade::trf("há {} h", &[&(tempo / 3600)])
    } else {
        crate::localidade::trf("há {} dias", &[&(tempo / 86400)])
    };
    format!("{prefixo} · {data}")
}

fn mesmo_arquivo(a: &Path, b: &Path) -> bool {
    a == b
        || a.canonicalize()
            .ok()
            .zip(b.canonicalize().ok())
            .is_some_and(|(a, b)| a == b)
}

#[cfg(test)]
mod testes {
    use super::*;
    struct Pasta(PathBuf);
    impl Pasta {
        fn nova() -> Self {
            let p = std::env::temp_dir().join(format!("fs-arquivos-{}", id()));
            std::fs::create_dir_all(&p).unwrap();
            Self(p)
        }
        fn arquivo(&self, nome: &str) -> PathBuf {
            self.0.join(nome)
        }
    }
    impl Drop for Pasta {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn app() -> FeatherSlideApp {
        let mut app = FeatherSlideApp::default();
        app.config = crate::configuracao::Configuracao::default();
        app.config.ortografia_automatica = false;
        app
    }
    #[test]
    fn titulo_e_slides_sem_abrir_a_apresentacao() {
        let pasta = Pasta::nova();
        let arquivo = pasta.arquivo("rascunho.fsdz");
        let mut ap = app().sessao.apresentacao().clone();
        ap.titulo = "Vendas".into();
        ap.mestre = Some(featherslide_core::modelo::Slide { layout: featherslide_core::mestre::LAYOUT_MESTRE.into(), ..ap.slides[0].clone() });
        fsdz::salvar(&ap, &arquivo).unwrap();
        // O mestre vai no arquivo como um slide a mais: não conta.
        assert_eq!(fsdz::titulo_e_slides(&arquivo).unwrap(), ("Vendas".to_string(), ler(&arquivo).unwrap().slides.len()));
        std::fs::write(&arquivo, b"nada").unwrap();
        assert!(fsdz::titulo_e_slides(&arquivo).is_err());
    }
    #[test]
    fn duas_apresentacoes_preservam_edicoes_desfazer_e_caminho_ao_alternar() {
        let pasta = Pasta::nova();
        let mut app = app();
        app.rascunho = pasta.arquivo("a-rascunho.fsdz");
        app.nome_arquivo = "A".into();
        app.sessao.wordart_inserir().unwrap();
        let elementos = app.sessao.slide().elementos.len();
        let _ = app.update(Mensagem::NovaApresentacao);
        app.rascunho = pasta.arquivo("b-rascunho.fsdz");
        app.nome_arquivo = "B".into();
        app.sessao.slide_novo("em_branco").unwrap();
        app.trocar_documento(0);
        assert_eq!(app.nome_arquivo, "A");
        assert_eq!(app.sessao.slide().elementos.len(), elementos);
        assert!(app.sessao.desfazer().is_some());
        assert_eq!(app.sessao.slide().elementos.len(), elementos - 1);
        app.trocar_documento(0);
        assert_eq!(app.nome_arquivo, "B");
        assert_eq!(app.sessao.apresentacao().slides.len(), 2);
    }
    #[test]
    fn somente_leitura_impede_edicao_e_sobrescrita_mas_permite_copia() {
        let pasta = Pasta::nova();
        let original = pasta.arquivo("original.fsdz");
        fsdz::salvar(Sessao::default().apresentacao(), &original).unwrap();
        let antes = std::fs::read(&original).unwrap();
        let mut app = app();
        app.arquivos.ativo = false;
        app.abrir_documento(original.clone(), true).unwrap();
        let ap = app.sessao.apresentacao().clone();
        let _ = app.update(Mensagem::Faixa(crate::faixa::FaixaMensagem::InserirWordArt));
        assert_eq!(app.sessao.apresentacao(), &ap);
        assert!(!app.sessao.estado().sujo);
        let _ = app.update(Mensagem::Faixa(crate::faixa::FaixaMensagem::Salvar));
        let _ = app.update(Mensagem::ArquivoEscolhidoParaSalvar(Some(original.clone())));
        assert_eq!(std::fs::read(&original).unwrap(), antes);
        let copia = pasta.arquivo("copia.fsdz");
        let _ = app.update(Mensagem::CopiaEscolhida(Some(copia.clone())));
        assert!(ler(&copia).is_ok());
        assert_eq!(app.caminho_arquivo.as_ref(), Some(&original));
    }
    #[test]
    fn historico_preserva_versoes_e_reverter_nao_perde_edicao_pendente() {
        let pasta = Pasta::nova();
        let destino = pasta.arquivo("ap.fsdz");
        let mut app = app();
        app.caminho_arquivo = Some(destino.clone());
        app.rascunho = pasta.arquivo("rascunho.fsdz");
        assert!(app.gravar_no_caminho());
        let ap = app.sessao.apresentacao().clone();
        app.sessao.wordart_inserir().unwrap();
        assert!(app.gravar_no_caminho());
        let versoes = historico(&destino);
        assert_eq!(versoes.len(), 1);
        assert_eq!(ler(&versoes[0]).unwrap(), ap);
        app.sessao.wordart_inserir().unwrap();
        let pendente = app.sessao.apresentacao().clone();
        let _ = app.tratar_arquivos(Acao::Reverter);
        assert!(app.arquivos.pendente.is_some());
        let guardado = app.rascunho.clone();
        let _ = app.tratar_arquivos(Acao::Confirmar);
        assert_eq!(ler(&guardado).unwrap(), pendente);
        // A versão revertida grava em outro rascunho: salvar não apaga o que foi guardado.
        assert_ne!(app.rascunho, guardado);
        assert!(app.gravar_no_caminho());
        assert_eq!(ler(&guardado).unwrap(), pendente);
        assert_eq!(app.sessao.apresentacao(), &ler(&destino).unwrap());
        assert!(!app.sessao.estado().sujo);
    }
    #[test]
    fn fechar_todas_preserva_rascunhos_e_recupera_como_copia_editavel() {
        let pasta = Pasta::nova();
        let mut app = app();
        app.rascunho = pasta.arquivo("primeira.fsdz");
        app.sessao.wordart_inserir().unwrap();
        let primeira = app.sessao.apresentacao().clone();
        let _ = app.update(Mensagem::NovaApresentacao);
        app.rascunho = pasta.arquivo("segunda.fsdz");
        app.sessao.slide_novo("em_branco").unwrap();
        let _ = app.tratar_arquivos(Acao::FecharTodas);
        assert!(app.arquivos.pendente.is_some());
        let _ = app.tratar_arquivos(Acao::Cancelar);
        assert!(app.arquivos.ativo);
        let _ = app.tratar_arquivos(Acao::FecharTodas);
        let _ = app.tratar_arquivos(Acao::Confirmar);
        assert!(!app.arquivos.ativo);
        assert!(app.arquivos.abertos.is_empty());
        assert_eq!(ler(&pasta.arquivo("primeira.fsdz")).unwrap(), primeira);
        assert!(ler(&pasta.arquivo("segunda.fsdz")).is_ok());
        let _ = app.tratar_arquivos(Acao::Recuperar(pasta.arquivo("primeira.fsdz")));
        assert_eq!(app.sessao.apresentacao(), &primeira);
        assert!(app.sessao.estado().sujo);
        assert!(app.caminho_arquivo.is_none());
        // Recuperar continua no mesmo rascunho (não duplica); Descartar apaga depois de confirmar.
        assert_eq!(app.rascunho, pasta.arquivo("primeira.fsdz"));
        let segunda = pasta.arquivo("segunda.fsdz");
        let _ = app.tratar_arquivos(Acao::Descartar(Some(segunda.clone())));
        assert!(segunda.exists());
        let _ = app.tratar_arquivos(Acao::Confirmar);
        assert!(!segunda.exists());
    }
    #[test]
    fn renomear_move_historico_e_excluir_mantem_recuperacao() {
        let pasta = Pasta::nova();
        let mut app = app();
        app.rascunho = pasta.arquivo("recuperacao/rascunho.fsdz");
        app.caminho_arquivo = Some(pasta.arquivo("original.fsdz"));
        assert!(app.gravar_no_caminho());
        app.sessao.wordart_inserir().unwrap();
        assert!(app.gravar_no_caminho());
        let novo = pasta.arquivo("novo.fsdz");
        app.renomear_documento(novo.clone()).unwrap();
        assert!(!pasta.arquivo("original.fsdz").exists());
        assert_eq!(historico(&novo).len(), 1);
        let _ = app.tratar_arquivos(Acao::Excluir);
        assert!(novo.exists());
        let _ = app.tratar_arquivos(Acao::Cancelar);
        assert!(novo.exists());
        let _ = app.tratar_arquivos(Acao::Excluir);
        let _ = app.tratar_arquivos(Acao::Confirmar);
        assert!(!novo.exists());
        assert!(app.caminho_arquivo.is_none());
        assert_eq!(listar(&pasta.arquivo("recuperacao")).len(), 1);
    }
    #[test]
    fn excluir_pptx_guarda_os_bytes_originais() {
        let pasta = Pasta::nova();
        let mut app = app();
        app.rascunho = pasta.arquivo("recuperacao/rascunho.fsdz");
        let original = pasta.arquivo("deck.pptx");
        std::fs::write(&original, b"bytes do powerpoint").unwrap();
        app.caminho_arquivo = Some(original.clone());
        let _ = app.tratar_arquivos(Acao::Excluir);
        let _ = app.tratar_arquivos(Acao::Confirmar);
        assert!(!original.exists());
        let guardados = listar(&pasta.arquivo("recuperacao"));
        assert_eq!(guardados.len(), 1);
        assert!(guardados[0].extension().is_some_and(|e| e == "pptx"));
        assert_eq!(std::fs::read(&guardados[0]).unwrap(), b"bytes do powerpoint");
    }
    #[test]
    fn duplicar_separa_documentos_e_auto_salva_sessao_em_segundo_plano() {
        let pasta = Pasta::nova();
        let mut app = app();
        app.caminho_arquivo = Some(pasta.arquivo("original.fsdz"));
        assert!(app.gravar_no_caminho());
        app.sessao.wordart_inserir().unwrap();
        let antes = app.sessao.apresentacao().clone();
        let _ = app.tratar_arquivos(Acao::Duplicar);
        app.rascunho = pasta.arquivo("rascunho-copia.fsdz");
        let mut copiado = app.sessao.apresentacao().clone();
        assert_ne!(copiado.metadados.identificador, antes.metadados.identificador);
        copiado.metadados = antes.metadados.clone();
        assert_eq!(copiado, antes, "a duplicação preserva conteúdo e propriedades editáveis");
        assert!(app.caminho_arquivo.is_none());
        app.sessao.wordart_inserir().unwrap();
        assert_eq!(app.arquivos.abertos[0].sessao.apresentacao(), &antes);
        app.config.auto_salvar = true;
        let agora = app.arquivos.abertos[0].auto_inicio + std::time::Duration::from_secs(60);
        app.salvar_documentos_em_segundo_plano(agora);
        assert_eq!(ler(&pasta.arquivo("original.fsdz")).unwrap(), antes);
        assert!(!app.arquivos.abertos[0].sessao.estado().sujo);
    }
    #[test]
    fn favoritos_sobrevivem_as_preferencias_e_pesquisa_ignora_outros_formatos() {
        let pasta = Pasta::nova();
        let mut app = app();
        fsdz::salvar(app.sessao.apresentacao(), &pasta.arquivo("Reunião.fsdz")).unwrap();
        std::fs::write(pasta.arquivo("notas.txt"), "texto").unwrap();
        let lista = listar(&pasta.0);
        assert_eq!(pesquisar(&lista, "REUNIÃO").len(), 1);
        assert!(pesquisar(&lista, "notas").is_empty());
        let _ = app.tratar_arquivos(Acao::Local(pasta.0.clone()));
        let _ = app.tratar_arquivos(Acao::Favorito);
        let json = serde_json::to_string(&app.config).unwrap();
        let config: crate::configuracao::Configuracao = serde_json::from_str(&json).unwrap();
        assert_eq!(
            config.favoritos,
            vec![pasta.0.to_string_lossy().to_string()]
        );
        let _ = app.tratar_arquivos(Acao::Favorito);
        assert!(app.config.favoritos.is_empty());
        let antiga: crate::configuracao::Configuracao = serde_json::from_str("{}").unwrap();
        assert!(antiga.favoritos.is_empty());
    }

    #[test]
    fn linha_de_comando_abre_varios_arquivos_com_espacos_sem_descartar_sessoes() {
        let pasta = Pasta::nova();
        let mut app = app();
        app.arquivos.ativo = false;
        let a = pasta.arquivo("primeira apresentação.fsdz");
        let b = pasta.arquivo("segunda apresentação.fsdz");
        fsdz::salvar(app.sessao.apresentacao(), &a).unwrap();
        fsdz::salvar(app.sessao.apresentacao(), &b).unwrap();
        app.abrir_argumentos([a.as_os_str().to_owned(), b.as_os_str().to_owned()]);
        assert_eq!(app.caminho_arquivo, Some(b));
        assert_eq!(app.arquivos.abertos.len(), 1);
        assert_eq!(app.arquivos.abertos[0].caminho.as_ref(), Some(&a));
    }
    #[test]
    fn checkpoint_apos_falha_do_processo_reabre_em_nova_sessao_sem_sobrescrever_original() {
        let pasta = Pasta::nova();
        let rascunho = pasta.arquivo("rascunho.fsdz");
        let ap = {
            let mut anterior = app();
            anterior.rascunho = rascunho.clone();
            anterior.sessao.wordart_inserir().unwrap();
            anterior.checkpoints().unwrap();
            anterior.sessao.apresentacao().clone()
        };
        let mut reiniciado = app();
        reiniciado.arquivos.ativo = false;
        let _ = reiniciado.tratar_arquivos(Acao::Recuperar(rascunho));
        assert_eq!(reiniciado.sessao.apresentacao(), &ap);
        assert!(reiniciado.caminho_arquivo.is_none());
        assert!(reiniciado.sessao.estado().sujo);
    }

    #[test]
    fn falha_ao_abrir_preserva_sessao_e_arquivo_ja_aberto_nao_duplica() {
        let pasta = Pasta::nova();
        let mut app = app();
        app.arquivos.ativo = false;
        let arquivo = pasta.arquivo("ap.fsdz");
        fsdz::salvar(app.sessao.apresentacao(), &arquivo).unwrap();
        app.abrir_documento(arquivo.clone(), false).unwrap();
        app.sessao.wordart_inserir().unwrap();
        let antes = app.sessao.apresentacao().clone();
        assert!(app
            .abrir_documento(pasta.arquivo("ausente.fsdz"), false)
            .is_err());
        assert_eq!(app.sessao.apresentacao(), &antes);
        app.abrir_documento(arquivo, false).unwrap();
        assert!(app.arquivos.abertos.is_empty());
    }

    #[test]
    fn x_da_aba_fecha_so_aquele_documento() {
        let pasta = Pasta::nova();
        let mut app = app();
        app.arquivos.ativo = false;
        for nome in ["a.fsdz", "b.fsdz"] {
            let arquivo = pasta.arquivo(nome);
            fsdz::salvar(app.sessao.apresentacao(), &arquivo).unwrap();
            app.abrir_documento(arquivo, false).unwrap();
        }
        assert_eq!(app.arquivos.abertos.len(), 1);
        let ativo = app.nome_arquivo.clone();
        let _ = app.tratar_arquivos(Acao::FecharAba(0));
        assert!(app.arquivos.abertos.is_empty());
        assert_eq!(app.nome_arquivo, ativo);
        let _ = app.tratar_arquivos(Acao::FecharAba(5));
    }

    #[test]
    fn fsdz_ao_lado_nao_grava_por_cima_de_outro_trabalho() {
        let pasta = Pasta::nova();
        let pptx = pasta.arquivo("relatorio.pptx");
        assert_eq!(fsdz_ao_lado(&pptx), pasta.arquivo("relatorio.fsdz"));
        std::fs::write(pasta.arquivo("relatorio.fsdz"), b"outro trabalho").unwrap();
        assert_eq!(fsdz_ao_lado(&pptx), pasta.arquivo("relatorio (2).fsdz"));
    }

    #[test]
    fn salvar_como_recusa_o_arquivo_de_outra_aba() {
        let pasta = Pasta::nova();
        let a = pasta.arquivo("a.fsdz");
        let mut app = app();
        app.caminho_arquivo = Some(a.clone());
        app.rascunho = pasta.arquivo("r1.fsdz");
        assert!(app.gravar_no_caminho());
        let _ = app.update(Mensagem::NovaApresentacao);
        app.rascunho = pasta.arquivo("r2.fsdz");
        app.sessao.wordart_inserir().unwrap();
        let _ = app.update(Mensagem::ArquivoEscolhidoParaSalvar(Some(a.clone())));
        assert_eq!(app.caminho_arquivo, None, "a aba B não pode tomar o arquivo da aba A");
        assert!(app.sessao.estado().sujo);
        assert!(!app.salvar_copia(a));
    }

    #[test]
    fn o_mesmo_rascunho_nao_e_recuperado_duas_vezes() {
        let pasta = Pasta::nova();
        let r = pasta.arquivo("rascunho.fsdz");
        let mut app = app();
        app.sessao.wordart_inserir().unwrap();
        checkpoint(&app.sessao, &r).unwrap();
        let _ = app.tratar_arquivos(Acao::Recuperar(r.clone()));
        let abertos = app.arquivos.abertos.len();
        let primeiro = app.rascunho.clone();
        let _ = app.tratar_arquivos(Acao::Recuperar(primeiro.clone()));
        let _ = app.tratar_arquivos(Acao::Recuperar(r));
        assert_eq!(app.arquivos.abertos.len(), abertos);
        assert_eq!(app.rascunho, primeiro);
        let _ = std::fs::remove_file(primeiro);
    }

    #[test]
    fn rascunho_de_outra_janela_viva_fica_de_fora() {
        let pasta = Pasta::nova();
        let r = pasta.arquivo("apresentacao-1-4242424-0.fsdz");
        let trava = std::fs::File::create(pasta.arquivo(".vivo-4242424.lock")).unwrap();
        trava.lock().unwrap();
        assert!(crate::configuracao::rascunho_de_outra_janela(&r));
        trava.unlock().unwrap();
        assert!(!crate::configuracao::rascunho_de_outra_janela(&r), "a janela fechou: o rascunho volta à lista");
        assert!(!crate::configuracao::rascunho_de_outra_janela(&pasta.arquivo("apresentacao-1-4242425-0.fsdz")));
    }

    #[test]
    fn gravacao_velha_que_termina_depois_nao_cobre_a_nova() {
        let pasta = Pasta::nova();
        let destino = pasta.arquivo("a.fsdz");
        let (velha, nova) = (senha(), senha());
        gravar_em_ordem(&destino, nova, || std::fs::write(&destino, b"nova").map_err(|e| e.to_string())).unwrap();
        // Pulada não é "ok": quem pediu não pode se marcar como salvo.
        assert_eq!(gravar_em_ordem(&destino, velha, || std::fs::write(&destino, b"velha").map_err(|e| e.to_string())), Err(GRAVACAO_PULADA.into()));
        assert_eq!(std::fs::read(&destino).unwrap(), b"nova");
    }

    #[test]
    fn salvamento_automatico_que_termina_depois_do_salvar_como_nao_volta_o_caminho() {
        let pasta = Pasta::nova();
        let mut app = app();
        let (a, b) = (pasta.arquivo("a.fsdz"), pasta.arquivo("b.fsdz"));
        app.caminho_arquivo = Some(b.clone());
        let rascunho = app.rascunho.clone();
        app.gravado_em_fundo(Gravacao { rascunho, destino: a.clone(), no_arquivo: true, versao: 0, resultado: Ok(()), origem: Some(a) });
        assert_eq!(app.caminho_arquivo, Some(b));
    }
}
