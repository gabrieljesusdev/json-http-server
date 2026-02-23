# JSON JSON HTTP Server

Crie um servidor HTTP simples a partir de arquivos de configuração JSON.
Útil para criar mocks rápidos de backend para desenvolvimento frontend ou prototipagem.

## Funcionalidades

- Defina rotas HTTP e respostas usando arquivos JSON
- Suporta vários métodos HTTP (GET, POST, PUT, PATCH, DELETE)
- Personalize códigos de status HTTP e corpos JSON nas respostas
- CLI leve e fácil de usar

## Instalação

Tenha o Rust instalado. Se não tiver, instale-o em [https://rust-lang.org/learn/get-started/](https://rust-lang.org/learn/get-started/).

Clone o repositório e instale a CLI via Cargo:

```sh
cargo install --path .
```

Isso irá compilar e instalar o binário `json-server` no seu sistema.

## Uso

Prepare um arquivo JSON com as rotas HTTP. Por exemplo, salve como `routes.json`.

Rode o servidor com:

```sh
json-server --route-file routes.json --port 8080 --host 127.0.0.1
```

- `--route-file` (obrigatório): Caminho para o arquivo JSON de rotas
- `--port` (opcional): Porta que o servidor irá escutar (padrão: 8080)
- `--host` (opcional): Endereço host (padrão: 127.0.0.1)

Exemplo de comando usando padrões:

```sh
json-server --route-file routes.json
```

O servidor iniciará e servirá as rotas definidas no seu arquivo JSON.

## Formato do arquivo de rotas

O arquivo JSON deve conter um array de definições de rotas, onde cada rota possui:

- `path` (string): Caminho URL (ex.: `/api/users`)
- `method` (string): Método HTTP (GET, POST, PUT, PATCH, DELETE)
- `response`: Objeto contendo:
	- `status` (inteiro): Código HTTP a retornar (ex.: 200)
	- `body` (JSON): Objeto ou array JSON retornado como corpo da resposta

Exemplo de definição de rota:

```json
[
	{
		"path": "/hello",
		"method": "GET",
		"response": {
			"status": 200,
			"body": {"message": "Olá, mundo!"}
		}
	}
]
```