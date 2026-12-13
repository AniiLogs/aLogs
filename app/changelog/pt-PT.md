# aLogs — notas de atualização (Português)

## 0.1.40

### Novidades
- **O aLogs no seu idioma:** a aplicação, tudo o que mostra sobre o jogo, os mapas e avisos do Sanctum Helper, a área de notificação, as janelas de atualização, o instalador e estas notas de atualização, nos 13 idiomas do jogo. **Usar o idioma do jogo** (Definições gerais › Geral, ativado por predefinição) segue o idioma que escolheu no Aniimo, e muda com ele quando o altera lá. Desative-o para escolher um idioma; com sessão iniciada, esse é o idioma da sua conta AniiLogs, o mesmo do site, por isso alterá-lo num dos dois altera ambos. Os nomes próprios do jogo usam os termos do jogo nesse idioma.
- **Os ecrãs do jogo são lidos em todos os idiomas:** com o Aniimo em qualquer um dos seus 13 idiomas, o aLogs passa a ler os seus ecrãs (barra do chefe, ecrãs de resultados, Dados de batalha, Simulador de Holobatalha, Roubo dos Ovos, o seu Perfil) nesse idioma, com as próprias palavras do jogo, por isso as suas partidas são registadas e enviadas seja qual for o idioma em que joga. Nada para instalar: quando o Windows não tem reconhecimento de texto para o idioma (tailandês, ou chinês, japonês, coreano e russo sem o seu OCR do Windows), o aLogs lê-o com o seu próprio leitor de texto incorporado. Os nomes dos jogadores também passam a ser lidos em caracteres chineses, japoneses e tailandeses.
- **Quando o jogo está a ser executado como administrador,** o Painel e a página do Sanctum Helper indicam-no: o Windows impede então que a tecla de manter e o botão do comando do Sanctum Helper e os toques automáticos do aLogs cheguem ao jogo. Inicie o jogo normalmente ou prima **Deixar o aLogs chegar ao jogo**: após um pedido de administrador do Windows, o medidor e o Sanctum Helper são executados como administrador até o jogo fechar (a janela do aLogs nunca).
- **Definições gerais › Conta:** a tua conta AniiLogs num só sítio: iniciar e terminar sessão, a tua personagem ligada, quem pode ver o teu perfil (Público, Personalizado ou Privado), o nome com que o site te mostra, quem pode ver As minhas partidas, ser encontrado pelo nome de apresentação ou em motores de busca, e Mostrar o meu estado online. Ficam guardadas na tua conta, por isso Editar perfil no site e o aLogs coincidem sempre. (Antes estavam em Classificações › Conta e só no site.)
- **Beta Menu › Formulas** (testers): as verificações do guia de fórmulas que ainda precisam de ser testadas no jogo, um cartão cada: que habilidade de que Aniimo causa o efeito, o que experimentar, e uma caixa de resposta e outra de comentário. As respostas de todos aparecem logo, para veres o que falta testar.
- **Plug-ins feitos por outras pessoas:** o aLogs já pode instalar plug-ins criados fora do aLogs, depois de a AniiLogs os analisar e assinar. Cada um tem o seu lugar na barra lateral, com interruptor e página próprios, e quando sai uma versão aprovada mais recente aparece **Atualização disponível** por baixo do nome: um clique instala-a, sem reiniciar o aLogs. Definições gerais › Plug-ins mostra a lista. O Sanctum Helper é o primeiro: as suas atualizações, incluindo novos mapas do Sanctum, já podem chegar sozinhas, entre atualizações do aLogs.
- **Modo de programador, para quem cria plug-ins:** arranca o aLogs com `--dev-plugins` para correres também o teu próprio plug-in não assinado a partir de `%LOCALAPPDATA%\aLogs\plugins-dev`. Uma faixa indica que está ligado, e nada é enviado para as classificações até o aLogs voltar a arrancar normalmente.
- **O Sanctum Helper atualiza-se sozinho:** agora vem das suas próprias versões (github.com/AniiLogs/SanctumHelper) e fica na pasta de plug-ins do aLogs, como todos os plug-ins. Quando a AniiLogs aprova uma versão nova, aparece **Atualização disponível** por baixo do nome.
- **O modo de programador acrescenta Definições gerais › Plug-ins:** com `--dev-plugins`, abre a pasta de plug-ins e desliga por completo qualquer plug-in (sem lugar na barra lateral, nada por cima do jogo) até o voltares a ligar.
- **Instala tu mesmo os plug-ins aprovados:** Definições gerais › Plug-ins mostra os plug-ins que a AniiLogs aprovou. **Instalar** acrescenta um com um clique; fica com o seu lugar na barra lateral e atualiza-se da mesma forma. (O modo de programador continua a acrescentar a pasta de plug-ins e os interruptores que desligam um plug-in por completo.)
- **Os plug-ins aprovados atualizam-se assim que os criadores publicam:** a AniiLogs aprova um plug-in uma vez, e cada nova versão no seu próprio repositório mostra **Atualização disponível** por baixo do nome, verificada com a impressão digital do ficheiro dada pelo GitHub. Uma versão que a AniiLogs retire deixa de correr até à seguinte.
- **As atualizações de plug-ins aparecem em cerca de 15 minutos:** o aLogs procura-as a cada 15 minutos, também minimizado ou na bandeja, e sempre que abres Definições gerais › Plug-ins ou a página de um plug-in.
- **A versão de cada plug-in num relance:** aparece por baixo do nome do plug-in na barra lateral («v1.0.2»). Quando há uma atualização, o aviso de atualização ocupa o seu lugar.
- **A versão do aLogs ao lado do nome na barra lateral:** «v0.1.40», ou com o número da beta em âmbar numa beta («v0.1.40 B14»).
- **Acerca › Procurar atualizações também verifica cada plug-in,** para que a atualização de um plug-in apareça por baixo do nome ao mesmo tempo que a do aLogs.
- **Aniimo Outings, um plug-in novo, vem com o aLogs e está ligado:** lê o ecrã de recompensas quando os teus Aniimo voltam de uma saída e envia o que trouxeram para o AniiLogs, para as tabelas de saque. Não tem lugar na barra lateral: se não o quiseres, desliga-o em Definições gerais › Plug-ins; fica desligado.

