//! Recursos locais de revisão. As substituições exigem confirmação; as regras são opcionais.
use crate::localidade::{texto, tr};
use crate::{app::Mensagem, configuracao::Configuracao, tema::*};
use pelicano::{button, checkbox, column, container, row, scrollable, text, text_input, Space};
use pelicano::{Element, Length};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Modo {
    Dicionario,
    Sinonimos,
    Autocorrecao,
    Idioma,
    Traducao,
    Contagem,
}
impl Modo {
    pub fn titulo(self) -> &'static str {
        match self {
            Self::Dicionario => texto("dicionario"),
            Self::Sinonimos => texto("sinonimos"),
            Self::Autocorrecao => texto("autocorrecao"),
            Self::Idioma => texto("idioma"),
            Self::Traducao => texto("traducao"),
            Self::Contagem => texto("contagem"),
        }
    }
}
#[derive(Clone, Debug)]
pub enum Msg {
    Fechar,
    Palavra(String),
    Valor(String),
    Origem(String),
    Destino(String),
    Buscar,
    Salvar,
    Remover,
    Aplicar(String),
    Auto(bool),
    Capital(bool),
    Idioma(String),
    Instalar,
    Adicionar,
}
pub struct Estado {
    pub modo: Modo,
    pub palavra: String,
    pub valor: String,
    pub origem: String,
    pub destino: String,
    pub resultados: Vec<String>,
    pub aviso: String,
    /// O trecho de origem e seu local; mudanças posteriores invalidam a aplicação.
    pub alvo: Option<(u64, usize, usize, String)>,
}
impl Estado {
    pub fn novo(modo: Modo) -> Self {
        Self {
            modo,
            palavra: String::new(),
            valor: String::new(),
            origem: "pt_BR".into(),
            destino: "en_US".into(),
            resultados: vec![],
            aviso: String::new(),
            alvo: None,
        }
    }
    pub fn chave(&self) -> String {
        if self.modo == Modo::Traducao {
            format!(
                "{}|{}|{}",
                self.origem.trim(),
                self.destino.trim(),
                self.palavra.trim()
            )
        } else {
            self.palavra.trim().to_lowercase()
        }
    }
}

