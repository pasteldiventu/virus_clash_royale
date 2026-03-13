# Virus Joke

Pacote simples para Linux `x86_64` com um binario Rust que toca um arquivo MP3 uma vez por minuto.

## Jeito mais facil

1. Extraia o `.zip`.
2. Clique em `Instalar Virus Joke.desktop`.
3. Se o ambiente pedir confianca/permissao de execucao, permita.

O instalador:

- copia o programa para `~/.local/opt/virus_joke`
- cria um atalho no menu de aplicativos
- tenta instalar `mpv` automaticamente no Arch Linux quando necessario
- inicia o programa no final da instalacao

## Outras opcoes

- `Abrir Virus Joke.desktop`: executa direto da pasta extraida, sem instalar
- `Desinstalar Virus Joke.desktop`: remove a instalacao do usuario atual

## Caso o ambiente bloqueie clique duplo

Se o gerenciador de arquivos nao deixar executar o `.desktop`, rode:

```bash
chmod +x ./*.desktop install.sh uninstall.sh virus_joke
./install.sh
```