### Melhorias
- **Pronto para a atualização da Temporada 2 de Aniimo (10 dez.):** o medidor e as classificações conhecem os chefes novos e alterados, as semanas de Interlink vão até 18 de janeiro e o Sanctum Helper tem mapas das novas disposições de Sanctum.
- **Uma dica para mapas de Sanctum imediatos:** com Configurações › Vídeo › Iluminação Global Pré-calculada desligada no jogo, a página do Sanctum Helper sugere ligá-la. O jogo passa a indicar que Sanctum carrega, e o Sanctum Helper mostra logo o seu mapa em vez de esperar até reconhecer o seu minimapa.
- **O Sanctum Helper distingue com mais segurança Sanctums parecidos:** quando dois esquemas parecem iguais no seu minimapa, compara as partes em que os mapas diferem, e espera em vez de adivinhar enquanto ambos ainda corresponderem ao que explorou.
- **Comunicar um problema envia as linhas em que o jogo carrega as suas áreas,** do próprio registo do jogo, para que um Sanctum mal identificado possa ser comparado com o que o jogo carregou.
- **Os seus controlos voltam assim que o aLogs captura o ecrã:** no Roubo dos Ovos, na Interligação e no Simulador de Holobatalha, o aLogs retém os seus controlos só até o ecrã ser lido e as capturas de ecrã guardadas; o envio é feito em segundo plano. No ecrã de ranque do Roubo dos Ovos, voltam após 15 s no máximo, e o ecrã continua a ser lido e enviado.
- **Tudo o que o aLogs mostra está agora no seu idioma,** incluindo as mensagens do servidor do AniiLogs (início de sessão, fotos do perfil, Comunicar um problema, a linha das classificações no Painel), as etiquetas do mapa, a bússola e os nomes das teclas do Sanctum Helper, as descrições dos plug-ins e a janela de idioma do instalador.
- **Atualizado com a atualização do jogo de 11 de dez. (build 4168523):** os chefes renomeados (Alpha Thunderstorm Turbo, Alpha Jartillary) e os nomes novos que o jogo acrescentou são conhecidos nas 13 línguas, por isso o medidor e as classificações mostram-nos como o jogo.