/// Corrige a palavra anterior ao delimitador; índices sempre em limites UTF-8.
pub fn corrigir(texto: &mut String, cursor: &mut usize, c: &Configuracao) {
    if *cursor > texto.len() || !texto.is_char_boundary(*cursor) {
        return;
    }
    if c.autocorrecao {
        if let Some((fim, ultimo)) = texto[..*cursor].char_indices().next_back() {
            if !ultimo.is_alphanumeric() && ultimo != '\'' && ultimo != '-' {
                let inicio = texto[..fim]
                    .char_indices()
                    .rev()
                    .find(|(_, ch)| !ch.is_alphabetic() && *ch != '\'')
                    .map_or(0, |(i, ch)| i + ch.len_utf8());
                let palavra = &texto[inicio..fim];
                if let Some(nova) = c.correcoes.get(&palavra.to_lowercase()) {
                    let nova = if palavra.chars().all(|ch| ch.is_uppercase()) {
                        nova.to_uppercase()
                    } else if palavra.chars().next().is_some_and(char::is_uppercase) {
                        maiuscula(nova)
                    } else {
                        nova.clone()
                    };
                    let antigo = fim - inicio;
                    texto.replace_range(inicio..fim, &nova);
                    *cursor = *cursor - antigo + nova.len();
                }
            }
        }
    }
    if c.capitalizacao {
        if let Some((i, ch)) = texto[..*cursor].char_indices().next_back() {
            let antes = texto[..i].trim_end();
            if ch.is_lowercase()
                && (antes.is_empty()
                    || antes.ends_with(['.', '!', '?', '\n'])
                    || texto[..i].ends_with('\n'))
            {
                let nova = ch.to_uppercase().to_string();
                texto.replace_range(i..*cursor, &nova);
                *cursor = i + nova.len();
            }
        }
    }    if c.formatar_ao_digitar {
        formatar(texto, cursor);
    }
}
/// Formatação ao digitar, como no PowerPoint. Só olha o que acabou de ser digitado (antes do cursor).
pub fn formatar(texto: &mut String, cursor: &mut usize) {
    if *cursor > texto.len() || !texto.is_char_boundary(*cursor) {
        return;
    }
    let antes = &texto[..*cursor];
    let Some(ultimo) = antes.chars().next_back() else { return };
    let anterior = &antes[..antes.len() - ultimo.len_utf8()];
    let inicio_linha = anterior.rfind('\n').map_or(0, |i| i + 1);
    let fim = *cursor;
    let troca: Option<(usize, String)> = match ultimo {
        // Enter numa lista continua a lista; Enter num item vazio encerra a lista.
        '\n' => {
            let linha = &anterior[inicio_linha..];
            let sem = linha.trim_start();
            let recuo = &linha[..linha.len() - sem.len()];
            let numero = sem.split_once(". ").map(|(n, _)| n).filter(|n| (1..=4).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit()));
            let (proprio, proximo) = if let Some(m) = MARCADORES.iter().find(|m| sem.starts_with(*m)) {
                (m.trim_end().to_string(), m.to_string())
            } else if let Some(n) = numero.and_then(|n| n.parse::<u32>().ok()) {
                (format!("{n}."), format!("{}. ", n + 1))
            } else {
                return;
            };
            if sem.trim_end() == proprio {
                Some((inicio_linha + recuo.len(), "".to_string()))
            } else {
                Some((fim, format!("{recuo}{proximo}")))
            }
        }
        ' ' => {
            let linha = &anterior[inicio_linha..];
            let sem = linha.trim_start();
            if sem == "*" {
                Some((fim - 2, "• ".to_string()))
            } else if sem == "-" || anterior.ends_with(" -") {
                Some((fim - 2, "— ".to_string()))
            } else if let Some((f, novo)) = [("1/2", "½"), ("1/4", "¼"), ("3/4", "¾")].into_iter().find(|(f, _)| {
                anterior.strip_suffix(f).is_some_and(|r| !r.ends_with(|c: char| c.is_alphanumeric() || c == '/'))
            }) {
                Some((fim - 1 - f.len(), format!("{novo} ")))
            } else {
                // 1o → 1º, 2a → 2ª
                let palavra = &anterior[anterior.rfind(|c: char| !c.is_alphanumeric()).map_or(0, |i| i + anterior[i..].chars().next().map_or(1, char::len_utf8))..];
                let (num, letra) = palavra.split_at(palavra.char_indices().next_back().map_or(0, |(i, _)| i));
                if (1..=3).contains(&num.len()) && num.bytes().all(|b| b.is_ascii_digit()) && (letra == "o" || letra == "a") {
                    Some((fim - 2, if letra == "o" { "º " } else { "ª " }.to_string()))
                } else {
                    None
                }
            }
        }
        '"' | '\'' => {
            let abre = anterior.chars().next_back().is_none_or(|p| p.is_whitespace() || "([{“‘—–".contains(p));
            let novo = match (ultimo, abre) {
                ('"', true) => "“",
                ('"', false) => "”",
                (_, true) => "‘",
                _ => "’",
            };
            Some((anterior.len(), novo.to_string()))
        }
        '.' | '-' | '>' | ')' => {
            const TROCAS: [(&str, &str); 13] = [
                ("(tm)", "™"), ("(TM)", "™"), ("(c)", "©"), ("(C)", "©"), ("(r)", "®"), ("(R)", "®"),
                ("<=>", "⇔"), ("...", "…"), ("<--", "←"), ("--", "—"), ("—>", "→"), ("->", "→"), ("=>", "⇒"),
            ];
            if let Some((de, novo)) = TROCAS.into_iter().find(|(de, _)| {
                antes.strip_suffix(de).is_some_and(|r| !de.starts_with('(') || !r.ends_with(char::is_alphanumeric))
            }) {
                Some((antes.len() - de.len(), novo.to_string()))
            } else {
                None
            }
        }
        _ => None,
    };
    if let Some((de, novo)) = troca {
        texto.replace_range(de..fim, &novo);
        *cursor = de + novo.len();
    }
}


/// Marcadores por nível da lista: Tab desce um nível, Shift+Tab sobe.
pub const MARCADORES: [&str; 3] = ["• ", "◦ ", "▪ "];

/// Backspace logo depois do marcador ("• ", "◦ ", "▪ " ou "N. "): apaga o marcador inteiro. Devolve se apagou.
pub fn apagar_marcador(texto: &mut String, cursor: &mut usize) -> bool {
    if *cursor > texto.len() || !texto.is_char_boundary(*cursor) {
        return false;
    }
    let inicio = texto[..*cursor].rfind('\n').map_or(0, |i| i + 1);
    let antes = &texto[inicio..*cursor];
    let sem = antes.trim_start_matches(' ');
    let numero = sem.strip_suffix(". ").is_some_and(|n| (1..=4).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit()));
    if !(MARCADORES.contains(&sem) || numero) {
        return false;
    }
    let de = *cursor - sem.len();
    texto.replace_range(de..*cursor, "");
    *cursor = de;
    true
}

