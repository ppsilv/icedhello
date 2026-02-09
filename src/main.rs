use iced::widget::{
    checkbox, column, container, horizontal_space, row, slider, text,
};
use iced::{Alignment, Color, Element, Length, Settings, Application, Command, Theme, BorderRadius};
use iced::widget::Container; // Adicione esta linha para importar o tipo Container
use std::io::{self, IsTerminal};

struct RackBox {
    // Estado dos sliders
    sensor_rack_value: u8,
    sensor_1_value: u8,
    sensor_2_value: u8,
    sensor_3_value: u8,
    raspi001_value: u8,
    raspi002_value: u8,
    raspi003_value: u8,
    raspi004_value: u8,
    // Estado dos checkboxes
    modem_vivo: bool,
    raspi001_dns_dhcp: bool,
    er605_roteador: bool,
    switch_gerenciavel: bool,
    raspi004_servidor1: bool,
    orange01_serv_dados: bool,
    modem_tim: bool,
    raspi002_servidor2: bool,
    raspi003_servidor3: bool,
    switch_nao_gerenciavel: bool,
}

#[derive(Debug, Clone)]
enum Message {
    SensorRackChanged(u8),
    Sensor1Changed(u8),
    Sensor2Changed(u8),
    Sensor3Changed(u8),
    Raspi001Changed(u8),
    Raspi002Changed(u8),
    Raspi003Changed(u8),
    Raspi004Changed(u8),
    ModemVivoToggled(bool),
    Raspi001DnsDhcpToggled(bool),
    Er605RoteadorToggled(bool),
    SwitchGerenciavelToggled(bool),
    Raspi004Servidor1Toggled(bool),
    Orange01ServDadosToggled(bool),
    ModemTimToggled(bool),
    Raspi002Servidor2Toggled(bool),
    Raspi003Servidor3Toggled(bool),
    SwitchNaoGerenciavelToggled(bool),
}

impl Application for RackBox {
    type Message = Message;
    type Theme = Theme;
    type Executor = iced::executor::Default;
    type Flags = ();

    fn new(_flags: ()) -> (Self, Command<Message>) {
        (
            RackBox {
                sensor_rack_value: 50,
                sensor_1_value: 30,
                sensor_2_value: 40,
                sensor_3_value: 60,
                raspi001_value: 70,
                raspi002_value: 80,
                raspi003_value: 90,
                raspi004_value: 10,
                modem_vivo: false,
                raspi001_dns_dhcp: false,
                er605_roteador: false,
                switch_gerenciavel: false,
                raspi004_servidor1: false,
                orange01_serv_dados: false,
                modem_tim: false,
                raspi002_servidor2: false,
                raspi003_servidor3: false,
                switch_nao_gerenciavel: false,
            },
            Command::none(),
        )
    }

