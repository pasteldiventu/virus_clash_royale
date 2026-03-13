use std::{
    env,
    fs,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

const INTERVALO_REPRODUCAO: Duration = Duration::from_secs(60);

fn main() {
    if let Err(erro) = run() {
        eprintln!("erro: {erro}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let arquivo_mp3 = descobrir_mp3()?;

    println!("mp3 selecionado: {}", arquivo_mp3.display());
    println!("tocando uma vez por minuto. pressione Ctrl+C para sair.");

    loop {
        let inicio = Instant::now();
        tocar_arquivo(&arquivo_mp3)?;
        let tempo_restante = INTERVALO_REPRODUCAO.saturating_sub(inicio.elapsed());
        thread::sleep(tempo_restante);
    }
}

fn descobrir_mp3() -> Result<PathBuf, String> {
    if let Some(caminho) = env::args().nth(1) {
        let arquivo = PathBuf::from(caminho);
        validar_mp3(&arquivo)?;
        return Ok(arquivo);
    }

    for diretorio in diretorios_candidatos()? {
        if let Some(arquivo) = primeiro_mp3_em(&diretorio)? {
            return Ok(arquivo);
        }
    }

    Err("nenhum arquivo .mp3 encontrado nos caminhos padrao; passe o caminho do arquivo como argumento".to_string())
}

fn diretorios_candidatos() -> Result<Vec<PathBuf>, String> {
    let mut diretorios = Vec::new();

    if let Some(diretorio) = env::var_os("VIRUS_JOKE_ASSET_DIR").map(PathBuf::from) {
        diretorios.push(diretorio);
    }

    if let Some(diretorio) = diretorio_por_argv0()? {
        diretorios.push(diretorio);
    }

    if let Some(diretorio) = diretorio_do_executavel()? {
        diretorios.push(diretorio);
    }

    let diretorio_atual =
        env::current_dir().map_err(|erro| format!("nao foi possivel ler o diretorio atual: {erro}"))?;
    diretorios.push(diretorio_atual);

    let mut unicos = Vec::new();
    for diretorio in diretorios {
        if !unicos.iter().any(|item| item == &diretorio) {
            unicos.push(diretorio);
        }
    }

    Ok(unicos)
}

fn diretorio_por_argv0() -> Result<Option<PathBuf>, String> {
    let Some(argv0) = env::args_os().next() else {
        return Ok(None);
    };

    let caminho = PathBuf::from(argv0);
    let absoluto = if caminho.is_absolute() {
        caminho
    } else {
        env::current_dir()
            .map_err(|erro| format!("nao foi possivel ler o diretorio atual: {erro}"))?
            .join(caminho)
    };

    Ok(absoluto.parent().map(Path::to_path_buf))
}

fn diretorio_do_executavel() -> Result<Option<PathBuf>, String> {
    let executavel =
        env::current_exe().map_err(|erro| format!("nao foi possivel localizar o executavel atual: {erro}"))?;

    Ok(executavel.parent().map(Path::to_path_buf))
}

fn primeiro_mp3_em(diretorio: &Path) -> Result<Option<PathBuf>, String> {
    let mut arquivos_mp3 = fs::read_dir(diretorio)
        .map_err(|erro| format!("nao foi possivel listar {}: {erro}", diretorio.display()))?
        .filter_map(Result::ok)
        .map(|entrada| entrada.path())
        .filter(|caminho| {
            caminho.is_file()
                && caminho
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("mp3"))
        })
        .collect::<Vec<_>>();

    arquivos_mp3.sort();
    Ok(arquivos_mp3.into_iter().next())
}

fn validar_mp3(caminho: &Path) -> Result<(), String> {
    if !caminho.exists() {
        return Err(format!("arquivo nao encontrado: {}", caminho.display()));
    }

    if !caminho.is_file() {
        return Err(format!("o caminho nao e um arquivo: {}", caminho.display()));
    }
    let extensao_valida = caminho
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("mp3"));

    if !extensao_valida {
        return Err(format!("o arquivo precisa ser .mp3: {}", caminho.display()));
    }

    Ok(())
}

fn tocar_arquivo(caminho: &Path) -> Result<(), String> {
    println!("reproduzindo {}", caminho.display());

    let players = [
        ("mpv", vec!["--no-video", "--really-quiet"]),
        ("ffplay", vec!["-nodisp", "-autoexit", "-loglevel", "error"]),
        ("mpg123", vec!["-q"]),
    ];

    let mut ultimo_erro = None;

    for (player, argumentos_base) in players {
        let status = Command::new(player)
            .args(argumentos_base)
            .arg(caminho)
            .status();

        match status {
            Ok(status) if status.success() => return Ok(()),
            Ok(status) => {
                ultimo_erro = Some(format!("{player} saiu com status {status}"));
            }
            Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => continue,
            Err(erro) => {
                ultimo_erro = Some(format!("falha ao executar {player}: {erro}"));
            }
        }
    }

    Err(ultimo_erro.unwrap_or_else(|| {
        "nenhum player encontrado. no Arch Linux, instale um com: sudo pacman -S mpv".to_string()
    }))
}