### Correções
- **O navegador de disposições do Sanctum Helper mostra todas com o jogo fechado:** sem o Aniimo aberto, mostrava uma imagem partida em cada uma.
- **Servidor da Europa: o Sanctum Helper vê as suas partidas do Roubo dos Ovos.** O servidor da Europa dá nomes aos servidores de jogo de forma diferente das Américas e da Ásia-Pacífico, por isso o aLogs nunca sabia que estava numa partida lá.
- **Associar personagem funciona mesmo que o aLogs tenha arrancado antes de entrares no jogo,** e a app mostra quando o teu Perfil está a ser lido.
- **As partidas do Roubo dos Ovos voltam a enviar os clips:** desde a atualização do jogo de 11 de dez., alguns medidores não enviavam clips com uma partida.
- **Plug-ins: "Verificar agora" volta a poder ser clicado depois da primeira verificação.**
- **Atualizar um plug-in enquanto o jogo corre como administrador já não o estraga até reiniciar** (o Sanctum Helper perdia o mapa).
- **Simulador: abrir um baú de recompensa junto ao portão de saída já não retém as tuas ações durante 8 segundos.**
- **Simulador: o ecrã de Engenhocas volta a ler todas as engenhocas desde a Temporada 2** (só lia algumas).
- **Simulador: o teu comando já não chega ao jogo enquanto o aLogs lê o ecrã de Engenhocas.**
- **As partidas de Interlink voltam a levar a imagem de Formação** (o ecrã de Formação tem um título novo desde a Temporada 2).
- **Simulador: uma Engenhoca de Núcleo melhorada (Final) volta a contar 3 escolhas,** por isso todas as engenhocas são lidas.

## 0.1.39

### Novidades
- **Os usos das habilidades dos seus Aniimo de apoio são contados:** o aLogs conta quantas vezes usa as Habilidades de Núcleo dos seus três Aniimo de apoio e o seu Supremo num combate da Interligação, e envia as contagens com a partida.
- **Abrir pasta do Player.log:** um botão no Painel que abre a pasta do registo do próprio jogo.
- **O seu ping, em Definições gerais › Rede:** o aLogs mede o seu ping para o servidor do jogo a cada poucos segundos enquanto o separador está aberto, e mostra quanto tempo o jogo demorou a ligar-se ao servidor próprio de cada zona (mundo partilhado, o seu próprio mundo, masmorras).
- **O seu ping no jogo (Rede › Mostrar o meu ping no jogo, ativado por predefinição):** no canto inferior esquerdo, desenhado como o jogo desenha o seu UID no canto inferior direito. O separador Rede indica também a região do servidor e os servidores que recebem o ping.

### Melhorias
- **As partidas do Simulador de Holobatalha indicam em que forma estava cada Aniimo,** lida a partir do seu cartão no ecrã de Vitória.
- **Só as partidas vão para as classificações da Interligação:** o seu melhor resultado do menu do jogo fica no seu próprio registo de pontuações, e só é enviado quando o site conta as pontuações do menu para a sua conta.
- **Mais leve para o seu PC durante uma partida do Roubo dos Ovos:** enquanto nenhum ecrã está aberto, o aLogs olha para o topo da imagem do jogo, onde aparecem a barra de um chefe e o título do ecrã final, e lê esse título algumas vezes por segundo. Antes, copiava a janela inteira a cada olhar e lia todas as caixas de texto de cada vez. O ecrã final continua a ser retido no momento em que aparece, e depois é lido e enviado.
- **O Sanctum Helper é mais leve para o seu PC numa partida do Roubo dos Ovos:** olha para o minimapa 30 vezes por segundo (antes 60) e desenha o seu mapa até 30 vezes por segundo (antes 60), e descobrir onde está demora entre um quarto e pouco mais de metade do tempo que demorava, consoante o mapa (continua a ser cerca de 15 vezes por segundo). A seta, o cone de visão e o mapa movem-se em passos de 1/30 s.
- **A opção de Desempenho "Redesenhar o mapa de canto enquanto se move" desapareceu:** não mudava nada, as duas escolhas desenhavam o mapa da mesma forma.
- **Roubo dos Ovos: o Painel indica "extração" numa partida de que saiu,** a palavra do próprio jogo (antes dizia "fuga").

### Correções
- **A Oferta especial do líder é lida mesmo quando as personagens atrás do ecrã de Formação se movem,** e lida de novo depois de os lugares mudarem.
- **O saque do Roubo dos Ovos de um milhão ou mais é lido (até 999 999 999):** um saque de sete dígitos perdia o último dígito, por isso a partida era enviada sem o saque e não aparecia na classificação de saque.
- **Simulador de Holobatalha: o MVP nunca fica de fora da equipa,** mesmo quando outro Aniimo é muito parecido com ele: o cartão de MVP é comparado com a formação do ecrã de Detalhes do treino.