/// Tab (ou Shift+Tab, `subir`) na linha do cursor: numa linha de lista muda o recuo e o marcador do nível;
/// fora de lista, Tab põe quatro espaços no cursor. Devolve se mudou.
pub fn nivel_da_lista(texto: &mut String, cursor: &mut usize, subir: bool) -> bool {
    if *cursor > texto.len() || !texto.is_char_boundary(*cursor) {
        return false;
    }
    let inicio = texto[..*cursor].rfind('\n').map_or(0, |i| i + 1);
    let fim = texto[inicio..].find('\n').map_or(texto.len(), |i| inicio + i);
    let linha = &texto[inicio..fim];
    let sem = linha.trim_start_matches(' ');
    let recuo = linha.len() - sem.len();
    let numerada = sem.split_once(". ").is_some_and(|(n, _)| (1..=4).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit()));
    let marcador = MARCADORES.iter().position(|m| sem.starts_with(m));
    if marcador.is_none() && !numerada {
        if subir {
            return false;
        }
        texto.insert_str(*cursor, "    ");
        *cursor += 4;
        return true;
    }
    let novo_recuo = if subir { recuo.saturating_sub(4) } else { recuo + 4 };
    if novo_recuo == recuo {
        return false;
    }
    let nivel = (novo_recuo / 4).min(MARCADORES.len() - 1);
    let resto = match marcador {
        Some(m) => format!("{}{}", MARCADORES[nivel], &sem[MARCADORES[m].len()..]),
        None => sem.to_string(),
    };
    let nova = format!("{}{resto}", " ".repeat(novo_recuo));
    let deslocamento = nova.len() as isize - linha.len() as isize;
    texto.replace_range(inicio..fim, &nova);
    *cursor = ((*cursor as isize + deslocamento).max(inicio as isize) as usize).min(inicio + nova.len());
    while !texto.is_char_boundary(*cursor) {
        *cursor -= 1;
    }
    true
}

fn maiuscula(s: &str) -> String {
    let mut cs = s.chars();
    cs.next().map_or_else(String::new, |ch| {
        ch.to_uppercase().collect::<String>() + cs.as_str()
    })
}

impl crate::app::FeatherSlideApp {
    pub(crate) fn abrir_ferramentas_texto(&mut self, modo: Modo) {
        let mut e = Estado::novo(modo);
        self.ortografia = None;
        if let Some(id) = self
            .editando_id
            .or_else(|| self.sessao.estado().selecao.first().copied())
        {
            if let Some(elemento) = self
                .sessao
                .slide()
                .elementos
                .iter()
                .find(|e| e.id == id)
                .filter(|e| e.tipo.aceita_texto())
            {
                let texto = &elemento.texto;
                let (a, b) = if self.editando_id == Some(id) {
                    featherslide_core::cursor::intervalo(
                        texto,
                        self.ancora_edicao,
                        self.cursor_edicao,
                    )
                    .unwrap_or((0, texto.len()))
                } else {
                    (0, texto.len())
                };
                if let Some(trecho) = texto.get(a..b) {
                    e.palavra = trecho.to_string();
                    e.alvo = Some((id, a, b, trecho.to_string()));
                }
            }
        }
        if modo == Modo::Contagem {
            let mut palavras = 0;
            let mut caracteres = 0;
            let mut sem_espacos = 0;
            for slide in &self.sessao.apresentacao().slides {
                for elemento in &slide.elementos {
                    if elemento.papel == featherslide_core::modelo::Papel::Fundo {
                        continue;
                    }
                    contar(
                        &elemento.texto,
                        &mut palavras,
                        &mut caracteres,
                        &mut sem_espacos,
                    );
                    if elemento.tipo == featherslide_core::modelo::Tipo::Tabela {
                        for linha in featherslide_core::dados::ler_tabela(elemento) {
                            for celula in linha {
                                contar(&celula, &mut palavras, &mut caracteres, &mut sem_espacos);
                            }
                        }
                    }
                    if elemento.tipo == featherslide_core::modelo::Tipo::Grafico {
                        let grafico = featherslide_core::dados::ler_grafico(elemento);
                        contar(
                            &grafico.titulo,
                            &mut palavras,
                            &mut caracteres,
                            &mut sem_espacos,
                        );
                        for (i, linha) in grafico.grade.iter().enumerate() {
                            for (j, celula) in linha.iter().enumerate() {
                                if i == 0 || j == 0 {
                                    contar(
                                        celula,
                                        &mut palavras,
                                        &mut caracteres,
                                        &mut sem_espacos,
                                    );
                                }
                            }
                        }
                    }
                }
            }
            e.aviso = crate::localidade::trf("Texto dos slides (inclui tabelas e rótulos de gráficos; exclui fundos, notas e comentários): {} palavras; {} caracteres; {} sem espaços.\nTrecho selecionado: {} palavras; {} caracteres.", &[&palavras, &caracteres, &sem_espacos, &(e.palavra.split_whitespace().count()), &(e.palavra.chars().count())]);
        }
        self.ferramentas_texto = Some(e);
    }

