use crate::ui::system::{
    components::{system_language::LanguageModel, system_region::RegionModel},
    system_page::SystemPageMsg,
};
use relm4::{
    adw::{self, prelude::*},
    gtk,
    prelude::*,
};
use std::{convert::identity, process::Command};

#[derive(Debug)]
pub struct SystemRegionLanguagePage {
    default_display_lang: String,
    language_dialog: Option<Controller<LanguageModel>>,
    region_dialog: Option<Controller<RegionModel>>,
    is_rebuilded: bool,
}

#[derive(Debug)]
pub enum SystemRegionLanguageMsg {
    ShowLanguageDialog,
    ShowRegionDialog,
    // single line nix path, argument and value
    SetDefaultDisplayLang(String),
    Rebuild(String, String), // val, arg
    Close,
    LogOut,
    DoneRebuild,
}

#[relm4::component(pub)]
impl Component for SystemRegionLanguagePage {
    type Init = ();
    type Input = SystemRegionLanguageMsg;
    type Output = SystemPageMsg;
    type CommandOutput = ();

    view! {
        adw::NavigationPage {
            set_title: "Region and language",
            adw::ToolbarView {
                set_top_bar_style: adw::ToolbarStyle::Flat,
                add_top_bar = &adw::HeaderBar {},
                add_top_bar = &adw::Banner {
                    set_align: gtk::Align::Fill,
                    set_vexpand: true,
                    set_title: "Language and format will be changed after next login",
                    #[watch]
                    set_revealed: model.is_rebuilded,
                    set_button_label: Some("Log out..."),
                    connect_button_clicked => SystemRegionLanguageMsg::LogOut,
                },
                adw::PreferencesPage {
                    adw::PreferencesGroup {
                        gtk::Box {
                            set_margin_top: 10,
                            set_hexpand: true,
                            gtk::Label {
                                set_halign: gtk::Align::Center,
                                set_label: "Filesystem locations which are selected by system apps, such as Files",
                                add_css_class: "dim-label",
                            },
                        },
                    },
                    adw::PreferencesGroup {
                      set_title: "User",
                        adw::ActionRow {
                            set_title: "Language",
                            set_activatable: true,
                            connect_activated => SystemRegionLanguageMsg::ShowLanguageDialog,
                            add_suffix = &gtk::Label {
                                #[watch]
                                set_label: &model.default_display_lang,
                                add_css_class: "dim-label",

                            },
                        },
                        adw::ActionRow {
                            set_title: "Region",
                            set_activatable: true,
                            connect_activated => SystemRegionLanguageMsg::ShowRegionDialog,
                            add_suffix = &gtk::Label {
                              set_label: "test region",
                              add_css_class: "dim-label",

                            }
                        },
                    },
                }
            }
        }
    }
    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = SystemRegionLanguagePage {
            default_display_lang: String::new(),
            language_dialog: None,
            region_dialog: None,
            is_rebuilded: false,
        };

        let widgets = view_output!();
        ComponentParts { model, widgets }
    }
    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, root: &Self::Root) {
        match message {
            SystemRegionLanguageMsg::ShowLanguageDialog => {
                let language_dialog = LanguageModel::builder()
                    .launch(())
                    .forward(sender.input_sender(), identity);
                self.language_dialog = Some(language_dialog);

                if let Some(d) = &self.language_dialog {
                    d.widget().present(Some(root));
                }
            }
            SystemRegionLanguageMsg::ShowRegionDialog => {
                let region_dialog = RegionModel::builder()
                    .launch(())
                    .forward(sender.input_sender(), identity);
                self.region_dialog = Some(region_dialog);

                if let Some(d) = &self.region_dialog {
                    d.widget().present(Some(root));
                }
            }
            SystemRegionLanguageMsg::SetDefaultDisplayLang(lang) => {
                self.default_display_lang = lang;
            }
            SystemRegionLanguageMsg::Rebuild(argument, value) => {
                sender.output(SystemPageMsg::Rebuild(argument, value));
                sender.input(SystemRegionLanguageMsg::Close);
                sender.input(SystemRegionLanguageMsg::DoneRebuild);
            }
            SystemRegionLanguageMsg::Close => {
                if let Some(d) = &self.language_dialog {
                    d.widget().close();
                }
            }
            SystemRegionLanguageMsg::LogOut => {
                let _a = Command::new("gnome-session-quit")
                    .arg("--logout")
                    .output()
                    .expect("failed to execute process");
            }
            SystemRegionLanguageMsg::DoneRebuild => {
                self.is_rebuilded = true; // show logout banner
            }
        }
    }
}