    fn title(&self) -> String {
        String::from("RackBox - Monitoramento")
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::SensorRackChanged(value) => self.sensor_rack_value = value,
            Message::Sensor1Changed(value) => self.sensor_1_value = value,
            Message::Sensor2Changed(value) => self.sensor_2_value = value,
            Message::Sensor3Changed(value) => self.sensor_3_value = value,
            Message::Raspi001Changed(value) => self.raspi001_value = value,
            Message::Raspi002Changed(value) => self.raspi002_value = value,
            Message::Raspi003Changed(value) => self.raspi003_value = value,
            Message::Raspi004Changed(value) => self.raspi004_value = value,
            Message::ModemVivoToggled(value) => self.modem_vivo = value,
            Message::Raspi001DnsDhcpToggled(value) => self.raspi001_dns_dhcp = value,
            Message::Er605RoteadorToggled(value) => self.er605_roteador = value,
            Message::SwitchGerenciavelToggled(value) => self.switch_gerenciavel = value,
            Message::Raspi004Servidor1Toggled(value) => self.raspi004_servidor1 = value,
            Message::Orange01ServDadosToggled(value) => self.orange01_serv_dados = value,
            Message::ModemTimToggled(value) => self.modem_tim = value,
            Message::Raspi002Servidor2Toggled(value) => self.raspi002_servidor2 = value,
            Message::Raspi003Servidor3Toggled(value) => self.raspi003_servidor3 = value,
            Message::SwitchNaoGerenciavelToggled(value) => self.switch_nao_gerenciavel = value,
        }
        Command::none()
    }

    fn view(&self) -> Element<Message> {
        // Função para criar um container com estilo personalizado
        fn styled_container(content: Element<'static, Message>, background: Color) -> Container<'static, Message> {
            container(content)
                .padding(10)
                .style(move |_theme: &Theme| {
                    container::Appearance {
                        background: Some(background.into()),
                        border_radius: BorderRadius::from(5.0),
                        ..Default::default()
                    }
                })
        }

        // Container 1: Temperatura
        let temperatura_container = styled_container(
            column![
                text("Temperatura").size(30),
                row![
                    text("Sensor Rack"),
                    horizontal_space(Length::Fixed(10.0)),
                    slider(0..=100, self.sensor_rack_value, Message::SensorRackChanged)
                        .width(Length::Fixed(200.0)),
                ]
                .align_items(Alignment::Center),
                styled_container(
                    column![
                        text("Lab Teto").size(20),
                        row![
                            text("Sensor 1"),
                            horizontal_space(Length::Fixed(10.0)),
                            slider(0..=100, self.sensor_1_value, Message::Sensor1Changed)
                                .width(Length::Fixed(150.0)),
                        ],
                        row![
                            text("Sensor 2"),
                            horizontal_space(Length::Fixed(10.0)),
                            slider(0..=100, self.sensor_2_value, Message::Sensor2Changed)
                                .width(Length::Fixed(150.0)),
                        ],
                        row![
                            text("Sensor 3"),
                            horizontal_space(Length::Fixed(10.0)),
                            slider(0..=100, self.sensor_3_value, Message::Sensor3Changed)
                                .width(Length::Fixed(150.0)),
                        ],
                    ]
                    .into(),
                    Color::from_rgb8(173, 216, 230) // Azul claro
                ),
                styled_container(
                    column![
                        text("Servidores").size(20),
                        row![
                            text("raspi001"),
                            horizontal_space(Length::Fixed(10.0)),
                            slider(0..=100, self.raspi001_value, Message::Raspi001Changed)
                                .width(Length::Fixed(150.0)),
                        ],
                        row![
                            text("raspi002"),
                            horizontal_space(Length::Fixed(10.0)),
                            slider(0..=100, self.raspi002_value, Message::Raspi002Changed)
                                .width(Length::Fixed(150.0)),
                        ],
                        row![
                            text("raspi003"),
                            horizontal_space(Length::Fixed(10.0)),
                            slider(0..=100, self.raspi003_value, Message::Raspi003Changed)
                                .width(Length::Fixed(150.0)),
                        ],
                        row![
                            text("raspi004"),
                            horizontal_space(Length::Fixed(10.0)),
                            slider(0..=100, self.raspi004_value, Message::Raspi004Changed)
                                .width(Length::Fixed(150.0)),
                        ],
                    ]
                    .into(),
                    Color::from_rgb8(173, 216, 230) // Azul claro
                ),
            ]
            .into(),
            Color::from_rgb8(211, 211, 211) // Cinza claro
        )
        .width(Length::FillPortion(1));

        // Container 2: Tensões e Correntes
        let tensoes_correntes_container = styled_container(
            column![
                text("Tensões e Correntes").size(30),
                styled_container(
                    column![
                        text("5Volts").size(20),
                        row![text("Tensão"), horizontal_space(Length::Fixed(10.0)), text("5")],
                        row![text("Corrente"), horizontal_space(Length::Fixed(10.0)), text("5")],
                    ]
                    .into(),
                    Color::from_rgb8(255, 182, 193) // Rosa claro
                ),
                styled_container(
                    column![
                        text("12Volts").size(20),
                        row![text("Tensão"), horizontal_space(Length::Fixed(10.0)), text("12")],
                        row![text("Corrente"), horizontal_space(Length::Fixed(10.0)), text("12")],
                    ]
                    .into(),
                    Color::from_rgb8(255, 165, 0) // Laranja
                ),
            ]
            .into(),
            Color::from_rgb8(211, 211, 211) // Cinza claro
        )
        .width(Length::FillPortion(1));

        // Container 3: Máquinas Online no RACK
        let maquinas_online_container = styled_container(
            column![
                text("Máquinas Online no RACK").size(30),
                styled_container(
                    column![
                        text("Grupo 1").size(20),
                        checkbox("Modem Vivo", self.modem_vivo, Message::ModemVivoToggled),
                        checkbox(
                            "raspi001 DNS-DHCP",
                            self.raspi001_dns_dhcp,
                            Message::Raspi001DnsDhcpToggled
                        ),
                        checkbox("ER605 - Roteador", self.er605_roteador, Message::Er605RoteadorToggled),
                        checkbox(
                            "Switch Gerenciável",
                            self.switch_gerenciavel,
                            Message::SwitchGerenciavelToggled
                        ),
                        checkbox(
                            "raspi004 Servidor 1",
                            self.raspi004_servidor1,
                            Message::Raspi004Servidor1Toggled
                        ),
                    ]
                    .into(),
                    Color::from_rgb8(255, 255, 153) // Amarelo claro
                ),
                styled_container(
                    column![
                        text("Grupo 2").size(20),
                        checkbox(
                            "orange01 Serv.Dados",
                            self.orange01_serv_dados,
                            Message::Orange01ServDadosToggled
                        ),
                    ]
                    .into(),
                    Color::from_rgb8(144, 238, 144) // Verde claro
                ),
                styled_container(
                    column![
                        text("Grupo 3").size(20),
                        checkbox("Modem Tim", self.modem_tim, Message::ModemTimToggled),
                        checkbox(
                            "raspi002 Servidor 2",
                            self.raspi002_servidor2,
                            Message::Raspi002Servidor2Toggled
                        ),
                        checkbox(
                            "raspi003 Servidor 3",
                            self.raspi003_servidor3,
                            Message::Raspi003Servidor3Toggled
                        ),
                        checkbox(
                            "Switch Não Gerenciável",
                            self.switch_nao_gerenciavel,
                            Message::SwitchNaoGerenciavelToggled
                        ),
                    ]
                    .into(),
                    Color::from_rgb8(0, 255, 255) // Ciano
                ),
            ]
            .into(),
            Color::from_rgb8(211, 211, 211) // Cinza claro
        )
        .width(Length::FillPortion(1));

        // Layout principal: 3 containers lado a lado
        row![temperatura_container, tensoes_correntes_container, maquinas_online_container]
            .spacing(10)
            .padding(10)
            .into()
    }

    fn theme(&self) -> Theme {
        Theme::Light
    }

    fn scale_factor(&self) -> f64 {
        1.0
    }

    fn subscription(&self) -> iced::Subscription<Message> {
        iced::Subscription::none()
    }
}

fn main() -> iced::Result {
        // Check if standard output is a terminal
//    if io::stdout().is_terminal() {
//        println!("VOCE TEM QUE RODAR NO CONSOLE E NÃO NO TERMINAL.");
//        Ok(())
//    } else {
//        println!("The application is not running from a terminal (e.g., output is piped or redirected).");
      println!("Running icedhello: Se não rodar lembrese esse programa não executade um terminal ssh");
      RackBox::run(Settings::default())
//    }
}