    pub(crate) fn tratar_ferramentas_texto(&mut self, msg: Msg) -> pelicano::Task<Mensagem> {
        if matches!(msg, Msg::Fechar) {
            self.ferramentas_texto = None;
            return pelicano::Task::none();
        }
        if let Msg::Idioma(codigo) = msg {
            return self.tratar_config(crate::configuracoes::Msg::OrtPrincipal(codigo));
        }
        if matches!(msg, Msg::Instalar) {
            return self.tratar_config(crate::configuracoes::Msg::OrtAdicionar);
        }
        let Some(e) = self.ferramentas_texto.as_mut() else {
            return pelicano::Task::none();
        };
        match msg {
            Msg::Palavra(s) => {
                e.palavra = s;
                e.resultados.clear();
                e.aviso.clear();
            }
            Msg::Valor(s) => e.valor = s,
            Msg::Origem(s) => {
                e.origem = s;
                e.resultados.clear();
            }
            Msg::Destino(s) => {
                e.destino = s;
                e.resultados.clear();
            }
            Msg::Auto(b) => {
                self.config.autocorrecao = b;
                self.config.gravar();
            }
            Msg::Capital(b) => {
                self.config.capitalizacao = b;
                self.config.gravar();
            }
            Msg::Buscar => {
                e.resultados.clear();
                let chave = e.chave();
                match e.modo {
                    Modo::Dicionario => {
                        e.aviso = if let Some(c) = &self.corretor {
                            if c.palavra_ok(e.palavra.trim()) {
                                texto("reconhecida").into()
                            } else {
                                e.resultados = c.sugestoes(e.palavra.trim());
                                texto("nao_reconhecida").into()
                            }
                        } else {
                            texto("indisponivel").into()
                        };
                    }
                    _ => {
                        let mapa = match e.modo {
                            Modo::Sinonimos => &self.config.sinonimos,
                            Modo::Traducao => &self.config.traducoes,
                            _ => &self.config.correcoes,
                        };
                        if let Some(v) = mapa.get(&chave) {
                            e.valor = v.clone();
                            e.resultados = if e.modo == Modo::Sinonimos {
                                v.split(';')
                                    .map(str::trim)
                                    .filter(|s| !s.is_empty())
                                    .map(str::to_owned)
                                    .collect()
                            } else {
                                vec![v.clone()]
                            };
                            e.aviso = texto("confirmar").into();
                        } else {
                            e.aviso = texto("sem_resultado").into();
                        }
                    }
                }
            }
            Msg::Salvar | Msg::Remover => {
                let chave = e.chave();
                if e.palavra.trim().is_empty()
                    || (matches!(msg, Msg::Salvar) && e.valor.trim().is_empty())
                {
                    e.aviso = texto("informe").into();
                } else if e.modo == Modo::Autocorrecao
                    && !e.palavra.chars().all(|c| c.is_alphabetic() || c == '\'')
                {
                    e.aviso = texto("uma_palavra").into();
                } else {
                    let mapa = match e.modo {
                        Modo::Sinonimos => &mut self.config.sinonimos,
                        Modo::Traducao => &mut self.config.traducoes,
                        _ => &mut self.config.correcoes,
                    };
                    if matches!(msg, Msg::Remover) {
                        mapa.remove(&chave);
                    } else {
                        mapa.insert(chave, e.valor.trim().to_owned());
                    }
                    self.config.gravar();
                    e.resultados.clear();
                    e.aviso = texto("atualizado").into();
                }
            }
            Msg::Adicionar => {
                e.aviso = match self.corretor.as_mut() {
                    Some(c)
                        if !e.palavra.trim().is_empty()
                            && !e.palavra.trim().contains(char::is_whitespace) =>
                    {
                        match c.adicionar_ao_dicionario(e.palavra.trim()) {
                            Ok(_) => texto("adicionada").into(),
                            Err(err) => err,
                        }
                    }
                    _ => texto("aguarde").into(),
                };
            }
            Msg::Aplicar(nova) => {
                if let Some((id, a, b, original)) = &e.alvo {
                    let texto = self
                        .sessao
                        .slide()
                        .elementos
                        .iter()
                        .find(|e| e.id == *id)
                        .map(|e| e.texto.clone());
                    if let Some(mut texto) =
                        texto.filter(|t| t.get(*a..*b) == Some(original.as_str()))
                    {
                        texto.replace_range(*a..*b, &nova);
                        match self.sessao.texto_definir(*id, &texto) {
                            Ok(_) => {
                                if self.editando_id == Some(*id) {
                                    self.texto_edicao = texto;
                                    self.cursor_edicao = *a + nova.len();
                                    self.ancora_edicao = None;
                                }
                                e.alvo = Some((*id, *a, *a + nova.len(), nova));
                                e.aviso = crate::localidade::texto("aplicada").into();
                            }
                            Err(err) => e.aviso = err,
                        }
                    } else {
                        e.aviso = crate::localidade::texto("texto_mudou").into();
                    }
                } else {
                    e.aviso = texto("selecione").into();
                }
            }
            _ => {}
        }
        pelicano::Task::none()
    }
}
fn contar(t: &str, palavras: &mut usize, caracteres: &mut usize, sem_espacos: &mut usize) {
    *palavras += t.split_whitespace().count();
    *caracteres += t.chars().count();
    *sem_espacos += t.chars().filter(|c| !c.is_whitespace()).count();
}

fn botao(label: &str, msg: Msg) -> Element<'static, Msg> {
    button(text(label.to_owned()).size(12))
        .padding([5, 8])
        .style(estilo_botao_secundario)
        .on_press(msg)
        .into()
}
pub fn sobrepor<'a>(
    base: Element<'a, Mensagem>,
    e: &'a Estado,
    c: &'a Configuracao,
) -> Element<'a, Mensagem> {
    let mut conteudo = column![row![
        text(e.modo.titulo()).size(18),
        Space::new(Length::FILL, 1),
        botao(texto("fechar"), Msg::Fechar)
    ]
    .spacing(8)]
    .spacing(10);
    match e.modo {
        Modo::Contagem => {}
        Modo::Idioma => {
            conteudo = conteudo.push(text(texto("sobre_idioma")).size(12));
            for idioma in featherslide_ortografia::idiomas_disponiveis() {
                let rotulo = format!(
                    "{}{}",
                    idioma.codigo,
                    if c.idiomas_ortografia.first() == Some(&idioma.codigo) {
                        tr(" (principal)")
                    } else {
                        ""
                    }
                );
                conteudo = conteudo.push(botao(&rotulo, Msg::Idioma(idioma.codigo)));
            }
            conteudo = conteudo.push(botao(texto("instalar"), Msg::Instalar));
        }
        _ => {
            if e.modo == Modo::Autocorrecao {
                conteudo = conteudo
                    .push(checkbox(texto("auto"), c.autocorrecao).on_toggle(Msg::Auto))
                    .push(checkbox(texto("capital"), c.capitalizacao).on_toggle(Msg::Capital));
            }
            if e.modo == Modo::Traducao {
                conteudo = conteudo.push(text(texto("sobre_traducao")).size(12)).push(
                    row![
                        text_input(texto("origem"), &e.origem).on_input(Msg::Origem),
                        text_input(texto("destino"), &e.destino).on_input(Msg::Destino)
                    ]
                    .spacing(8),
                );
            }
            if e.modo == Modo::Sinonimos {
                conteudo = conteudo.push(text(texto("sobre_sinonimos")).size(12));
            }
            conteudo = conteudo.push(
                text_input(texto("palavra"), &e.palavra)
                    .on_input(Msg::Palavra)
                    .on_submit(Msg::Buscar),
            );
            if e.modo == Modo::Dicionario {
                conteudo = conteudo.push(row![
                    botao(texto("consultar"), Msg::Buscar),
                    botao(texto("adicionar"), Msg::Adicionar)
                ]);
            } else {
                conteudo = conteudo
                    .push(text_input(texto("valor"), &e.valor).on_input(Msg::Valor))
                    .push(
                        row![
                            botao(texto("consultar"), Msg::Buscar),
                            botao(texto("salvar"), Msg::Salvar),
                            botao(texto("excluir"), Msg::Remover)
                        ]
                        .spacing(6),
                    );
            }
            for resultado in &e.resultados {
                conteudo = conteudo.push(botao(resultado, Msg::Aplicar(resultado.clone())));
            }
        }
    }
    conteudo = conteudo.push(text(&e.aviso).size(12));
    let painel: Element<'a, Msg> = container(scrollable(conteudo.padding(FOLGA_DA_BARRA)).scrollbar_width(10).scrollbar_track(COR_TRILHO_ROLAGEM()).scrollbar_color(COR_POLEGAR_ROLAGEM()))
        .padding(18)
        .width(480)
        .max_height(550)
        .style(estilo_painel_miniaturas)
        .into();
    let camada = container(painel.map(Mensagem::FerramentasTexto))
        .width(Length::FILL)
        .height(Length::FILL)
        .center();
    pelicano::stack![
        base,
        pelicano::mouse_area(Space::new(Length::FILL, Length::FILL)),
        camada
    ]
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn backspace_logo_depois_desfaz_a_troca_automatica() {
        let mut app = crate::app::FeatherSlideApp::default();
        app.em_tela_inicio = false;
        app.sessao.colar_sem_formatacao("a-").unwrap();
        app.editando_id = Some(app.sessao.estado().selecao[0]);
        app.texto_edicao = "a-".into();
        app.cursor_edicao = 2;
        let tecla = |app: &mut crate::app::FeatherSlideApp, key: pelicano::Key, text: Option<&str>| {
            let _ = app.update(Mensagem::Teclado(pelicano::Event::Key { key, text: text.map(Into::into), modifiers: pelicano::Modifiers::default(), pressed: true }));
        };
        tecla(&mut app, pelicano::Key::Character(">".into()), Some(">"));
        assert_eq!(app.texto_edicao, "a→");
        tecla(&mut app, pelicano::Key::Named(pelicano::NamedKey::Backspace), None);
        assert_eq!(app.texto_edicao, "a->");
        tecla(&mut app, pelicano::Key::Named(pelicano::NamedKey::Backspace), None);
        assert_eq!(app.texto_edicao, "a-");
    }
    #[test]
    fn digitacao_corrige_em_um_passo_desfazivel() {
        let mut app = crate::app::FeatherSlideApp::default();
        app.em_tela_inicio = false;
        app.config.autocorrecao = true;
        app.sessao.colar_sem_formatacao("voce").unwrap();
        app.editando_id = Some(app.sessao.estado().selecao[0]);
        app.texto_edicao = "voce".into();
        app.cursor_edicao = app.texto_edicao.len();
        let _ = app.update(Mensagem::Teclado(pelicano::Event::Key {
            key: pelicano::Key::Character(" ".into()),
            text: Some(" ".into()),
            modifiers: pelicano::Modifiers::default(),
            pressed: true,
        }));
        assert_eq!(app.texto_edicao, "você ");
        app.sessao.desfazer().unwrap();
        let id = app.editando_id.unwrap();
        assert_eq!(
            app.sessao
                .slide()
                .elementos
                .iter()
                .find(|e| e.id == id)
                .unwrap()
                .texto,
            "voce"
        );
    }
    #[test]
    fn pincel_pela_faixa_aplica_no_proximo_clique() {
        let mut app = crate::app::FeatherSlideApp::default();
        app.sessao.slide_novo("em_branco").unwrap();
        app.sessao.colar_sem_formatacao("origem").unwrap();
        app.sessao
            .formatar(featherslide_core::Formatacao::Negrito)
            .unwrap();
        let _ = app.update(Mensagem::Faixa(crate::faixa::FaixaMensagem::Pincel));
        app.sessao.colar_sem_formatacao("destino").unwrap();
        let id = app.sessao.estado().selecao[0];
        app.sessao
            .elemento_geometria(id, [100., 100., 200., 100.])
            .unwrap();
        let _ = app.update(Mensagem::Palco(crate::palco::PalcoMensagem::Clicou {
            x: 150.,
            y: 150.,
            somar: false,
            duplo: false,
        }));
        assert!(app.pincel.is_none());
        let destino = app
            .sessao
            .slide()
            .elementos
            .iter()
            .find(|e| e.id == id)
            .unwrap();
        assert_eq!(destino.texto, "destino");
        assert!(destino.estilo.negrito);
    }
    #[test]
    fn contagem_inclui_tabela_e_exclui_notas() {
        let mut app = crate::app::FeatherSlideApp::default();
        app.sessao.colar_sem_formatacao("ação importante").unwrap();
        app.sessao
            .notas_definir("notas não entram na contagem")
            .unwrap();
        app.sessao.tabela_inserir(1, 1).unwrap();
        let id = app.sessao.estado().selecao[0];
        app.sessao.tabela_celula_definir(id, 0, 0, "fim").unwrap();
        app.abrir_ferramentas_texto(Modo::Contagem);
        assert!(app
            .ferramentas_texto
            .as_ref()
            .unwrap()
            .aviso
            .contains("3 palavras"));
    }
    #[test]
    fn sinonimos_aplicam_so_na_selecao_e_desfazem() {
        let mut app = crate::app::FeatherSlideApp::default();
        app.sessao
            .colar_sem_formatacao("ação importante fim")
            .unwrap();
        let id = app.sessao.estado().selecao[0];
        app.editando_id = Some(id);
        app.texto_edicao = "ação importante fim".into();
        app.ancora_edicao = Some("ação ".len());
        app.cursor_edicao = "ação importante".len();
        app.abrir_ferramentas_texto(Modo::Sinonimos);
        let _ = app.tratar_ferramentas_texto(Msg::Buscar);
        assert!(app
            .ferramentas_texto
            .as_ref()
            .unwrap()
            .resultados
            .contains(&"relevante".into()));
        let _ = app.tratar_ferramentas_texto(Msg::Aplicar("relevante".into()));
        assert_eq!(app.texto_edicao, "ação relevante fim");
        app.sessao.desfazer().unwrap();
        assert_eq!(
            app.sessao
                .slide()
                .elementos
                .iter()
                .find(|e| e.id == id)
                .unwrap()
                .texto,
            "ação importante fim"
        );
    }
    #[test]
    fn mudanca_do_texto_invalida_sugestao_antiga() {
        let mut app = crate::app::FeatherSlideApp::default();
        app.sessao.colar_sem_formatacao("importante").unwrap();
        let id = app.sessao.estado().selecao[0];
        app.abrir_ferramentas_texto(Modo::Sinonimos);
        app.sessao.texto_definir(id, "novo conteúdo").unwrap();
        let _ = app.tratar_ferramentas_texto(Msg::Aplicar("relevante".into()));
        assert_eq!(
            app.sessao
                .slide()
                .elementos
                .iter()
                .find(|e| e.id == id)
                .unwrap()
                .texto,
            "novo conteúdo"
        );
    }
    #[test]
    fn glossario_respeita_a_direcao_e_nao_inventa_traducao() {
        let mut app = crate::app::FeatherSlideApp::default();
        app.ferramentas_texto = Some(Estado::novo(Modo::Traducao));
        let _ = app.tratar_ferramentas_texto(Msg::Palavra("bom dia".into()));
        let _ = app.tratar_ferramentas_texto(Msg::Valor("good morning".into()));
        let _ = app.tratar_ferramentas_texto(Msg::Salvar);
        let _ = app.tratar_ferramentas_texto(Msg::Buscar);
        assert_eq!(
            app.ferramentas_texto.as_ref().unwrap().resultados,
            vec!["good morning"]
        );
        let _ = app.tratar_ferramentas_texto(Msg::Destino("es_ES".into()));
        let _ = app.tratar_ferramentas_texto(Msg::Buscar);
        assert!(app
            .ferramentas_texto
            .as_ref()
            .unwrap()
            .resultados
            .is_empty());
    }
    #[test]
    fn configuracao_antiga_carrega_e_preserva_regras_novas() {
        let c: Configuracao = serde_json::from_str("{\"escuro\":false}").unwrap();
        assert!(!c.autocorrecao && c.capitalizacao);
        let recuperada: Configuracao =
            serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(recuperada.correcoes, c.correcoes);
        assert_eq!(recuperada.sinonimos, c.sinonimos);
    }
    #[test]
    fn tab_muda_o_nivel_da_lista() {
        let tab = |t: &str, c: usize, subir: bool| {
            let (mut s, mut i) = (t.to_string(), c);
            nivel_da_lista(&mut s, &mut i, subir);
            (s, i)
        };
        let t = "• a\n• bê";
        let fim = t.len();
        assert_eq!(tab(t, fim, false), ("• a\n    ◦ bê".to_string(), fim + 4));
        assert_eq!(tab("• a\n    ◦ b", 13, true), ("• a\n• b".to_string(), 9));
        assert_eq!(tab("• a", 4, true), ("• a".to_string(), 4));
        assert_eq!(tab("1. a", 4, false), ("    1. a".to_string(), 8));
        assert_eq!(tab("ab", 1, false), ("a    b".to_string(), 5));
        let apagar = |t: &str, c: usize| {
            let (mut s, mut i) = (t.to_string(), c);
            let apagou = apagar_marcador(&mut s, &mut i);
            (s, i, apagou)
        };
        assert_eq!(apagar("a\n  • x", 8), ("a\n  x".to_string(), 4, true));
        assert_eq!(apagar("12. ", 4), (String::new(), 0, true));
        assert_eq!(apagar("• x", 5), ("• x".to_string(), 5, false));
        assert_eq!(apagar("• x", 4), ("x".to_string(), 0, true));
        // Enter num subnível continua no mesmo nível.
        let (mut s, mut i) = ("    ◦ b\n".to_string(), "    ◦ b\n".len());
        formatar(&mut s, &mut i);
        assert_eq!(s, "    ◦ b\n    ◦ ");
    }
    #[test]
    fn formatar_ao_digitar_como_no_powerpoint() {
        // Digita letra a letra, como no palco.
        let digitar = |inicio: &str, teclas: &str| {
            let (mut s, mut i) = (inicio.to_string(), inicio.len());
            for ch in teclas.chars() {
                s.insert(i, ch);
                i += ch.len_utf8();
                formatar(&mut s, &mut i);
                assert!(s.is_char_boundary(i) && i <= s.len());
            }
            (s, i)
        };
        assert_eq!(digitar("", "* item").0, "• item");
        assert_eq!(digitar("a\n  ", "* b").0, "a\n  • b");
        assert_eq!(digitar("", "- fala").0, "— fala");
        assert_eq!(digitar("", "isto - aquilo").0, "isto — aquilo");
        assert_eq!(digitar("", "a--b").0, "a—b");
        assert_eq!(digitar("", "a -> b <-- c => d <=> e").0, "a → b ← c ⇒ d ⇔ e");
        assert_eq!(digitar("", "(c) (r) (tm) f(c) ...").0, "© ® ™ f(c) …");
        assert_eq!(digitar("", "1/2 x 11/2 1o 2a 10a ab1o você ").0, "½ x 11/2 1º 2ª 10ª ab1o você ");
        assert_eq!(digitar("", "\"oi\" d'água 'x'").0, "“oi” d’água ‘x’");
        assert_eq!(digitar("x-y 1-2 ", "").0, "x-y 1-2 ");
        // Enter continua a lista; Enter no item vazio a encerra.
        assert_eq!(digitar("• um", "\ndois").0, "• um\n• dois");
        assert_eq!(digitar("  • um", "\n").0, "  • um\n  • ");
        assert_eq!(digitar("• um\n• ", "\n").0, "• um\n");
        assert_eq!(digitar("9. nove", "\n").0, "9. nove\n10. ");
        assert_eq!(digitar("1. a\n2. ", "\n"), ("1. a\n".to_string(), 5));
        assert_eq!(digitar("texto", "\n").0, "texto\n");
        // Desligado, nada muda.
        let mut s = "* ".to_string();
        let mut i = 2;
        corrigir(&mut s, &mut i, &Configuracao { formatar_ao_digitar: false, ..Configuracao::default() });
        assert_eq!(s, "* ");
    }
    #[test]
    fn regras_respeitam_utf8_e_preservam_sufixo() {
        let c = Configuracao {
            autocorrecao: true,
            ..Configuracao::default()
        };
        let mut s = "ação nao fim".to_string();
        let mut cursor = "ação nao ".len();
        corrigir(&mut s, &mut cursor, &c);
        assert_eq!(s, "ação não fim");
        assert_eq!(cursor, "ação não ".len());
    }
    #[test]
    fn capitalizacao_e_regras_sao_opcionais() {
        let mut s = "voce ".to_string();
        let mut i = s.len();
        corrigir(&mut s, &mut i, &Configuracao { capitalizacao: false, ..Configuracao::default() });
        assert_eq!(s, "voce ");
        let c = Configuracao {
            capitalizacao: true,
            ..Configuracao::default()
        };
        let mut s = "Olá! é".to_string();
        let mut i = s.len();
        corrigir(&mut s, &mut i, &c);
        assert_eq!(s, "Olá! É");
        assert_eq!(i, s.len());
    }
}
