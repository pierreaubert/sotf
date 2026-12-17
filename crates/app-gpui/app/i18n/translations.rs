use super::language::Language;
use super::pseudo::{pseudo_borrowed, pseudo_owned, pseudo_static};
use crate::app::types::{RecordingStep, RoomEqStep, SpinoramaStep};

#[derive(Debug, Clone, Copy)]
pub struct MultiCaptureTranslations {
    stages: [&'static str; 10],
    pub launcher: &'static str,
    pub launcher_aria: &'static str,
    pub title: &'static str,
    pub back: &'static str,
    pub back_aria: &'static str,
    pub plan: &'static str,
    pub raw: &'static str,
    pub processed: &'static str,
    pub load: &'static str,
    pub record: &'static str,
    pub cancel: &'static str,
    pub process: &'static str,
    pub import: &'static str,
    pub overview: &'static str,
    pub setup_hint: &'static str,
    pub validation_hint: &'static str,
    pub initial_hint: &'static str,
    pub loaded_plan: &'static str,
    pub qa: &'static str,
    pub manifest: &'static str,
    pub legacy_busy: &'static str,
    pub imported: &'static str,
}

impl MultiCaptureTranslations {
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                stages: [
                    "No plan loaded",
                    "Loading",
                    "Ready",
                    "Recording",
                    "Cancelling",
                    "Raw session ready",
                    "Processing",
                    "Complete",
                    "Cancelled",
                    "Failed",
                ],
                launcher: "Multi-mic capture",
                launcher_aria: "Open simultaneous multi-microphone capture",
                title: "Multi-microphone RoomEQ capture",
                back: "Back to recording",
                back_aria: "Return to the regular recording wizard",
                plan: "Session plan JSON",
                raw: "Raw directory (new for recording)",
                processed: "Processed directory (new)",
                load: "Load and review plan",
                record: "Record all microphones",
                cancel: "Cancel recording",
                process: "Process raw session",
                import: "Import into RoomEQ",
                overview: "2–4 simultaneous microphones · sequential source sweeps · offline clock correction",
                setup_hint: "Output directories must be new; their parent directories must exist. Keep microphones stationary, gains fixed, and the room quiet.",
                validation_hint: "Validation does not certify hardware or take quality. Processing must finish before another operation; only recording can be cancelled.",
                initial_hint: "Load a plan and review microphone geometry, device routes, calibration, and fixed gains before recording. Existing raw sessions can be processed without loading a plan.",
                loaded_plan: "Loaded plan",
                qa: "Capture QA",
                manifest: "RoomEQ manifest",
                legacy_busy: "Finish the current recording operation first",
                imported: "Imported processed measurements with capture provenance. Open RoomEQ to configure optimization.",
            },
            Language::French => Self {
                stages: [
                    "Aucun plan chargé",
                    "Chargement",
                    "Prêt",
                    "Enregistrement",
                    "Annulation",
                    "Session brute prête",
                    "Traitement",
                    "Terminé",
                    "Annulé",
                    "Échec",
                ],
                launcher: "Capture multi-microphones",
                launcher_aria: "Ouvrir la capture simultanée multi-microphones",
                title: "Capture RoomEQ multi-microphones",
                back: "Retour à l’enregistrement",
                back_aria: "Revenir à l’assistant d’enregistrement",
                plan: "Plan de session JSON",
                raw: "Dossier brut (nouveau pour enregistrer)",
                processed: "Dossier traité (nouveau)",
                load: "Charger et vérifier le plan",
                record: "Enregistrer tous les microphones",
                cancel: "Annuler l’enregistrement",
                process: "Traiter la session brute",
                import: "Importer dans RoomEQ",
                overview: "2 à 4 microphones simultanés · balayages successifs des sources · correction des horloges hors ligne",
                setup_hint: "Les dossiers de sortie doivent être nouveaux et leurs dossiers parents doivent exister. Gardez les microphones immobiles, les gains fixes et la pièce silencieuse.",
                validation_hint: "La validation ne garantit ni le matériel ni la qualité des prises. Le traitement doit se terminer avant toute autre opération ; seul l’enregistrement peut être annulé.",
                initial_hint: "Chargez un plan et vérifiez la géométrie des microphones, le routage, l’étalonnage et les gains fixes avant d’enregistrer. Les sessions brutes existantes peuvent être traitées sans charger de plan.",
                loaded_plan: "Plan chargé",
                qa: "Qualité de la capture",
                manifest: "Manifeste RoomEQ",
                legacy_busy: "Terminez d’abord l’enregistrement en cours",
                imported: "Mesures traitées importées avec leur provenance. Ouvrez RoomEQ pour configurer l’optimisation.",
            },
            Language::German => Self {
                stages: [
                    "Kein Plan geladen",
                    "Laden",
                    "Bereit",
                    "Aufnahme",
                    "Abbruch läuft",
                    "Rohdaten bereit",
                    "Verarbeitung",
                    "Abgeschlossen",
                    "Abgebrochen",
                    "Fehlgeschlagen",
                ],
                launcher: "Mehrmikrofonaufnahme",
                launcher_aria: "Gleichzeitige Mehrmikrofonaufnahme öffnen",
                title: "RoomEQ-Mehrmikrofonaufnahme",
                back: "Zurück zur Aufnahme",
                back_aria: "Zum Aufnahmeassistenten zurückkehren",
                plan: "Sitzungsplan als JSON",
                raw: "Rohdatenordner (für Aufnahme neu)",
                processed: "Verarbeiteter Ausgabeordner (neu)",
                load: "Plan laden und prüfen",
                record: "Alle Mikrofone aufnehmen",
                cancel: "Aufnahme abbrechen",
                process: "Rohdaten verarbeiten",
                import: "In RoomEQ importieren",
                overview: "2–4 gleichzeitige Mikrofone · aufeinanderfolgende Quellensweeps · nachträgliche Taktkorrektur",
                setup_hint: "Ausgabeordner müssen neu sein; ihre übergeordneten Ordner müssen existieren. Mikrofone nicht bewegen, Verstärkung beibehalten und den Raum ruhig halten.",
                validation_hint: "Die Prüfung bestätigt weder Hardware noch Aufnahmequalität. Die Verarbeitung muss vor weiteren Vorgängen enden; nur Aufnahmen können abgebrochen werden.",
                initial_hint: "Vor der Aufnahme einen Plan laden und Mikrofongeometrie, Geräterouten, Kalibrierung und feste Verstärkung prüfen. Vorhandene Rohdaten können ohne geladenen Plan verarbeitet werden.",
                loaded_plan: "Geladener Plan",
                qa: "Aufnahmeprüfung",
                manifest: "RoomEQ-Manifest",
                legacy_busy: "Zuerst den laufenden Aufnahmevorgang abschließen",
                imported: "Verarbeitete Messungen mit Aufnahmeherkunft importiert. RoomEQ öffnen, um die Optimierung einzurichten.",
            },
            Language::Spanish => Self {
                stages: [
                    "Sin plan cargado",
                    "Cargando",
                    "Listo",
                    "Grabando",
                    "Cancelando",
                    "Sesión bruta lista",
                    "Procesando",
                    "Completado",
                    "Cancelado",
                    "Error",
                ],
                launcher: "Captura multimicrófono",
                launcher_aria: "Abrir captura simultánea multimicrófono",
                title: "Captura RoomEQ multimicrófono",
                back: "Volver a la grabación",
                back_aria: "Volver al asistente de grabación",
                plan: "Plan de sesión JSON",
                raw: "Directorio bruto (nuevo para grabar)",
                processed: "Directorio procesado (nuevo)",
                load: "Cargar y revisar el plan",
                record: "Grabar todos los micrófonos",
                cancel: "Cancelar grabación",
                process: "Procesar sesión bruta",
                import: "Importar a RoomEQ",
                overview: "2–4 micrófonos simultáneos · barridos sucesivos de fuentes · corrección de relojes sin conexión",
                setup_hint: "Los directorios de salida deben ser nuevos y sus directorios padre deben existir. Mantenga los micrófonos inmóviles, las ganancias fijas y la sala en silencio.",
                validation_hint: "La validación no certifica el hardware ni la calidad de las tomas. El procesamiento debe terminar antes de otra operación; solo la grabación puede cancelarse.",
                initial_hint: "Cargue un plan y revise la geometría, las rutas, la calibración y las ganancias fijas antes de grabar. Las sesiones brutas existentes pueden procesarse sin cargar un plan.",
                loaded_plan: "Plan cargado",
                qa: "Calidad de captura",
                manifest: "Manifiesto RoomEQ",
                legacy_busy: "Termine primero la grabación actual",
                imported: "Mediciones procesadas importadas con su procedencia. Abra RoomEQ para configurar la optimización.",
            },
        }
    }

    #[cfg(not(target_os = "ios"))]
    #[must_use]
    pub fn stage(self, stage: sotf_audio_player::ui_models::capture::CaptureStage) -> &'static str {
        use sotf_audio_player::ui_models::capture::CaptureStage;
        self.stages[match stage {
            CaptureStage::Empty => 0,
            CaptureStage::Loading => 1,
            CaptureStage::Ready => 2,
            CaptureStage::Recording => 3,
            CaptureStage::Cancelling => 4,
            CaptureStage::RawReady => 5,
            CaptureStage::Processing => 6,
            CaptureStage::Complete => 7,
            CaptureStage::Cancelled => 8,
            CaptureStage::Failed => 9,
        }]
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RoomEqEasyTranslations {
    language: Language,
    pub layout: &'static str,
    pub stereo20_description: &'static str,
    pub stereo21_description: &'static str,
    pub surround51_description: &'static str,
    pub measured_roles: &'static str,
    pub channels_loaded: &'static str,
}

impl RoomEqEasyTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                language,
                layout: "Speaker layout",
                stereo20_description: "Stereo correction without crossover routing.",
                stereo21_description: "Stereo plus subwoofer with standard LR24 bass management.",
                surround51_description: "5.1 surround with standard LR24 bass management and editable routing.",
                measured_roles: "Required measured channels",
                channels_loaded: "channels loaded",
            },
            Language::French => Self {
                language,
                layout: "Configuration des enceintes",
                stereo20_description: "Correction stéréo sans routage de filtre répartiteur.",
                stereo21_description: "Stéréo avec caisson et gestion standard des graves LR24.",
                surround51_description: "Surround 5.1 avec gestion standard des graves LR24 et routage modifiable.",
                measured_roles: "Canaux mesurés requis",
                channels_loaded: "canaux chargés",
            },
            Language::German => Self {
                language,
                layout: "Lautsprecheranordnung",
                stereo20_description: "Stereokorrektur ohne Frequenzweichen-Routing.",
                stereo21_description: "Stereo plus Subwoofer mit standardmäßigem LR24-Bassmanagement.",
                surround51_description: "5.1-Surround mit LR24-Bassmanagement und bearbeitbarem Routing.",
                measured_roles: "Erforderliche Messkanäle",
                channels_loaded: "Kanäle geladen",
            },
            Language::Spanish => Self {
                language,
                layout: "Configuración de altavoces",
                stereo20_description: "Corrección estéreo sin enrutamiento de cruce.",
                stereo21_description: "Estéreo con subwoofer y gestión de graves LR24 estándar.",
                surround51_description: "Sonido envolvente 5.1 con gestión LR24 y enrutamiento editable.",
                measured_roles: "Canales medidos necesarios",
                channels_loaded: "canales cargados",
            },
        }
    }

    #[must_use]
    pub fn description(
        self,
        layout: sotf_audio_player::room_eq_types::RoomEqEasyLayout,
    ) -> &'static str {
        use sotf_audio_player::room_eq_types::RoomEqEasyLayout;
        match layout {
            RoomEqEasyLayout::Stereo20 => self.stereo20_description,
            RoomEqEasyLayout::Stereo21 => self.stereo21_description,
            RoomEqEasyLayout::Surround51 => self.surround51_description,
        }
    }

    #[must_use]
    pub fn configuration_title(
        self,
        layout: sotf_audio_player::room_eq_types::RoomEqEasyLayout,
        channel_count: usize,
    ) -> String {
        format!(
            "{} — {} ({} {})",
            self.layout,
            layout.label(),
            channel_count,
            self.channels_loaded
        )
    }

    #[must_use]
    pub fn invalid_layout(
        self,
        error: &sotf_audio_player::room_eq_types::RoomEqEasyLayoutError,
    ) -> String {
        let detail = error.to_string();
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).invalid_layout(error),
            ),
            Language::English => {
                format!("The measurements do not match the selected layout: {detail}")
            }
            Language::French => {
                format!("Les mesures ne correspondent pas à la configuration choisie : {detail}")
            }
            Language::German => {
                format!("Die Messungen passen nicht zur gewählten Anordnung: {detail}")
            }
            Language::Spanish => {
                format!("Las mediciones no coinciden con la configuración elegida: {detail}")
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct HeadphoneEasyTranslations {
    language: Language,
    pub title: &'static str,
    pub description: &'static str,
    pub safety: &'static str,
    pub apply: &'static str,
    pub undo: &'static str,
    pub edit_in_studio: &'static str,
    pub no_result: &'static str,
    pub no_undo: &'static str,
    pub restored: &'static str,
}

impl HeadphoneEasyTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                language,
                title: "Easy listening chain",
                description: "Creates an editable safety preamp → Headphone EQ → ISO-226 loudness-compensation chain.",
                safety: "Assumes a calibrated 70 dB SPL listening level and an 83 dB SPL reference. Start playback low: compensation and preamp headroom do not replace hearing-safe volume limits.",
                apply: "Apply easy chain",
                undo: "Undo",
                edit_in_studio: "Edit in Studio",
                no_result: "No optimization result to apply",
                no_undo: "No Headphone easy-mode apply to undo",
                restored: "Restored the previous DSP chain",
            },
            Language::French => Self {
                language,
                title: "Chaîne d’écoute simplifiée",
                description: "Crée une chaîne modifiable : préampli de sécurité → égalisation casque → compensation de sonie ISO 226.",
                safety: "Suppose un niveau d’écoute calibré à 70 dB SPL et une référence à 83 dB SPL. Commencez à faible volume : la compensation et la réserve du préampli ne remplacent pas une limite d’écoute sûre.",
                apply: "Appliquer la chaîne",
                undo: "Annuler",
                edit_in_studio: "Modifier dans Studio",
                no_result: "Aucun résultat d’optimisation à appliquer",
                no_undo: "Aucune application simplifiée du casque à annuler",
                restored: "Chaîne DSP précédente restaurée",
            },
            Language::German => Self {
                language,
                title: "Einfache Hörkette",
                description: "Erstellt eine editierbare Kette: Sicherheitsvorverstärkung → Kopfhörer-EQ → ISO-226-Lautheitskompensation.",
                safety: "Setzt einen kalibrierten Hörpegel von 70 dB SPL und 83 dB SPL Referenz voraus. Starten Sie leise: Kompensation und Vorverstärker-Headroom ersetzen keine sichere Lautstärkebegrenzung.",
                apply: "Einfache Kette anwenden",
                undo: "Rückgängig",
                edit_in_studio: "In Studio bearbeiten",
                no_result: "Kein Optimierungsergebnis zum Anwenden",
                no_undo: "Keine einfache Kopfhörer-Anwendung zum Rückgängigmachen",
                restored: "Vorherige DSP-Kette wiederhergestellt",
            },
            Language::Spanish => Self {
                language,
                title: "Cadena de escucha sencilla",
                description: "Crea una cadena editable: preamplificador de seguridad → EQ de auriculares → compensación de sonoridad ISO 226.",
                safety: "Supone un nivel de escucha calibrado de 70 dB SPL y una referencia de 83 dB SPL. Empieza con volumen bajo: la compensación y el margen del preamplificador no sustituyen un límite auditivo seguro.",
                apply: "Aplicar cadena sencilla",
                undo: "Deshacer",
                edit_in_studio: "Editar en Studio",
                no_result: "No hay un resultado de optimización que aplicar",
                no_undo: "No hay una aplicación sencilla de auriculares que deshacer",
                restored: "Se restauró la cadena DSP anterior",
            },
        }
    }

    #[must_use]
    pub fn applied(self, filters: usize, preamp_db: f64) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).applied(filters, preamp_db),
            ),
            Language::French => format!(
                "Chaîne casque sûre appliquée ({filters} filtres, préampli {preamp_db:.1} dB)"
            ),
            Language::German => format!(
                "Sichere Kopfhörerkette angewendet ({filters} Filter, {preamp_db:.1} dB Vorverstärkung)"
            ),
            Language::Spanish => format!(
                "Cadena segura de auriculares aplicada ({filters} filtros, preamplificador {preamp_db:.1} dB)"
            ),
            Language::English => format!(
                "Applied safe Headphone chain ({filters} filters, {preamp_db:.1} dB preamp)"
            ),
        }
    }

    #[must_use]
    pub fn summary(self, filters: usize, preamp_db: f64) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).summary(filters, preamp_db),
            ),
            Language::French => format!(
                "{filters} filtres appliqués avec un préampli de sécurité de {preamp_db:.1} dB ; gain automatique de sonie activé."
            ),
            Language::German => format!(
                "{filters} Filter mit {preamp_db:.1} dB Sicherheitsvorverstärkung angewendet; Lautheits-Autogain ist aktiv."
            ),
            Language::Spanish => format!(
                "{filters} filtros aplicados con preamplificador de seguridad de {preamp_db:.1} dB; la ganancia automática de sonoridad está activa."
            ),
            Language::English => format!(
                "Applied {filters} filters with {preamp_db:.1} dB safety preamp; loudness auto-gain is enabled."
            ),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct HeadphoneEqDeliveryDescriptions {
    pub apply_export_description: &'static str,
    pub export_description: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct HeadphoneEqTranslations {
    pub delivery: HeadphoneEqDeliveryDescriptions,
    pub title: &'static str,
    pub measurement_step: &'static str,
    pub optimization_step: &'static str,
    pub listen_step: &'static str,
    pub close: &'static str,
    pub back: &'static str,
    pub select_measurement: &'static str,
    pub select_measurement_description: &'static str,
    pub measurement_file: &'static str,
    pub measurement_file_description: &'static str,
    pub no_file_selected: &'static str,
    pub headphone_search: &'static str,
    pub search_placeholder: &'static str,
    pub available_headphones: &'static str,
    pub frequency_response: &'static str,
    pub configure_optimization: &'static str,
    pub configure_optimization_description: &'static str,
    pub custom_target_curve: &'static str,
    pub generate_headphone_eq: &'static str,
    pub listen_preview: &'static str,
    pub listen_preview_description: &'static str,
    pub optimization_results: &'static str,
    pub response_visualization: &'static str,
    pub eq_filters: &'static str,
    pub no_results: &'static str,
    pub no_results_description: &'static str,
    pub apply_export: &'static str,
    pub export: &'static str,
    pub no_target_curve: &'static str,
}

impl HeadphoneEqTranslations {
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                title: "Headphone EQ",
                measurement_step: "Measurement",
                optimization_step: "Optimization",
                listen_step: "Listen",
                close: "Close",
                back: "Back",
                select_measurement: "Select Measurement",
                select_measurement_description: "Choose your headphone measurement source.",
                measurement_file: "Measurement File",
                measurement_file_description: "Select a CSV file with your headphone's frequency-response measurement.",
                no_file_selected: "No file selected",
                headphone_search: "Headphone Search",
                search_placeholder: "Type to search headphones…",
                available_headphones: "Available Headphones",
                frequency_response: "Frequency Response",
                configure_optimization: "Configure Optimization",
                configure_optimization_description: "Set the optimization parameters for headphone EQ.",
                custom_target_curve: "Custom Target Curve",
                generate_headphone_eq: "Generate Headphone EQ",
                listen_preview: "Listen & Preview",
                listen_preview_description: "Preview the optimized EQ and apply it to playback.",
                optimization_results: "Optimization Results",
                response_visualization: "Response Visualization",
                eq_filters: "EQ Filters",
                no_results: "No Results",
                no_results_description: "Go back and run optimization to generate an EQ curve.",
                apply_export: "Apply & Export",
                delivery: HeadphoneEqDeliveryDescriptions {
                    apply_export_description: "Apply the EQ to playback or export it in various formats.",
                    export_description: "Select an export format and save the EQ.",
                },
                export: "Export",
                no_target_curve: "No target curve selected",
            },
            Language::French => Self {
                title: "Égalisation casque",
                measurement_step: "Mesure",
                optimization_step: "Optimisation",
                listen_step: "Écoute",
                close: "Fermer",
                back: "Retour",
                select_measurement: "Sélectionner une mesure",
                select_measurement_description: "Choisissez la source de mesure de votre casque.",
                measurement_file: "Fichier de mesure",
                measurement_file_description: "Sélectionnez un fichier CSV contenant la réponse en fréquence du casque.",
                no_file_selected: "Aucun fichier sélectionné",
                headphone_search: "Recherche de casque",
                search_placeholder: "Rechercher un casque…",
                available_headphones: "Casques disponibles",
                frequency_response: "Réponse en fréquence",
                configure_optimization: "Configurer l’optimisation",
                configure_optimization_description: "Définissez les paramètres d’optimisation de l’égalisation casque.",
                custom_target_curve: "Courbe cible personnalisée",
                generate_headphone_eq: "Générer l’égalisation casque",
                listen_preview: "Écouter et prévisualiser",
                listen_preview_description: "Prévisualisez l’égalisation optimisée et appliquez-la à la lecture.",
                optimization_results: "Résultats de l’optimisation",
                response_visualization: "Visualisation de la réponse",
                eq_filters: "Filtres d’égalisation",
                no_results: "Aucun résultat",
                no_results_description: "Revenez en arrière et lancez l’optimisation pour générer une courbe.",
                apply_export: "Appliquer et exporter",
                delivery: HeadphoneEqDeliveryDescriptions {
                    apply_export_description: "Appliquez l’égalisation à la lecture ou exportez-la dans divers formats.",
                    export_description: "Sélectionnez un format d’exportation et enregistrez l’égalisation.",
                },
                export: "Exporter",
                no_target_curve: "Aucune courbe cible sélectionnée",
            },
            Language::German => Self {
                title: "Kopfhörer-EQ",
                measurement_step: "Messung",
                optimization_step: "Optimierung",
                listen_step: "Anhören",
                close: "Schließen",
                back: "Zurück",
                select_measurement: "Messung auswählen",
                select_measurement_description: "Wählen Sie die Messquelle für Ihren Kopfhörer.",
                measurement_file: "Messdatei",
                measurement_file_description: "Wählen Sie eine CSV-Datei mit dem Frequenzgang des Kopfhörers.",
                no_file_selected: "Keine Datei ausgewählt",
                headphone_search: "Kopfhörersuche",
                search_placeholder: "Kopfhörer suchen…",
                available_headphones: "Verfügbare Kopfhörer",
                frequency_response: "Frequenzgang",
                configure_optimization: "Optimierung konfigurieren",
                configure_optimization_description: "Legen Sie die Optimierungsparameter für den Kopfhörer-EQ fest.",
                custom_target_curve: "Benutzerdefinierte Zielkurve",
                generate_headphone_eq: "Kopfhörer-EQ erzeugen",
                listen_preview: "Anhören und Vorschau",
                listen_preview_description: "Hören Sie den optimierten EQ vor und wenden Sie ihn auf die Wiedergabe an.",
                optimization_results: "Optimierungsergebnisse",
                response_visualization: "Frequenzgangdarstellung",
                eq_filters: "EQ-Filter",
                no_results: "Keine Ergebnisse",
                no_results_description: "Gehen Sie zurück und starten Sie die Optimierung, um eine EQ-Kurve zu erzeugen.",
                apply_export: "Anwenden und exportieren",
                delivery: HeadphoneEqDeliveryDescriptions {
                    apply_export_description: "Wenden Sie den EQ auf die Wiedergabe an oder exportieren Sie ihn.",
                    export_description: "Wählen Sie ein Exportformat und speichern Sie den EQ.",
                },
                export: "Exportieren",
                no_target_curve: "Keine Zielkurve ausgewählt",
            },
            Language::Spanish => Self {
                title: "EQ de auriculares",
                measurement_step: "Medición",
                optimization_step: "Optimización",
                listen_step: "Escuchar",
                close: "Cerrar",
                back: "Atrás",
                select_measurement: "Seleccionar medición",
                select_measurement_description: "Elige la fuente de medición de tus auriculares.",
                measurement_file: "Archivo de medición",
                measurement_file_description: "Selecciona un archivo CSV con la respuesta en frecuencia de los auriculares.",
                no_file_selected: "Ningún archivo seleccionado",
                headphone_search: "Buscar auriculares",
                search_placeholder: "Buscar auriculares…",
                available_headphones: "Auriculares disponibles",
                frequency_response: "Respuesta en frecuencia",
                configure_optimization: "Configurar optimización",
                configure_optimization_description: "Define los parámetros de optimización del EQ de auriculares.",
                custom_target_curve: "Curva objetivo personalizada",
                generate_headphone_eq: "Generar EQ de auriculares",
                listen_preview: "Escuchar y previsualizar",
                listen_preview_description: "Previsualiza el EQ optimizado y aplícalo a la reproducción.",
                optimization_results: "Resultados de la optimización",
                response_visualization: "Visualización de la respuesta",
                eq_filters: "Filtros de EQ",
                no_results: "Sin resultados",
                no_results_description: "Vuelve atrás y ejecuta la optimización para generar una curva de EQ.",
                apply_export: "Aplicar y exportar",
                delivery: HeadphoneEqDeliveryDescriptions {
                    apply_export_description: "Aplica el EQ a la reproducción o expórtalo en varios formatos.",
                    export_description: "Selecciona un formato de exportación y guarda el EQ.",
                },
                export: "Exportar",
                no_target_curve: "No hay ninguna curva objetivo seleccionada",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct StreamsTranslations {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub no_saved_streams: &'static str,
    pub name: &'static str,
    pub seekable: &'static str,
    pub live: &'static str,
    pub url_placeholder: &'static str,
    pub save: &'static str,
    pub play: &'static str,
    pub queue: &'static str,
    pub remove: &'static str,
}

impl StreamsTranslations {
    #[must_use]
    pub fn edit_station(language: Language) -> &'static str {
        match language {
            Language::English => "Edit",
            Language::French => "Modifier",
            Language::German => "Bearbeiten",
            Language::Spanish => "Editar",
            Language::Pseudo => "[Ëdit ···]",
        }
    }

    #[must_use]
    pub fn add_station(language: Language) -> &'static str {
        match language {
            Language::English => "Add station",
            Language::French => "Ajouter une station",
            Language::German => "Sender hinzufügen",
            Language::Spanish => "Añadir emisora",
            Language::Pseudo => "[Ådd ståtiøn ···]",
        }
    }

    #[must_use]
    pub fn cancel_station(language: Language) -> &'static str {
        match language {
            Language::English => "Cancel",
            Language::French => "Annuler",
            Language::German => "Abbrechen",
            Language::Spanish => "Cancelar",
            Language::Pseudo => "[Cåncel ···]",
        }
    }

    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                title: "Streams",
                subtitle: "HTTPS streams, local SOTF media URLs, HLS, Spotify, and Tidal",
                no_saved_streams: "No saved streams",
                name: "Name",
                seekable: "Seekable",
                live: "Live",
                url_placeholder: "https://example.com/live.m3u8 or spotify:track:id",
                save: "Save",
                play: "Play",
                queue: "Queue",
                remove: "Remove",
            },
            Language::French => Self {
                title: "Flux",
                subtitle: "Flux HTTPS, URL multimédias SOTF locales, HLS, Spotify et Tidal",
                no_saved_streams: "Aucun flux enregistré",
                name: "Nom",
                seekable: "Navigation possible",
                live: "En direct",
                url_placeholder: "https://exemple.fr/direct.m3u8 ou spotify:track:id",
                save: "Enregistrer",
                play: "Lire",
                queue: "File d’attente",
                remove: "Supprimer",
            },
            Language::German => Self {
                title: "Streams",
                subtitle: "HTTPS-Streams, lokale SOTF-Medien-URLs, HLS, Spotify und Tidal",
                no_saved_streams: "Keine gespeicherten Streams",
                name: "Name",
                seekable: "Suchlauf möglich",
                live: "Live",
                url_placeholder: "https://beispiel.de/live.m3u8 oder spotify:track:id",
                save: "Speichern",
                play: "Abspielen",
                queue: "Warteschlange",
                remove: "Entfernen",
            },
            Language::Spanish => Self {
                title: "Emisiones",
                subtitle: "Emisiones HTTPS, URL multimedia locales de SOTF, HLS, Spotify y Tidal",
                no_saved_streams: "No hay emisiones guardadas",
                name: "Nombre",
                seekable: "Permite desplazamiento",
                live: "En directo",
                url_placeholder: "https://ejemplo.es/directo.m3u8 o spotify:track:id",
                save: "Guardar",
                play: "Reproducir",
                queue: "Cola",
                remove: "Eliminar",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PlaylistTranslations {
    language: Language,
    pub title: &'static str,
    pub import_m3u8: &'static str,
    pub new_playlist: &'static str,
    pub undo_delete: &'static str,
    pub create_playlist: &'static str,
    pub save_queue_as_playlist: &'static str,
    pub rename_playlist: &'static str,
    pub name_placeholder: &'static str,
    pub save: &'static str,
    pub cancel: &'static str,
    pub delete_confirmation: &'static str,
    pub delete: &'static str,
    pub empty_state: &'static str,
    pub open: &'static str,
    pub rename: &'static str,
    pub add_selected_library_album: &'static str,
    pub add_selected_queue_album: &'static str,
    pub queue: &'static str,
    pub play: &'static str,
    pub export_m3u8: &'static str,
    pub delete_playlist: &'static str,
    pub empty_playlist: &'static str,
    pub up: &'static str,
    pub down: &'static str,
    pub remove: &'static str,
}

impl PlaylistTranslations {
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                language,
                title: "Playlists",
                import_m3u8: "Import M3U8",
                new_playlist: "New playlist",
                undo_delete: "Undo delete",
                create_playlist: "Create playlist",
                save_queue_as_playlist: "Save queue as playlist",
                rename_playlist: "Rename playlist",
                name_placeholder: "Playlist name",
                save: "Save",
                cancel: "Cancel",
                delete_confirmation: "Delete playlist? This cannot be undone.",
                delete: "Delete",
                empty_state: "No playlists yet. Create one to save a queue collection.",
                open: "Open",
                rename: "Rename",
                add_selected_library_album: "Add selected library album",
                add_selected_queue_album: "Add selected queue album",
                queue: "Queue",
                play: "Play",
                export_m3u8: "Export M3U8",
                delete_playlist: "Delete playlist",
                empty_playlist: "This playlist is empty.",
                up: "Up",
                down: "Down",
                remove: "Remove",
            },
            Language::French => Self {
                language,
                title: "Listes de lecture",
                import_m3u8: "Importer M3U8",
                new_playlist: "Nouvelle liste",
                undo_delete: "Annuler la suppression",
                create_playlist: "Créer une liste",
                save_queue_as_playlist: "Enregistrer la file comme liste",
                rename_playlist: "Renommer la liste",
                name_placeholder: "Nom de la liste",
                save: "Enregistrer",
                cancel: "Annuler",
                delete_confirmation: "Supprimer la liste ? Cette action est irréversible.",
                delete: "Supprimer",
                empty_state: "Aucune liste pour le moment. Créez-en une pour enregistrer une file d’attente.",
                open: "Ouvrir",
                rename: "Renommer",
                add_selected_library_album: "Ajouter l’album sélectionné de la bibliothèque",
                add_selected_queue_album: "Ajouter l’album sélectionné de la file",
                queue: "File d’attente",
                play: "Lire",
                export_m3u8: "Exporter en M3U8",
                delete_playlist: "Supprimer la liste",
                empty_playlist: "Cette liste est vide.",
                up: "Monter",
                down: "Descendre",
                remove: "Retirer",
            },
            Language::German => Self {
                language,
                title: "Wiedergabelisten",
                import_m3u8: "M3U8 importieren",
                new_playlist: "Neue Wiedergabeliste",
                undo_delete: "Löschen rückgängig",
                create_playlist: "Wiedergabeliste erstellen",
                save_queue_as_playlist: "Warteschlange als Wiedergabeliste speichern",
                rename_playlist: "Wiedergabeliste umbenennen",
                name_placeholder: "Name der Wiedergabeliste",
                save: "Speichern",
                cancel: "Abbrechen",
                delete_confirmation: "Wiedergabeliste löschen? Dies kann nicht rückgängig gemacht werden.",
                delete: "Löschen",
                empty_state: "Noch keine Wiedergabelisten. Erstellen Sie eine, um eine Warteschlange zu speichern.",
                open: "Öffnen",
                rename: "Umbenennen",
                add_selected_library_album: "Ausgewähltes Bibliotheksalbum hinzufügen",
                add_selected_queue_album: "Ausgewähltes Warteschlangenalbum hinzufügen",
                queue: "Warteschlange",
                play: "Abspielen",
                export_m3u8: "M3U8 exportieren",
                delete_playlist: "Wiedergabeliste löschen",
                empty_playlist: "Diese Wiedergabeliste ist leer.",
                up: "Nach oben",
                down: "Nach unten",
                remove: "Entfernen",
            },
            Language::Spanish => Self {
                language,
                title: "Listas de reproducción",
                import_m3u8: "Importar M3U8",
                new_playlist: "Nueva lista",
                undo_delete: "Deshacer eliminación",
                create_playlist: "Crear lista",
                save_queue_as_playlist: "Guardar cola como lista",
                rename_playlist: "Renombrar lista",
                name_placeholder: "Nombre de la lista",
                save: "Guardar",
                cancel: "Cancelar",
                delete_confirmation: "¿Eliminar la lista? Esta acción no se puede deshacer.",
                delete: "Eliminar",
                empty_state: "Aún no hay listas. Cree una para guardar una cola.",
                open: "Abrir",
                rename: "Renombrar",
                add_selected_library_album: "Añadir el álbum seleccionado de la biblioteca",
                add_selected_queue_album: "Añadir el álbum seleccionado de la cola",
                queue: "Cola",
                play: "Reproducir",
                export_m3u8: "Exportar M3U8",
                delete_playlist: "Eliminar lista",
                empty_playlist: "Esta lista está vacía.",
                up: "Subir",
                down: "Bajar",
                remove: "Quitar",
            },
        }
    }

    #[must_use]
    pub fn tracks(self, count: usize) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).tracks(count),
            ),
            Language::English => format!("{count} track{}", if count == 1 { "" } else { "s" }),
            Language::French => format!("{count} piste{}", if count == 1 { "" } else { "s" }),
            Language::German => format!("{count} Titel"),
            Language::Spanish => format!("{count} pista{}", if count == 1 { "" } else { "s" }),
        }
    }

    #[must_use]
    pub fn name_required(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).name_required(),
            ),
            Language::English => "A playlist name is required.",
            Language::French => "Un nom de liste de lecture est requis.",
            Language::German => "Ein Name für die Wiedergabeliste ist erforderlich.",
            Language::Spanish => "Se requiere un nombre para la lista.",
        }
    }

    #[must_use]
    pub fn library_database_unavailable(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).library_database_unavailable(),
            ),
            Language::English => "The local library database is not available.",
            Language::French => {
                "La base de données de la bibliothèque locale n’est pas disponible."
            }
            Language::German => "Die lokale Bibliotheksdatenbank ist nicht verfügbar.",
            Language::Spanish => "La base de datos de la biblioteca local no está disponible.",
        }
    }

    #[must_use]
    pub fn select_library_album_first(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).select_library_album_first(),
            ),
            Language::English => "Select an album in Library first.",
            Language::French => "Sélectionnez d’abord un album dans la bibliothèque.",
            Language::German => "Wählen Sie zuerst ein Album in der Bibliothek aus.",
            Language::Spanish => "Primero seleccione un álbum en la biblioteca.",
        }
    }

    #[must_use]
    pub fn select_queue_album_first(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).select_queue_album_first(),
            ),
            Language::English => "Select an album in Queue first.",
            Language::French => "Sélectionnez d’abord un album dans la file d’attente.",
            Language::German => "Wählen Sie zuerst ein Album in der Warteschlange aus.",
            Language::Spanish => "Primero seleccione un álbum en la cola.",
        }
    }

    #[must_use]
    pub fn restored(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).restored(),
            ),
            Language::English => "Playlist restored",
            Language::French => "Liste de lecture restaurée",
            Language::German => "Wiedergabeliste wiederhergestellt",
            Language::Spanish => "Lista restaurada",
        }
    }

    #[must_use]
    pub fn imported(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).imported(),
            ),
            Language::English => "Playlist imported",
            Language::French => "Liste de lecture importée",
            Language::German => "Wiedergabeliste importiert",
            Language::Spanish => "Lista importada",
        }
    }

    #[must_use]
    pub fn exported(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).exported(),
            ),
            Language::English => "Playlist exported",
            Language::French => "Liste de lecture exportée",
            Language::German => "Wiedergabeliste exportiert",
            Language::Spanish => "Lista exportada",
        }
    }
}

impl PlaylistTranslations {
    #[must_use]
    pub fn active_playlist_unavailable(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).active_playlist_unavailable(),
            ),
            Language::English => "The selected playlist could not be loaded.",
            Language::French => "La liste de lecture sélectionnée n’a pas pu être chargée.",
            Language::German => "Die ausgewählte Wiedergabeliste konnte nicht geladen werden.",
            Language::Spanish => "No se pudo cargar la lista seleccionada.",
        }
    }

    #[must_use]
    pub fn deleted_with_undo(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).deleted_with_undo(),
            ),
            Language::English => "Playlist deleted. Undo is available.",
            Language::French => "Liste de lecture supprimée. Annulation disponible.",
            Language::German => "Wiedergabeliste gelöscht. Rückgängig ist verfügbar.",
            Language::Spanish => "Lista eliminada. Puede deshacer la acción.",
        }
    }

    #[must_use]
    pub fn no_tracks_to_queue(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).no_tracks_to_queue(),
            ),
            Language::English => "This playlist has no tracks to queue.",
            Language::French => "Cette liste de lecture ne contient aucun titre à mettre en file.",
            Language::German => "Diese Wiedergabeliste enthält keine Titel für die Warteschlange.",
            Language::Spanish => "Esta lista no tiene pistas para añadir a la cola.",
        }
    }

    #[must_use]
    pub fn no_playlist_tracks_available(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).no_playlist_tracks_available(),
            ),
            Language::English => "None of this playlist’s tracks are available in the library.",
            Language::French => {
                "Aucun titre de cette liste de lecture n’est disponible dans la bibliothèque."
            }
            Language::German => {
                "Keiner der Titel dieser Wiedergabeliste ist in der Mediathek verfügbar."
            }
            Language::Spanish => "Ninguna pista de esta lista está disponible en la biblioteca.",
        }
    }

    #[must_use]
    pub fn all_tracks_already_queued(self, count: usize) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).all_tracks_already_queued(count),
            ),
            Language::English => format!("All {count} playlist tracks are already in the queue."),
            Language::French => format!("Les {count} titres de la liste sont déjà dans la file."),
            Language::German => {
                format!("Alle {count} Titel der Wiedergabeliste sind bereits in der Warteschlange.")
            }
            Language::Spanish => format!("Las {count} pistas de la lista ya están en la cola."),
        }
    }

    #[must_use]
    pub fn queued_with_missing(self, added: usize, missing: usize) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).queued_with_missing(added, missing),
            ),
            Language::English => {
                format!("Queued {added} tracks; {missing} unavailable tracks were skipped.")
            }
            Language::French => format!(
                "{added} titres ajoutés à la file ; {missing} indisponibles ont été ignorés."
            ),
            Language::German => format!(
                "{added} Titel wurden eingereiht; {missing} nicht verfügbare Titel wurden übersprungen."
            ),
            Language::Spanish => format!(
                "Se añadieron {added} pistas a la cola; se omitieron {missing} no disponibles."
            ),
        }
    }

    #[must_use]
    pub fn added_to_playlist(self, album: &str) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).added_to_playlist(album),
            ),
            Language::English => format!("Added {album} to playlist"),
            Language::French => format!("{album} ajouté à la liste de lecture"),
            Language::German => format!("{album} wurde zur Wiedergabeliste hinzugefügt"),
            Language::Spanish => format!("{album} se añadió a la lista"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PluginRackTranslations {
    pub signal_chain: &'static str,
    pub graph_routing_title: &'static str,
    pub graph_routing_description: &'static str,
    pub open_graph_view: &'static str,
    pub preset_name_placeholder: &'static str,
    pub ok: &'static str,
    pub save_new: &'static str,
    pub empty_rack: &'static str,
    pub load: &'static str,
    pub save: &'static str,
    pub applying: &'static str,
    pub no_plugin_selected: &'static str,
    pub add_plugin_to_start: &'static str,
    pub configuration: &'static str,
    pub view: &'static str,
    pub skin: &'static str,
    pub output: &'static str,
    pub binaural_preview: &'static str,
    pub plugin_presets: &'static str,
    pub plugin_configuration: &'static str,
    pub native_ui: &'static str,
    pub simple: &'static str,
    pub add_plugin_for_comparison: &'static str,
    pub move_plugin_up: &'static str,
    pub move_plugin_down: &'static str,
    pub remove_plugin: &'static str,
}

impl PluginRackTranslations {
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                signal_chain: "Signal Chain",
                graph_routing_title: "Signal chain uses graph routing",
                graph_routing_description: "The current plugin chain has parallel paths or routed bass management and cannot be shown in the linear rack. Open the graph view to inspect, edit, or remove plugins.",
                open_graph_view: "Open Graph View",
                preset_name_placeholder: "Preset name…",
                ok: "OK",
                save_new: "+ Save",
                empty_rack: "Click + to add plugins",
                load: "Load",
                save: "Save",
                applying: "Applying…",
                no_plugin_selected: "No plugin selected",
                add_plugin_to_start: "Add a plugin to get started",
                configuration: "Configuration",
                view: "View",
                skin: "Skin",
                output: "Output",
                binaural_preview: "Binaural Preview",
                plugin_presets: "Plugin presets",
                plugin_configuration: "Plugin configuration",
                native_ui: "Native UI",
                simple: "Simple",
                add_plugin_for_comparison: "Add plugin for comparison",
                move_plugin_up: "Move plugin up",
                move_plugin_down: "Move plugin down",
                remove_plugin: "Remove plugin",
            },
            Language::French => Self {
                signal_chain: "Chaîne de traitement",
                graph_routing_title: "La chaîne utilise un routage en graphe",
                graph_routing_description: "La chaîne actuelle contient des chemins parallèles ou une gestion des graves routée et ne peut pas être affichée dans le rack linéaire. Ouvrez le graphe pour inspecter, modifier ou supprimer des modules.",
                open_graph_view: "Ouvrir le graphe",
                preset_name_placeholder: "Nom du préréglage…",
                ok: "OK",
                save_new: "+ Enregistrer",
                empty_rack: "Cliquez sur + pour ajouter des modules",
                load: "Charger",
                save: "Enregistrer",
                applying: "Application…",
                no_plugin_selected: "Aucun module sélectionné",
                add_plugin_to_start: "Ajoutez un module pour commencer",
                configuration: "Configuration",
                view: "Vue",
                skin: "Habillage",
                output: "Sortie",
                binaural_preview: "Aperçu binaural",
                plugin_presets: "Préréglages du module",
                plugin_configuration: "Configuration du module",
                native_ui: "Interface native",
                simple: "Simple",
                add_plugin_for_comparison: "Ajouter un module à comparer",
                move_plugin_up: "Déplacer le module vers le haut",
                move_plugin_down: "Déplacer le module vers le bas",
                remove_plugin: "Supprimer le module",
            },
            Language::German => Self {
                signal_chain: "Signalkette",
                graph_routing_title: "Die Signalkette verwendet Graph-Routing",
                graph_routing_description: "Die aktuelle Signalkette enthält parallele Pfade oder geroutetes Bassmanagement und kann nicht im linearen Rack angezeigt werden. Öffnen Sie die Graphansicht, um Plugins zu prüfen, zu bearbeiten oder zu entfernen.",
                open_graph_view: "Graphansicht öffnen",
                preset_name_placeholder: "Preset-Name…",
                ok: "OK",
                save_new: "+ Speichern",
                empty_rack: "Mit + Plugins hinzufügen",
                load: "Laden",
                save: "Speichern",
                applying: "Wird angewendet…",
                no_plugin_selected: "Kein Plugin ausgewählt",
                add_plugin_to_start: "Fügen Sie zunächst ein Plugin hinzu",
                configuration: "Konfiguration",
                view: "Ansicht",
                skin: "Darstellung",
                output: "Ausgang",
                binaural_preview: "Binaurale Vorschau",
                plugin_presets: "Plugin-Presets",
                plugin_configuration: "Plugin-Konfiguration",
                native_ui: "Native Oberfläche",
                simple: "Einfach",
                add_plugin_for_comparison: "Plugin zum Vergleich hinzufügen",
                move_plugin_up: "Plugin nach oben verschieben",
                move_plugin_down: "Plugin nach unten verschieben",
                remove_plugin: "Plugin entfernen",
            },
            Language::Spanish => Self {
                signal_chain: "Cadena de señal",
                graph_routing_title: "La cadena usa enrutamiento por grafo",
                graph_routing_description: "La cadena actual contiene rutas paralelas o gestión de graves enrutada y no puede mostrarse en el rack lineal. Abra la vista de grafo para inspeccionar, editar o eliminar complementos.",
                open_graph_view: "Abrir vista de grafo",
                preset_name_placeholder: "Nombre del preajuste…",
                ok: "Aceptar",
                save_new: "+ Guardar",
                empty_rack: "Pulse + para añadir complementos",
                load: "Cargar",
                save: "Guardar",
                applying: "Aplicando…",
                no_plugin_selected: "Ningún complemento seleccionado",
                add_plugin_to_start: "Añada un complemento para empezar",
                configuration: "Configuración",
                view: "Vista",
                skin: "Apariencia",
                output: "Salida",
                binaural_preview: "Vista previa binaural",
                plugin_presets: "Preajustes del complemento",
                plugin_configuration: "Configuración del complemento",
                native_ui: "Interfaz nativa",
                simple: "Simple",
                add_plugin_for_comparison: "Añadir complemento para comparar",
                move_plugin_up: "Mover complemento arriba",
                move_plugin_down: "Mover complemento abajo",
                remove_plugin: "Eliminar complemento",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TutorialSlideTranslations {
    pub title: &'static str,
    pub content: &'static [&'static str],
}

#[derive(Debug, Clone, Copy)]
pub struct TutorialTranslations {
    pub screens: &'static [TutorialSlideTranslations; 7],
    pub previous: &'static str,
    pub next: &'static str,
    pub get_started: &'static str,
}

static ENGLISH_TUTORIAL_SCREENS: [TutorialSlideTranslations; 7] = [
    TutorialSlideTranslations {
        title: "Welcome to SOTF Player",
        content: &[
            "SOTF is a high-fidelity audio player with built-in DSP processing.",
            "Browse your music library, build a queue, and play through real-time audio plugins.",
            "Use the navigation bar to open Library, Queue, Studio, and the other workflows.",
        ],
    },
    TutorialSlideTranslations {
        title: "Plugin Rack",
        content: &[
            "The Studio screen hosts your plugin rack: a chain of audio processors applied in real time.",
            "Add tools such as crossfeed or Fletcher–Munson compensation for headphone listening.",
            "EQ, compressor, gate, limiter, upmixer, and more can be reordered or bypassed.",
        ],
    },
    TutorialSlideTranslations {
        title: "Recording",
        content: &[
            "Measure loudspeakers or a room with sweep signals or pink noise.",
            "Connect a calibrated microphone, select the input and output channels, and capture response data.",
            "Recordings are saved as CSV files for Room EQ optimization.",
        ],
    },
    TutorialSlideTranslations {
        title: "Spinorama EQ",
        content: &[
            "Optimize loudspeaker EQ from measurement data provided by spinorama.org.",
            "Find a model, choose a target curve, and let the optimizer design parametric EQ filters.",
            "Export the result or load it directly into the plugin rack.",
        ],
    },
    TutorialSlideTranslations {
        title: "Headphone EQ",
        content: &[
            "Match a Harman or another headphone target for accurate reproduction.",
            "Load a headphone response and optimize parametric EQ filters against the target.",
            "Choose among several optimization algorithms to refine the result.",
        ],
    },
    TutorialSlideTranslations {
        title: "Room EQ",
        content: &[
            "Correct room acoustics for stereo and multichannel systems.",
            "Use measurements or recordings to generate editable correction for each channel.",
            "Configure crossovers, target curves, and optimization modes.",
        ],
    },
    TutorialSlideTranslations {
        title: "Preferences",
        content: &[
            "Customize the theme, language, keybindings, audio device, and font scale in Settings.",
            "Manage music folders, scanner threads, and background analysis.",
            "Save and load plugin presets from Settings.",
        ],
    },
];

static FRENCH_TUTORIAL_SCREENS: [TutorialSlideTranslations; 7] = [
    TutorialSlideTranslations {
        title: "Bienvenue dans SOTF Player",
        content: &[
            "SOTF est un lecteur audio haute fidélité avec traitement DSP intégré.",
            "Parcourez votre bibliothèque, préparez une file et utilisez des modules audio en temps réel.",
            "La barre de navigation ouvre la Bibliothèque, la File d’attente, le Studio et les autres flux de travail.",
        ],
    },
    TutorialSlideTranslations {
        title: "Chaîne de modules",
        content: &[
            "L’écran Studio contient votre chaîne de modules : des processeurs audio appliqués en temps réel.",
            "Ajoutez par exemple une diaphonie croisée ou une compensation Fletcher–Munson pour l’écoute au casque.",
            "Égaliseur, compresseur, gate, limiteur, upmixer et autres peuvent être réordonnés ou contournés.",
        ],
    },
    TutorialSlideTranslations {
        title: "Enregistrement",
        content: &[
            "Mesurez des enceintes ou une pièce avec des balayages ou du bruit rose.",
            "Branchez un microphone étalonné, choisissez les canaux d’entrée et de sortie, puis capturez la réponse.",
            "Les enregistrements sont sauvegardés en CSV pour l’optimisation de la correction de salle.",
        ],
    },
    TutorialSlideTranslations {
        title: "Égalisation Spinorama",
        content: &[
            "Optimisez une enceinte à partir des mesures fournies par spinorama.org.",
            "Choisissez un modèle et une courbe cible, puis laissez l’optimiseur concevoir les filtres paramétriques.",
            "Exportez le résultat ou chargez-le directement dans la chaîne de modules.",
        ],
    },
    TutorialSlideTranslations {
        title: "Égalisation casque",
        content: &[
            "Adaptez la réponse à une cible Harman ou à une autre cible casque pour une reproduction fidèle.",
            "Chargez la réponse d’un casque et optimisez les filtres paramétriques selon la cible.",
            "Choisissez parmi plusieurs algorithmes d’optimisation pour affiner le résultat.",
        ],
    },
    TutorialSlideTranslations {
        title: "Correction de salle",
        content: &[
            "Corrigez l’acoustique d’une pièce pour les systèmes stéréo et multicanaux.",
            "Utilisez des mesures ou des enregistrements pour créer une correction modifiable par canal.",
            "Configurez les filtres de coupure, les courbes cibles et les modes d’optimisation.",
        ],
    },
    TutorialSlideTranslations {
        title: "Préférences",
        content: &[
            "Réglez le thème, la langue, les raccourcis, le périphérique audio et l’échelle de police dans Paramètres.",
            "Gérez les dossiers musicaux, les threads d’analyse et l’analyse en arrière-plan.",
            "Sauvegardez et chargez les préréglages de modules depuis Paramètres.",
        ],
    },
];

static GERMAN_TUTORIAL_SCREENS: [TutorialSlideTranslations; 7] = [
    TutorialSlideTranslations {
        title: "Willkommen bei SOTF Player",
        content: &[
            "SOTF ist ein Hi-Fi-Audioplayer mit integrierter DSP-Verarbeitung.",
            "Durchsuchen Sie Ihre Mediathek, erstellen Sie eine Warteschlange und nutzen Sie Echtzeit-Audioplugins.",
            "Über die Navigationsleiste öffnen Sie Mediathek, Warteschlange, Studio und weitere Arbeitsabläufe.",
        ],
    },
    TutorialSlideTranslations {
        title: "Plugin-Kette",
        content: &[
            "Im Studio liegt Ihre Plugin-Kette: eine Folge von Audioprozessoren, die in Echtzeit arbeitet.",
            "Fügen Sie etwa Crossfeed oder Fletcher–Munson-Kompensation für die Kopfhörerwiedergabe hinzu.",
            "EQ, Kompressor, Gate, Limiter, Upmixer und weitere Plugins lassen sich umordnen oder umgehen.",
        ],
    },
    TutorialSlideTranslations {
        title: "Aufnahme",
        content: &[
            "Messen Sie Lautsprecher oder einen Raum mit Sweeps oder rosa Rauschen.",
            "Schließen Sie ein kalibriertes Mikrofon an, wählen Sie Ein- und Ausgangskanäle und erfassen Sie die Antwort.",
            "Aufnahmen werden als CSV-Dateien für die Raum-EQ-Optimierung gespeichert.",
        ],
    },
    TutorialSlideTranslations {
        title: "Spinorama-EQ",
        content: &[
            "Optimieren Sie Lautsprecher anhand der Messdaten von spinorama.org.",
            "Wählen Sie ein Modell und eine Zielkurve; der Optimierer entwirft die parametrischen EQ-Filter.",
            "Exportieren Sie das Ergebnis oder laden Sie es direkt in die Plugin-Kette.",
        ],
    },
    TutorialSlideTranslations {
        title: "Kopfhörer-EQ",
        content: &[
            "Passen Sie den Frequenzgang für eine genaue Wiedergabe an ein Harman- oder anderes Kopfhörerziel an.",
            "Laden Sie den Kopfhörerfrequenzgang und optimieren Sie parametrische EQ-Filter für das Ziel.",
            "Wählen Sie aus mehreren Optimierungsalgorithmen, um das Ergebnis zu verfeinern.",
        ],
    },
    TutorialSlideTranslations {
        title: "Raum-EQ",
        content: &[
            "Korrigieren Sie die Raumakustik für Stereo- und Mehrkanalsysteme.",
            "Erzeugen Sie aus Messungen oder Aufnahmen eine bearbeitbare Korrektur für jeden Kanal.",
            "Konfigurieren Sie Frequenzweichen, Zielkurven und Optimierungsmodi.",
        ],
    },
    TutorialSlideTranslations {
        title: "Einstellungen",
        content: &[
            "Passen Sie unter Einstellungen Theme, Sprache, Tastenbelegung, Audiogerät und Schriftgröße an.",
            "Verwalten Sie Musikordner, Scanner-Threads und Hintergrundanalysen.",
            "Speichern und laden Sie Plugin-Presets unter Einstellungen.",
        ],
    },
];

static SPANISH_TUTORIAL_SCREENS: [TutorialSlideTranslations; 7] = [
    TutorialSlideTranslations {
        title: "Le damos la bienvenida a SOTF Player",
        content: &[
            "SOTF es un reproductor de alta fidelidad con procesamiento DSP integrado.",
            "Explore su biblioteca, prepare una cola y reproduzca con complementos de audio en tiempo real.",
            "Use la barra de navegación para abrir Biblioteca, Cola, Estudio y los demás flujos de trabajo.",
        ],
    },
    TutorialSlideTranslations {
        title: "Cadena de complementos",
        content: &[
            "La pantalla Estudio contiene la cadena de complementos: procesadores de audio aplicados en tiempo real.",
            "Añada, por ejemplo, diafonía o compensación Fletcher–Munson para escuchar con auriculares.",
            "Ecualizador, compresor, puerta, limitador, upmixer y otros se pueden reordenar u omitir.",
        ],
    },
    TutorialSlideTranslations {
        title: "Grabación",
        content: &[
            "Mida altavoces o una sala con barridos o ruido rosa.",
            "Conecte un micrófono calibrado, seleccione los canales de entrada y salida y capture la respuesta.",
            "Las grabaciones se guardan como archivos CSV para optimizar la ecualización de sala.",
        ],
    },
    TutorialSlideTranslations {
        title: "Ecualización Spinorama",
        content: &[
            "Optimice un altavoz a partir de los datos de medición de spinorama.org.",
            "Elija un modelo y una curva objetivo; el optimizador diseñará los filtros paramétricos.",
            "Exporte el resultado o cárguelo directamente en la cadena de complementos.",
        ],
    },
    TutorialSlideTranslations {
        title: "Ecualización de auriculares",
        content: &[
            "Ajuste la respuesta a un objetivo Harman u otro objetivo de auriculares para una reproducción precisa.",
            "Cargue la respuesta de unos auriculares y optimice filtros paramétricos según el objetivo.",
            "Elija entre varios algoritmos de optimización para afinar el resultado.",
        ],
    },
    TutorialSlideTranslations {
        title: "Ecualización de sala",
        content: &[
            "Corrija la acústica de una sala en sistemas estéreo y multicanal.",
            "Use mediciones o grabaciones para generar una corrección editable por canal.",
            "Configure cruces, curvas objetivo y modos de optimización.",
        ],
    },
    TutorialSlideTranslations {
        title: "Preferencias",
        content: &[
            "Configure el tema, idioma, atajos, dispositivo de audio y escala de fuente en Ajustes.",
            "Gestione carpetas de música, hilos de análisis y análisis en segundo plano.",
            "Guarde y cargue preajustes de complementos desde Ajustes.",
        ],
    },
];

impl TutorialTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                screens: &ENGLISH_TUTORIAL_SCREENS,
                previous: "Previous",
                next: "Next",
                get_started: "Get Started",
            },
            Language::French => Self {
                screens: &FRENCH_TUTORIAL_SCREENS,
                previous: "Précédent",
                next: "Suivant",
                get_started: "Commencer",
            },
            Language::German => Self {
                screens: &GERMAN_TUTORIAL_SCREENS,
                previous: "Zurück",
                next: "Weiter",
                get_started: "Loslegen",
            },
            Language::Spanish => Self {
                screens: &SPANISH_TUTORIAL_SCREENS,
                previous: "Anterior",
                next: "Siguiente",
                get_started: "Comenzar",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MetadataFieldTranslations {
    pub title: &'static str,
    pub artist: &'static str,
    pub album_artist: &'static str,
    pub year: &'static str,
    pub year_placeholder: &'static str,
    pub genre: &'static str,
    pub composer: &'static str,
    pub disc: &'static str,
    pub track: &'static str,
    pub conductor: &'static str,
    pub performer: &'static str,
    pub isrc: &'static str,
    pub ensemble: &'static str,
    pub edition: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct MetadataEditorTranslations {
    language: Language,
    pub fields: MetadataFieldTranslations,
    pub target: &'static str,
    pub preview: &'static str,
    pub search_musicbrainz: &'static str,
    pub searching_musicbrainz: &'static str,
    pub untitled: &'static str,
    pub unknown: &'static str,
    pub tag_writing_unsupported: &'static str,
    pub preview_before_applying: &'static str,
    pub unsupported_before_apply: &'static str,
    pub backups_created: &'static str,
    pub cancel: &'static str,
    pub apply_changes: &'static str,
}

impl MetadataEditorTranslations {
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                language,
                fields: MetadataFieldTranslations {
                    title: "Title",
                    artist: "Artist",
                    album_artist: "Album Artist",
                    year: "Year",
                    year_placeholder: "YYYY",
                    genre: "Genre",
                    composer: "Composer",
                    disc: "Disc",
                    track: "Track",
                    conductor: "Conductor",
                    performer: "Performer",
                    isrc: "ISRC",
                    ensemble: "Ensemble",
                    edition: "Edition",
                },
                target: "Target",
                preview: "Preview",
                search_musicbrainz: "Search MusicBrainz",
                searching_musicbrainz: "Searching MusicBrainz…",
                untitled: "Untitled",
                unknown: "Unknown",
                tag_writing_unsupported: "tag writing unsupported",
                preview_before_applying: "Preview before applying changes",
                unsupported_before_apply: "Unsupported files must be fixed before applying",
                backups_created: "Backups are created beside edited files",
                cancel: "Cancel",
                apply_changes: "Apply Changes",
            },
            Language::French => Self {
                language,
                fields: MetadataFieldTranslations {
                    title: "Titre",
                    artist: "Artiste",
                    album_artist: "Artiste de l’album",
                    year: "Année",
                    year_placeholder: "AAAA",
                    genre: "Genre",
                    composer: "Compositeur",
                    disc: "Disque",
                    track: "Piste",
                    conductor: "Chef d’orchestre",
                    performer: "Interprète",
                    isrc: "ISRC",
                    ensemble: "Ensemble",
                    edition: "Édition",
                },
                target: "Cible",
                preview: "Aperçu",
                search_musicbrainz: "Rechercher dans MusicBrainz",
                searching_musicbrainz: "Recherche dans MusicBrainz…",
                untitled: "Sans titre",
                unknown: "Inconnu",
                tag_writing_unsupported: "écriture des balises non prise en charge",
                preview_before_applying: "Prévisualisez avant d’appliquer les modifications",
                unsupported_before_apply: "Les fichiers non pris en charge doivent être corrigés avant l’application",
                backups_created: "Des sauvegardes sont créées à côté des fichiers modifiés",
                cancel: "Annuler",
                apply_changes: "Appliquer les modifications",
            },
            Language::German => Self {
                language,
                fields: MetadataFieldTranslations {
                    title: "Titel",
                    artist: "Interpret",
                    album_artist: "Albuminterpret",
                    year: "Jahr",
                    year_placeholder: "JJJJ",
                    genre: "Genre",
                    composer: "Komponist",
                    disc: "Disc",
                    track: "Titelnummer",
                    conductor: "Dirigent",
                    performer: "Ausführender",
                    isrc: "ISRC",
                    ensemble: "Ensemble",
                    edition: "Ausgabe",
                },
                target: "Ziel",
                preview: "Vorschau",
                search_musicbrainz: "MusicBrainz durchsuchen",
                searching_musicbrainz: "MusicBrainz wird durchsucht…",
                untitled: "Ohne Titel",
                unknown: "Unbekannt",
                tag_writing_unsupported: "Tag-Schreiben wird nicht unterstützt",
                preview_before_applying: "Änderungen vor dem Anwenden prüfen",
                unsupported_before_apply: "Nicht unterstützte Dateien müssen vor dem Anwenden korrigiert werden",
                backups_created: "Sicherungen werden neben den bearbeiteten Dateien erstellt",
                cancel: "Abbrechen",
                apply_changes: "Änderungen anwenden",
            },
            Language::Spanish => Self {
                language,
                fields: MetadataFieldTranslations {
                    title: "Título",
                    artist: "Artista",
                    album_artist: "Artista del álbum",
                    year: "Año",
                    year_placeholder: "AAAA",
                    genre: "Género",
                    composer: "Compositor",
                    disc: "Disco",
                    track: "Pista",
                    conductor: "Director",
                    performer: "Intérprete",
                    isrc: "ISRC",
                    ensemble: "Conjunto",
                    edition: "Edición",
                },
                target: "Destino",
                preview: "Vista previa",
                search_musicbrainz: "Buscar en MusicBrainz",
                searching_musicbrainz: "Buscando en MusicBrainz…",
                untitled: "Sin título",
                unknown: "Desconocido",
                tag_writing_unsupported: "no se admite la escritura de etiquetas",
                preview_before_applying: "Previsualice antes de aplicar los cambios",
                unsupported_before_apply: "Los archivos no compatibles deben corregirse antes de aplicar los cambios",
                backups_created: "Las copias de seguridad se crean junto a los archivos editados",
                cancel: "Cancelar",
                apply_changes: "Aplicar cambios",
            },
        }
    }

    #[must_use]
    pub fn target_label(self, target: &str) -> String {
        format!("{}: {target}", self.target)
    }

    #[must_use]
    pub fn preview_summary(
        self,
        affected_files: usize,
        unsupported_writes: usize,
        has_sidecar: bool,
    ) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).preview_summary(
                    affected_files,
                    unsupported_writes,
                    has_sidecar,
                ),
            ),
            Language::English => format!(
                "{affected_files} file(s), {unsupported_writes} unsupported, sidecar {}",
                if has_sidecar { "yes" } else { "no" }
            ),
            Language::French => format!(
                "{affected_files} fichier(s), {unsupported_writes} non pris en charge, fichier annexe {}",
                if has_sidecar { "oui" } else { "non" }
            ),
            Language::German => format!(
                "{affected_files} Datei(en), {unsupported_writes} nicht unterstützt, Begleitdatei {}",
                if has_sidecar { "ja" } else { "nein" }
            ),
            Language::Spanish => format!(
                "{affected_files} archivo(s), {unsupported_writes} no compatibles, archivo auxiliar {}",
                if has_sidecar { "sí" } else { "no" }
            ),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FileDialogTranslations {
    pub press_escape_to_skip: &'static str,
    pub enter_apo_path: &'static str,
    pub enter_sofa_path: &'static str,
    pub load_or_cancel: &'static str,
    pub existing_presets: &'static str,
    pub save_name_or_overwrite: &'static str,
    pub save_hint: &'static str,
    pub preset_name_or_select: &'static str,
    pub available_presets: &'static str,
    pub no_presets_found: &'static str,
    pub load_hint: &'static str,
}

impl FileDialogTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                press_escape_to_skip: "Press ESC to skip",
                enter_apo_path: "Enter path to APO file:",
                enter_sofa_path: "Enter path to SOFA file:",
                load_or_cancel: "Enter: Load file | ESC: Cancel",
                existing_presets: "Existing presets (↑/↓ to select):",
                save_name_or_overwrite: "Enter preset name (or select existing to overwrite):",
                save_hint: "Enter: Save | Click/↑/↓: Select preset | Tab: Autocomplete | ESC: Cancel",
                preset_name_or_select: "Enter preset name or select from list:",
                available_presets: "Available presets (↑/↓ to select):",
                no_presets_found: "No presets found. Save a preset first with 's'.",
                load_hint: "Enter: Load | ↑/↓: Select preset | Tab: Autocomplete | ESC: Cancel",
            },
            Language::French => Self {
                press_escape_to_skip: "Appuyez sur Échap pour ignorer",
                enter_apo_path: "Saisissez le chemin du fichier APO :",
                enter_sofa_path: "Saisissez le chemin du fichier SOFA :",
                load_or_cancel: "Entrée : charger | Échap : annuler",
                existing_presets: "Préréglages existants (↑/↓ pour sélectionner) :",
                save_name_or_overwrite: "Saisissez un nom de préréglage (ou choisissez-en un à remplacer) :",
                save_hint: "Entrée : enregistrer | Clic/↑/↓ : sélectionner | Tab : compléter | Échap : annuler",
                preset_name_or_select: "Saisissez un nom ou choisissez dans la liste :",
                available_presets: "Préréglages disponibles (↑/↓ pour sélectionner) :",
                no_presets_found: "Aucun préréglage. Enregistrez-en d’abord un avec « s ».",
                load_hint: "Entrée : charger | ↑/↓ : sélectionner | Tab : compléter | Échap : annuler",
            },
            Language::German => Self {
                press_escape_to_skip: "Zum Überspringen ESC drücken",
                enter_apo_path: "Pfad zur APO-Datei eingeben:",
                enter_sofa_path: "Pfad zur SOFA-Datei eingeben:",
                load_or_cancel: "Eingabe: Datei laden | ESC: Abbrechen",
                existing_presets: "Vorhandene Presets (↑/↓ zum Auswählen):",
                save_name_or_overwrite: "Preset-Namen eingeben (oder vorhandenes zum Überschreiben wählen):",
                save_hint: "Eingabe: Speichern | Klick/↑/↓: Auswählen | Tab: Vervollständigen | ESC: Abbrechen",
                preset_name_or_select: "Preset-Namen eingeben oder aus der Liste wählen:",
                available_presets: "Verfügbare Presets (↑/↓ zum Auswählen):",
                no_presets_found: "Keine Presets gefunden. Speichern Sie zuerst eines mit „s“.",
                load_hint: "Eingabe: Laden | ↑/↓: Auswählen | Tab: Vervollständigen | ESC: Abbrechen",
            },
            Language::Spanish => Self {
                press_escape_to_skip: "Pulse ESC para omitir",
                enter_apo_path: "Introduzca la ruta del archivo APO:",
                enter_sofa_path: "Introduzca la ruta del archivo SOFA:",
                load_or_cancel: "Intro: cargar archivo | ESC: cancelar",
                existing_presets: "Preajustes existentes (↑/↓ para seleccionar):",
                save_name_or_overwrite: "Introduzca un nombre (o seleccione uno existente para sobrescribirlo):",
                save_hint: "Intro: guardar | Clic/↑/↓: seleccionar | Tab: completar | ESC: cancelar",
                preset_name_or_select: "Introduzca un nombre o seleccione de la lista:",
                available_presets: "Preajustes disponibles (↑/↓ para seleccionar):",
                no_presets_found: "No se encontraron preajustes. Guarde uno primero con «s».",
                load_hint: "Intro: cargar | ↑/↓: seleccionar | Tab: completar | ESC: cancelar",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct WorkflowTranslations {
    language: Language,
    pub success: &'static str,
    pub failed: &'static str,
    pub retry: &'static str,
    pub loading: &'static str,
    pub loading_versions: &'static str,
    pub no_versions_available: &'static str,
    pub phase_data: &'static str,
    pub downloading_measurement: &'static str,
    pub signal_recording: &'static str,
    pub audio_device_configuration: &'static str,
    pub evaluate_recordings: &'static str,
    pub empty_pass_through: &'static str,
    pub optimizing: &'static str,
    pub export_limited_hint: &'static str,
    pub speed_preset: &'static str,
    pub speed_fast: &'static str,
    pub speed_balanced: &'static str,
    pub speed_thorough: &'static str,
}

impl WorkflowTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                language,
                success: "Success",
                failed: "Failed",
                retry: "Retry",
                loading: "Loading…",
                loading_versions: "Loading versions…",
                no_versions_available: "No versions available",
                phase_data: "Phase Data:",
                downloading_measurement: "Downloading measurement…",
                signal_recording: "Signal Recording",
                audio_device_configuration: "Audio Device Configuration",
                evaluate_recordings: "Evaluate Recordings",
                empty_pass_through: "Empty (pass-through)",
                optimizing: "Optimizing…",
                export_limited_hint: "Multichannel with bass management: exports are limited to SotF JSON, CamillaDSP, PipeWire and WAV — EasyEffects/Wavelet cannot represent routed bass management.",
                speed_preset: "Speed",
                speed_fast: "Fast",
                speed_balanced: "Balanced",
                speed_thorough: "Thorough",
            },
            Language::French => Self {
                language,
                success: "Réussi",
                failed: "Échec",
                retry: "Réessayer",
                loading: "Chargement…",
                loading_versions: "Chargement des versions…",
                no_versions_available: "Aucune version disponible",
                phase_data: "Données de phase :",
                downloading_measurement: "Téléchargement de la mesure…",
                signal_recording: "Enregistrement du signal",
                audio_device_configuration: "Configuration du périphérique audio",
                evaluate_recordings: "Évaluer les enregistrements",
                empty_pass_through: "Vide (passage direct)",
                optimizing: "Optimisation…",
                export_limited_hint: "Multicanal avec gestion des graves : exports limités à SotF JSON, CamillaDSP, PipeWire et WAV — EasyEffects/Wavelet ne peuvent pas représenter le routage des graves.",
                speed_preset: "Vitesse",
                speed_fast: "Rapide",
                speed_balanced: "Équilibré",
                speed_thorough: "Approfondi",
            },
            Language::German => Self {
                language,
                success: "Erfolgreich",
                failed: "Fehlgeschlagen",
                retry: "Erneut versuchen",
                loading: "Wird geladen…",
                loading_versions: "Versionen werden geladen…",
                no_versions_available: "Keine Versionen verfügbar",
                phase_data: "Phasendaten:",
                downloading_measurement: "Messung wird heruntergeladen…",
                signal_recording: "Signalaufnahme",
                audio_device_configuration: "Audiogeräte-Konfiguration",
                evaluate_recordings: "Aufnahmen auswerten",
                empty_pass_through: "Leer (Durchleitung)",
                optimizing: "Optimierung…",
                export_limited_hint: "Mehrkanal mit Bassmanagement: Exporte sind auf SotF JSON, CamillaDSP, PipeWire und WAV beschränkt — EasyEffects/Wavelet können geroutetes Bassmanagement nicht darstellen.",
                speed_preset: "Geschwindigkeit",
                speed_fast: "Schnell",
                speed_balanced: "Ausgewogen",
                speed_thorough: "Gründlich",
            },
            Language::Spanish => Self {
                language,
                success: "Correcto",
                failed: "Fallido",
                retry: "Reintentar",
                loading: "Cargando…",
                loading_versions: "Cargando versiones…",
                no_versions_available: "No hay versiones disponibles",
                phase_data: "Datos de fase:",
                downloading_measurement: "Descargando medición…",
                signal_recording: "Grabación de señal",
                audio_device_configuration: "Configuración del dispositivo de audio",
                evaluate_recordings: "Evaluar grabaciones",
                empty_pass_through: "Vacío (paso directo)",
                optimizing: "Optimizando…",
                export_limited_hint: "Multicanal con gestión de graves: las exportaciones se limitan a SotF JSON, CamillaDSP, PipeWire y WAV; EasyEffects/Wavelet no pueden representar el enrutado de graves.",
                speed_preset: "Velocidad",
                speed_fast: "Rápido",
                speed_balanced: "Equilibrado",
                speed_thorough: "Exhaustivo",
            },
        }
    }

    #[must_use]
    pub fn progress(self, percent: f32) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).progress(percent),
            ),
            Language::English => format!("Progress: {percent:.0}%"),
            Language::French => format!("Progression : {percent:.0} %"),
            Language::German => format!("Fortschritt: {percent:.0} %"),
            Language::Spanish => format!("Progreso: {percent:.0} %"),
        }
    }

    #[must_use]
    pub fn rate_eta(self, rate_per_sec: f64, eta: &str) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).rate_eta(rate_per_sec, eta),
            ),
            Language::English => format!("{rate_per_sec:.0} gen/s · ~{eta} left"),
            Language::French => format!("{rate_per_sec:.0} gén/s · ~{eta} restantes"),
            Language::German => format!("{rate_per_sec:.0} Gen/s · ~{eta} übrig"),
            Language::Spanish => format!("{rate_per_sec:.0} gen/s · ~{eta} restantes"),
        }
    }

    #[must_use]
    pub fn iteration_loss(self, iteration: usize, loss: f64) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).iteration_loss(iteration, loss),
            ),
            Language::English => format!("Iteration: {iteration} | Loss: {loss:.4}"),
            Language::French => format!("Itération : {iteration} | Perte : {loss:.4}"),
            Language::German => format!("Iteration: {iteration} | Verlust: {loss:.4}"),
            Language::Spanish => format!("Iteración: {iteration} | Pérdida: {loss:.4}"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct WizardNavigationTranslations {
    pub back: &'static str,
    pub close: &'static str,
    pub continue_to: &'static str,
    pub finish: &'static str,
}

impl WizardNavigationTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                back: "Back",
                close: "Close",
                continue_to: "Continue to",
                finish: "Finish",
            },
            Language::French => Self {
                back: "Retour",
                close: "Fermer",
                continue_to: "Continuer vers",
                finish: "Terminer",
            },
            Language::German => Self {
                back: "Zurück",
                close: "Schließen",
                continue_to: "Weiter zu",
                finish: "Fertigstellen",
            },
            Language::Spanish => Self {
                back: "Atrás",
                close: "Cerrar",
                continue_to: "Continuar a",
                finish: "Finalizar",
            },
        }
    }

    #[must_use]
    pub fn primary_action(self, next_step: Option<&str>) -> String {
        next_step.map_or_else(
            || self.finish.to_string(),
            |label| format!("{} {label}", self.continue_to),
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RoomEqWorkflowTranslations {
    language: Language,
    pub load_measurement_description: &'static str,
    pub no_channels_configured: &'static str,
    pub no_recordings_found: &'static str,
    pub use_recording_measurements: &'static str,
    pub delay_optimizer_help: &'static str,
    pub negligible_delay_warning: &'static str,
    pub delay_probe_help: &'static str,
    pub no_optimization_results: &'static str,
    pub choose_configuration: &'static str,
    pub simple_mode_description: &'static str,
    pub full_mode_description: &'static str,
    pub single: &'static str,
    pub multi_driver: &'static str,
    pub dismiss: &'static str,
    pub run_from_recording: &'static str,
    pub load_from_recording: &'static str,
    pub go_to_recording: &'static str,
    pub import_from_file: &'static str,
    pub reset_to_defaults: &'static str,
    pub select: &'static str,
}

impl RoomEqWorkflowTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                language,
                load_measurement_description: "Load measurement data from a previous recording session or import from a JSON file.",
                no_channels_configured: "No channels configured. Load measurement data first.",
                no_recordings_found: "No recordings found. Go to the Recording screen to measure your speakers.",
                use_recording_measurements: "Use measurements from the Recording screen.",
                delay_optimizer_help: "Delays are sent to the optimizer automatically. Edit a value to override it, or leave it unchanged.",
                negligible_delay_warning: "⚠ Delays below 0.3 ms have negligible audible impact; consider setting them to 0.",
                delay_probe_help: "Run the Probe step in the Recording wizard to capture per-channel delays, or enter values manually after loading a file with probe results.",
                no_optimization_results: "No optimization results yet. Run optimization first.",
                choose_configuration: "Choose how to configure the optimization. You can return here at any time.",
                simple_mode_description: "Guided presets for common setups. Choose target distance, loss function, and processing mode; the remaining settings are handled for you.",
                full_mode_description: "All parameters in two organized blocks: Acoustic (what to fix) and Optimizer (how to fix). Full control over every parameter.",
                single: "Single",
                multi_driver: "Multi-Driver",
                dismiss: "Dismiss",
                run_from_recording: "Run RoomEQ",
                load_from_recording: "Load from Recording",
                go_to_recording: "Go to Recording",
                import_from_file: "Import from File",
                reset_to_defaults: "Reset to defaults",
                select: "Select",
            },
            Language::French => Self {
                language,
                load_measurement_description: "Chargez les mesures d’une session précédente ou importez un fichier JSON.",
                no_channels_configured: "Aucun canal configuré. Chargez d’abord les mesures.",
                no_recordings_found: "Aucun enregistrement trouvé. Ouvrez l’écran Enregistrement pour mesurer vos enceintes.",
                use_recording_measurements: "Utilisez les mesures de l’écran Enregistrement.",
                delay_optimizer_help: "Les délais sont transmis automatiquement à l’optimiseur. Modifiez une valeur pour la remplacer ou laissez-la inchangée.",
                negligible_delay_warning: "⚠ Les délais inférieurs à 0,3 ms ont un impact audible négligeable ; envisagez de les mettre à 0.",
                delay_probe_help: "Exécutez l’étape Sonde de l’assistant d’enregistrement pour mesurer les délais par canal, ou saisissez-les après avoir chargé un fichier contenant les résultats.",
                no_optimization_results: "Aucun résultat d’optimisation. Lancez d’abord l’optimisation.",
                choose_configuration: "Choisissez comment configurer l’optimisation. Vous pourrez revenir ici à tout moment.",
                simple_mode_description: "Préréglages guidés pour les installations courantes. Choisissez la distance cible, la fonction de perte et le mode de traitement ; le reste est automatique.",
                full_mode_description: "Tous les paramètres sont répartis en deux blocs : Acoustique (quoi corriger) et Optimiseur (comment corriger). Contrôle complet de chaque paramètre.",
                single: "Unique",
                multi_driver: "Multivoie",
                dismiss: "Fermer",
                run_from_recording: "Lancer RoomEQ",
                load_from_recording: "Charger depuis l’enregistrement",
                go_to_recording: "Aller à l’enregistrement",
                import_from_file: "Importer depuis un fichier",
                reset_to_defaults: "Rétablir les valeurs par défaut",
                select: "Sélectionner",
            },
            Language::German => Self {
                language,
                load_measurement_description: "Laden Sie Messdaten einer früheren Aufnahmesitzung oder importieren Sie eine JSON-Datei.",
                no_channels_configured: "Keine Kanäle konfiguriert. Laden Sie zuerst Messdaten.",
                no_recordings_found: "Keine Aufnahmen gefunden. Öffnen Sie den Aufnahmebildschirm, um Ihre Lautsprecher zu messen.",
                use_recording_measurements: "Verwenden Sie Messungen aus dem Aufnahmebildschirm.",
                delay_optimizer_help: "Verzögerungen werden automatisch an den Optimierer übergeben. Ändern Sie einen Wert zum Überschreiben oder lassen Sie ihn unverändert.",
                negligible_delay_warning: "⚠ Verzögerungen unter 0,3 ms sind kaum hörbar; erwägen Sie, sie auf 0 zu setzen.",
                delay_probe_help: "Führen Sie den Sondenschritt im Aufnahmeassistenten aus, um kanalweise Verzögerungen zu messen, oder geben Sie Werte nach dem Laden einer Datei mit Sondenergebnissen manuell ein.",
                no_optimization_results: "Noch keine Optimierungsergebnisse. Starten Sie zuerst die Optimierung.",
                choose_configuration: "Wählen Sie, wie die Optimierung konfiguriert werden soll. Sie können jederzeit hierher zurückkehren.",
                simple_mode_description: "Geführte Presets für übliche Setups. Wählen Sie Zielabstand, Verlustfunktion und Verarbeitungsmodus; die übrigen Einstellungen werden automatisch gesetzt.",
                full_mode_description: "Alle Parameter in zwei geordneten Blöcken: Akustik (was korrigiert wird) und Optimierer (wie korrigiert wird). Vollständige Kontrolle über jeden Parameter.",
                single: "Einzeln",
                multi_driver: "Mehrwege",
                dismiss: "Schließen",
                run_from_recording: "RoomEQ starten",
                load_from_recording: "Aus Aufnahme laden",
                go_to_recording: "Zur Aufnahme",
                import_from_file: "Aus Datei importieren",
                reset_to_defaults: "Standardwerte wiederherstellen",
                select: "Auswählen",
            },
            Language::Spanish => Self {
                language,
                load_measurement_description: "Cargue mediciones de una sesión anterior o importe un archivo JSON.",
                no_channels_configured: "No hay canales configurados. Cargue primero las mediciones.",
                no_recordings_found: "No se encontraron grabaciones. Abra la pantalla Grabación para medir sus altavoces.",
                use_recording_measurements: "Use las mediciones de la pantalla Grabación.",
                delay_optimizer_help: "Los retardos se envían automáticamente al optimizador. Edite un valor para sustituirlo o déjelo sin cambios.",
                negligible_delay_warning: "⚠ Los retardos inferiores a 0,3 ms tienen un impacto audible despreciable; considere ponerlos a 0.",
                delay_probe_help: "Ejecute el paso Sonda del asistente de grabación para medir los retardos por canal, o introdúzcalos manualmente tras cargar un archivo con resultados de sonda.",
                no_optimization_results: "Aún no hay resultados. Ejecute primero la optimización.",
                choose_configuration: "Elija cómo configurar la optimización. Puede volver aquí en cualquier momento.",
                simple_mode_description: "Preajustes guiados para configuraciones habituales. Elija distancia objetivo, función de pérdida y modo de procesamiento; el resto se configura automáticamente.",
                full_mode_description: "Todos los parámetros en dos bloques: Acústica (qué corregir) y Optimizador (cómo corregir). Control total de cada parámetro.",
                single: "Individual",
                multi_driver: "Multivía",
                dismiss: "Cerrar",
                run_from_recording: "Ejecutar RoomEQ",
                load_from_recording: "Cargar desde la grabación",
                go_to_recording: "Ir a Grabación",
                import_from_file: "Importar desde archivo",
                reset_to_defaults: "Restablecer valores predeterminados",
                select: "Seleccionar",
            },
        }
    }

    #[must_use]
    pub fn step_label(self, step: RoomEqStep) -> &'static str {
        match (self.language, step) {
            (Language::Pseudo, step) => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).step_label(step),
            ),
            (Language::English, RoomEqStep::LoadData) => "Load Data",
            (Language::English, RoomEqStep::Delay) => "Delay",
            (Language::English, RoomEqStep::Process) => "Process",
            (Language::English, RoomEqStep::Configure) => "Configure",
            (Language::English, RoomEqStep::Optimize) => "Optimize",
            (Language::English, RoomEqStep::Review) => "Review",
            (Language::English | Language::German, RoomEqStep::Export) => "Export",
            (Language::French, RoomEqStep::LoadData) => "Données",
            (Language::French, RoomEqStep::Delay) => "Délais",
            (Language::French, RoomEqStep::Process) => "Traitement",
            (Language::French, RoomEqStep::Configure) => "Configurer",
            (Language::French, RoomEqStep::Optimize) => "Optimiser",
            (Language::French, RoomEqStep::Review) => "Révision",
            (Language::French, RoomEqStep::Export) => "Exporter",
            (Language::German, RoomEqStep::LoadData) => "Daten",
            (Language::German, RoomEqStep::Delay) => "Verzögerung",
            (Language::German, RoomEqStep::Process) => "Verarbeitung",
            (Language::German, RoomEqStep::Configure) => "Konfig.",
            (Language::German, RoomEqStep::Optimize) => "Optimieren",
            (Language::German, RoomEqStep::Review) => "Prüfen",
            (Language::Spanish, RoomEqStep::LoadData) => "Datos",
            (Language::Spanish, RoomEqStep::Delay) => "Retardo",
            (Language::Spanish, RoomEqStep::Process) => "Procesar",
            (Language::Spanish, RoomEqStep::Configure) => "Configurar",
            (Language::Spanish, RoomEqStep::Optimize) => "Optimizar",
            (Language::Spanish, RoomEqStep::Review) => "Revisar",
            (Language::Spanish, RoomEqStep::Export) => "Exportar",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EqDiscoveryTranslations {
    language: Language,
    pub speaker_search_description: &'static str,
    pub loading_speakers: &'static str,
    pub spinorama_after_select: &'static str,
    pub headphone_search_description: &'static str,
    pub loading_headphones: &'static str,
    pub custom_target_help: &'static str,
    pub spinorama_iir_only: &'static str,
    pub search_speakers: &'static str,
    pub search_headphones: &'static str,
    pub save_eq_file: &'static str,
    pub cancel: &'static str,
    pub generate_speaker_eq: &'static str,
    pub generate_headphone_eq: &'static str,
    pub browse: &'static str,
    pub refresh: &'static str,
    pub load_from_file: &'static str,
    pub download_from_spinorama: &'static str,
}

impl EqDiscoveryTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                language,
                speaker_search_description: "Type your speaker brand and model to search the database.",
                loading_speakers: "Loading speakers from spinorama.org…",
                spinorama_after_select: "Spinorama data appears after selecting a speaker with a CEA2034 measurement.",
                headphone_search_description: "Type your headphone brand and model to search the database.",
                loading_headphones: "Loading headphones from spinorama.org…",
                custom_target_help: "Choose a CSV target curve to use with the custom preset.",
                spinorama_iir_only: "Spinorama EQ currently supports PEQ/IIR output in this workflow.",
                search_speakers: "Search speakers",
                search_headphones: "Search headphones",
                save_eq_file: "Save EQ File",
                cancel: "Cancel",
                generate_speaker_eq: "Generate Speaker EQ",
                generate_headphone_eq: "Generate Headphone EQ",
                browse: "Browse…",
                refresh: "Refresh",
                load_from_file: "Load from File",
                download_from_spinorama: "Download from spinorama.org",
            },
            Language::French => Self {
                language,
                speaker_search_description: "Saisissez la marque et le modèle de l’enceinte pour rechercher dans la base.",
                loading_speakers: "Chargement des enceintes depuis spinorama.org…",
                spinorama_after_select: "Les données Spinorama apparaissent après la sélection d’une enceinte avec une mesure CEA2034.",
                headphone_search_description: "Saisissez la marque et le modèle du casque pour rechercher dans la base.",
                loading_headphones: "Chargement des casques depuis spinorama.org…",
                custom_target_help: "Choisissez une courbe cible CSV à utiliser avec le préréglage personnalisé.",
                spinorama_iir_only: "Ce flux Spinorama EQ prend actuellement en charge une sortie PEQ/IIR.",
                search_speakers: "Rechercher des enceintes",
                search_headphones: "Rechercher des casques",
                save_eq_file: "Enregistrer le fichier EQ",
                cancel: "Annuler",
                generate_speaker_eq: "Générer l’EQ d’enceinte",
                generate_headphone_eq: "Générer l’EQ du casque",
                browse: "Parcourir…",
                refresh: "Actualiser",
                load_from_file: "Charger depuis un fichier",
                download_from_spinorama: "Télécharger depuis spinorama.org",
            },
            Language::German => Self {
                language,
                speaker_search_description: "Geben Sie Hersteller und Modell des Lautsprechers ein, um die Datenbank zu durchsuchen.",
                loading_speakers: "Lautsprecher werden von spinorama.org geladen…",
                spinorama_after_select: "Spinorama-Daten erscheinen nach Auswahl eines Lautsprechers mit CEA2034-Messung.",
                headphone_search_description: "Geben Sie Hersteller und Modell des Kopfhörers ein, um die Datenbank zu durchsuchen.",
                loading_headphones: "Kopfhörer werden von spinorama.org geladen…",
                custom_target_help: "Wählen Sie eine CSV-Zielkurve für das benutzerdefinierte Preset.",
                spinorama_iir_only: "Dieser Spinorama-EQ-Ablauf unterstützt derzeit PEQ/IIR-Ausgabe.",
                search_speakers: "Lautsprecher suchen",
                search_headphones: "Kopfhörer suchen",
                save_eq_file: "EQ-Datei speichern",
                cancel: "Abbrechen",
                generate_speaker_eq: "Lautsprecher-EQ erzeugen",
                generate_headphone_eq: "Kopfhörer-EQ erzeugen",
                browse: "Durchsuchen…",
                refresh: "Aktualisieren",
                load_from_file: "Aus Datei laden",
                download_from_spinorama: "Von spinorama.org herunterladen",
            },
            Language::Spanish => Self {
                language,
                speaker_search_description: "Escriba la marca y el modelo del altavoz para buscar en la base de datos.",
                loading_speakers: "Cargando altavoces de spinorama.org…",
                spinorama_after_select: "Los datos de Spinorama aparecen al seleccionar un altavoz con medición CEA2034.",
                headphone_search_description: "Escriba la marca y el modelo de los auriculares para buscar en la base de datos.",
                loading_headphones: "Cargando auriculares de spinorama.org…",
                custom_target_help: "Elija una curva objetivo CSV para usar con el preajuste personalizado.",
                spinorama_iir_only: "Este flujo de Spinorama EQ admite actualmente salida PEQ/IIR.",
                search_speakers: "Buscar altavoces",
                search_headphones: "Buscar auriculares",
                save_eq_file: "Guardar archivo EQ",
                cancel: "Cancelar",
                generate_speaker_eq: "Generar EQ de altavoz",
                generate_headphone_eq: "Generar EQ de auriculares",
                browse: "Examinar…",
                refresh: "Actualizar",
                load_from_file: "Cargar desde archivo",
                download_from_spinorama: "Descargar de spinorama.org",
            },
        }
    }

    #[must_use]
    pub fn spinorama_step_label(self, step: SpinoramaStep) -> &'static str {
        match (self.language, step) {
            (Language::Pseudo, step) => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).spinorama_step_label(step),
            ),
            (Language::English, SpinoramaStep::SelectSpeaker) => "Select",
            (Language::English, SpinoramaStep::Configure) => "Optimize",
            (Language::English, SpinoramaStep::Review) => "Review",
            (Language::English | Language::German, SpinoramaStep::Export) => "Export",
            (Language::French, SpinoramaStep::SelectSpeaker) => "Sélection",
            (Language::French, SpinoramaStep::Configure) => "Optimiser",
            (Language::French, SpinoramaStep::Review) => "Révision",
            (Language::French, SpinoramaStep::Export) => "Exporter",
            (Language::German, SpinoramaStep::SelectSpeaker) => "Auswahl",
            (Language::German, SpinoramaStep::Configure) => "Optimieren",
            (Language::German, SpinoramaStep::Review) => "Prüfen",
            (Language::Spanish, SpinoramaStep::SelectSpeaker) => "Seleccionar",
            (Language::Spanish, SpinoramaStep::Configure) => "Optimizar",
            (Language::Spanish, SpinoramaStep::Review) => "Revisar",
            (Language::Spanish, SpinoramaStep::Export) => "Exportar",
        }
    }
}

impl EqDiscoveryTranslations {
    #[must_use]
    pub fn available(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).available(),
            ),
            Language::English => "Available",
            Language::French | Language::Spanish => "Disponible",
            Language::German => "Verfügbar",
        }
    }

    #[must_use]
    pub fn not_available(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).not_available(),
            ),
            Language::English => "Not Available",
            Language::French => "Indisponible",
            Language::German => "Nicht verfügbar",
            Language::Spanish => "No disponible",
        }
    }

    #[must_use]
    pub fn speaker_count(self, count: usize) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).speaker_count(count),
            ),
            Language::English => format!("{count} speakers"),
            Language::French => format!("{count} enceintes"),
            Language::German => format!("{count} Lautsprecher"),
            Language::Spanish => format!("{count} altavoces"),
        }
    }

    #[must_use]
    pub fn matching_speaker_count(self, count: usize) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).matching_speaker_count(count),
            ),
            Language::English => format!("({count} matches)"),
            Language::French => format!("({count} résultats)"),
            Language::German => format!("({count} Treffer)"),
            Language::Spanish => format!("({count} resultados)"),
        }
    }

    #[must_use]
    pub fn no_speakers_loaded(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).no_speakers_loaded(),
            ),
            Language::English => "No speakers loaded. Click Refresh to load.",
            Language::French => "Aucune enceinte chargée. Cliquez sur Actualiser.",
            Language::German => "Keine Lautsprecher geladen. Klicken Sie auf Aktualisieren.",
            Language::Spanish => "No hay altavoces cargados. Haga clic en Actualizar.",
        }
    }

    #[must_use]
    pub fn no_matching_speakers(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).no_matching_speakers(),
            ),
            Language::English => "No matching speakers found.",
            Language::French => "Aucune enceinte correspondante trouvée.",
            Language::German => "Keine passenden Lautsprecher gefunden.",
            Language::Spanish => "No se encontraron altavoces coincidentes.",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RecordingRepeatTranslations {
    pub sweeps_per_channel: &'static str,
    pub sweeps_per_channel_hint: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct RecordingWorkflowTranslations {
    pub repeat: RecordingRepeatTranslations,
    language: Language,
    pub sweep_frequency_range_only: &'static str,
    pub no_channels_configured: &'static str,
    pub spl_calibration_instructions: &'static str,
    pub timestamped_subdirectory: &'static str,
    pub bass_precision_description: &'static str,
    pub bass_anchor_description: &'static str,
    pub probe_description: &'static str,
    pub no_probe_captured: &'static str,
    pub cancel: &'static str,
    pub add_speaker: &'static str,
    pub remove_speaker: &'static str,
    pub add: &'static str,
    pub playback_device: &'static str,
    pub recording_device: &'static str,
    pub microphone_calibration: &'static str,
    pub output_directory: &'static str,
    pub advanced_measurement_quality: &'static str,
    pub single: &'static str,
    pub multi: &'static str,
    pub no_recordings_available: &'static str,
    pub go_back_to_capture: &'static str,
    pub all_channels: &'static str,
    pub run_bass_anchor: &'static str,
    pub needs_review: &'static str,
    pub accept_anyway: &'static str,
    pub session_quality_title: &'static str,
    pub positions_mlp_hint: &'static str,
    pub duration_ignored_for_sweeps: &'static str,
}

impl RecordingWorkflowTranslations {
    /// Return localized headers for the speaker routing table.
    pub fn speaker_columns(self) -> [&'static str; 4] {
        match self.language {
            Language::English => ["Speaker", "Name", "Type", "Channel"],
            Language::French => ["Enceinte", "Nom", "Type", "Canal"],
            Language::German => ["Lautsprecher", "Name", "Typ", "Kanal"],
            Language::Spanish => ["Altavoz", "Nombre", "Tipo", "Canal"],
            Language::Pseudo => Self::for_language(Language::English)
                .speaker_columns()
                .map(pseudo_static),
        }
    }

    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                language,
                sweep_frequency_range_only: "Frequency-range configuration is available only for sweep signals.",
                no_channels_configured: "No channels configured. Go back and configure your devices.",
                spl_calibration_instructions: "Play a 1 kHz reference tone, read the dB SPL shown by your handheld meter at the listening position, and enter it below. This offset is used to target sweep levels deterministically without driving the subwoofer into phase-contaminating harmonic distortion.",
                timestamped_subdirectory: "A timestamped subdirectory is created for each recording session.",
                bass_precision_description: "Increase bass precision to improve group-delay accuracy below 100 Hz. Higher settings require longer recordings.",
                bass_anchor_description: "Plays a low-frequency tone burst per channel so GD-Opt v2 can anchor the first bass bin of the sweep-derived phase. This step is optional; use Next if the system cannot play the selected bass frequency.",
                probe_description: "Measures per-channel acoustic delay with a narrowband probe. Results and the raw WAV are saved beside the sweep recordings for automatic Room EQ use.",
                no_probe_captured: "No probe captured yet. Run the probe to measure per-channel delays.",
                cancel: "Cancel",
                add_speaker: "+ Add Speaker",
                remove_speaker: "− Remove Speaker",
                add: "+ Add",
                playback_device: "Playback Device",
                recording_device: "Recording Device",
                microphone_calibration: "Microphone Calibration",
                output_directory: "Output Directory",
                advanced_measurement_quality: "Advanced: Measurement Quality",
                single: "Single",
                multi: "Multi",
                no_recordings_available: "No Recordings Available",
                go_back_to_capture: "Go back to the Capture step to record frequency responses",
                all_channels: "All Channels",
                run_bass_anchor: "Run Bass Anchor",
                needs_review: "Needs review",
                accept_anyway: "Accept anyway",
                session_quality_title: "Take quality",
                repeat: RecordingRepeatTranslations {
                    sweeps_per_channel: "Sweeps per channel",
                    sweeps_per_channel_hint: "Repeats per channel for outlier rejection. 2 is not offered: at least 3 sweeps are needed to reject outliers.",
                },
                positions_mlp_hint: "The first position should be the main listening position.",
                duration_ignored_for_sweeps: "Ignored for sweeps — the octave-scaled sweep is self-timed.",
            },
            Language::French => Self {
                language,
                sweep_frequency_range_only: "La plage de fréquences est configurable uniquement pour les signaux de balayage.",
                no_channels_configured: "Aucun canal configuré. Revenez en arrière et configurez les périphériques.",
                spl_calibration_instructions: "Lisez une tonalité de référence à 1 kHz, relevez le niveau dB SPL indiqué par le sonomètre à la position d’écoute et saisissez-le ci-dessous. Ce décalage sert à cibler les niveaux de balayage sans pousser le caisson vers une distorsion harmonique qui fausserait la phase.",
                timestamped_subdirectory: "Un sous-dossier horodaté est créé pour chaque session d’enregistrement.",
                bass_precision_description: "Augmentez la précision des graves pour améliorer celle du délai de groupe sous 100 Hz. Les valeurs élevées allongent l’enregistrement.",
                bass_anchor_description: "Lit une rafale basse fréquence par canal afin que GD-Opt v2 ancre le premier point grave de la phase issue du balayage. Cette étape est facultative ; utilisez Suivant si le système ne peut pas lire la fréquence choisie.",
                probe_description: "Mesure le délai acoustique par canal avec une sonde à bande étroite. Les résultats et le WAV brut sont enregistrés avec les balayages pour Room EQ.",
                no_probe_captured: "Aucune sonde capturée. Exécutez-la pour mesurer les délais par canal.",
                cancel: "Annuler",
                add_speaker: "+ Ajouter une enceinte",
                remove_speaker: "− Supprimer une enceinte",
                add: "+ Ajouter",
                playback_device: "Périphérique de lecture",
                recording_device: "Périphérique d’enregistrement",
                microphone_calibration: "Étalonnage du microphone",
                output_directory: "Dossier de sortie",
                advanced_measurement_quality: "Avancé : qualité des mesures",
                single: "Unique",
                multi: "Multiple",
                no_recordings_available: "Aucun enregistrement disponible",
                go_back_to_capture: "Revenez à l’étape Capture pour enregistrer les réponses en fréquence",
                all_channels: "Tous les canaux",
                run_bass_anchor: "Lancer l’ancrage des graves",
                needs_review: "À vérifier",
                accept_anyway: "Accepter quand même",
                session_quality_title: "Qualité des prises",
                repeat: RecordingRepeatTranslations {
                    sweeps_per_channel: "Balayages par canal",
                    sweeps_per_channel_hint: "Répétitions par canal pour exclure les valeurs aberrantes. 2 n’est pas proposé : il faut au moins 3 balayages.",
                },
                positions_mlp_hint: "La première position doit être la position d’écoute principale.",
                duration_ignored_for_sweeps: "Ignorée pour les balayages — le balayage par octaves est auto-chronométré.",
            },
            Language::German => Self {
                language,
                sweep_frequency_range_only: "Der Frequenzbereich kann nur für Sweep-Signale konfiguriert werden.",
                no_channels_configured: "Keine Kanäle konfiguriert. Gehen Sie zurück und konfigurieren Sie die Geräte.",
                spl_calibration_instructions: "Spielen Sie einen 1-kHz-Referenzton ab, lesen Sie den dB-SPL-Wert des Handmessgeräts am Hörplatz ab und geben Sie ihn unten ein. Dieser Versatz dient reproduzierbaren Sweep-Pegeln, ohne den Subwoofer in phasenverfälschende harmonische Verzerrung zu treiben.",
                timestamped_subdirectory: "Für jede Aufnahmesitzung wird ein Unterordner mit Zeitstempel erstellt.",
                bass_precision_description: "Erhöhen Sie die Basspräzision für genauere Gruppenlaufzeit unter 100 Hz. Höhere Einstellungen benötigen längere Aufnahmen.",
                bass_anchor_description: "Spielt pro Kanal einen Tieftonimpuls, damit GD-Opt v2 den ersten Basspunkt der aus dem Sweep abgeleiteten Phase verankern kann. Der Schritt ist optional; verwenden Sie Weiter, wenn das System die gewählte Bassfrequenz nicht wiedergeben kann.",
                probe_description: "Misst die akustische Verzögerung pro Kanal mit einer Schmalbandsonde. Ergebnisse und Roh-WAV werden neben den Sweep-Aufnahmen für Room EQ gespeichert.",
                no_probe_captured: "Noch keine Sonde aufgenommen. Starten Sie die Sonde, um kanalweise Verzögerungen zu messen.",
                cancel: "Abbrechen",
                add_speaker: "+ Lautsprecher hinzufügen",
                remove_speaker: "− Lautsprecher entfernen",
                add: "+ Hinzufügen",
                playback_device: "Wiedergabegerät",
                recording_device: "Aufnahmegerät",
                microphone_calibration: "Mikrofonkalibrierung",
                output_directory: "Ausgabeordner",
                advanced_measurement_quality: "Erweitert: Messqualität",
                single: "Einzeln",
                multi: "Mehrfach",
                no_recordings_available: "Keine Aufnahmen verfügbar",
                go_back_to_capture: "Gehen Sie zum Aufnahmeschritt zurück, um Frequenzgänge aufzunehmen",
                all_channels: "Alle Kanäle",
                run_bass_anchor: "Bassanker starten",
                needs_review: "Überprüfung nötig",
                accept_anyway: "Trotzdem übernehmen",
                session_quality_title: "Take-Qualität",
                repeat: RecordingRepeatTranslations {
                    sweeps_per_channel: "Sweeps pro Kanal",
                    sweeps_per_channel_hint: "Wiederholungen pro Kanal zur Ausreißerverwerfung. 2 wird nicht angeboten: mindestens 3 Sweeps sind nötig.",
                },
                positions_mlp_hint: "Die erste Position sollte die Haupthörposition sein.",
                duration_ignored_for_sweeps: "Wird bei Sweeps ignoriert — der oktavskalierte Sweep ist selbstgetaktet.",
            },
            Language::Spanish => Self {
                language,
                sweep_frequency_range_only: "El rango de frecuencias solo se configura para señales de barrido.",
                no_channels_configured: "No hay canales configurados. Vuelva atrás y configure los dispositivos.",
                spl_calibration_instructions: "Reproduzca un tono de referencia de 1 kHz, lea los dB SPL del sonómetro en la posición de escucha e introdúzcalos abajo. Este desfase sirve para fijar niveles de barrido reproducibles sin llevar el subwoofer a una distorsión armónica que contamine la fase.",
                timestamped_subdirectory: "Se crea un subdirectorio con fecha y hora para cada sesión de grabación.",
                bass_precision_description: "Aumente la precisión de graves para mejorar la del retardo de grupo por debajo de 100 Hz. Los ajustes altos requieren grabaciones más largas.",
                bass_anchor_description: "Reproduce una ráfaga de baja frecuencia por canal para que GD-Opt v2 ancle el primer punto grave de la fase derivada del barrido. El paso es opcional; use Siguiente si el sistema no reproduce la frecuencia elegida.",
                probe_description: "Mide el retardo acústico por canal con una sonda de banda estrecha. Los resultados y el WAV original se guardan junto a los barridos para Room EQ.",
                no_probe_captured: "Aún no se ha capturado la sonda. Ejecútela para medir los retardos por canal.",
                cancel: "Cancelar",
                add_speaker: "+ Añadir altavoz",
                remove_speaker: "− Eliminar altavoz",
                add: "+ Añadir",
                playback_device: "Dispositivo de reproducción",
                recording_device: "Dispositivo de grabación",
                microphone_calibration: "Calibración del micrófono",
                output_directory: "Directorio de salida",
                advanced_measurement_quality: "Avanzado: calidad de medición",
                single: "Individual",
                multi: "Múltiple",
                no_recordings_available: "No hay grabaciones disponibles",
                go_back_to_capture: "Vuelva al paso Captura para grabar respuestas de frecuencia",
                all_channels: "Todos los canales",
                run_bass_anchor: "Ejecutar anclaje de graves",
                needs_review: "Necesita revisión",
                accept_anyway: "Aceptar igualmente",
                session_quality_title: "Calidad de las tomas",
                repeat: RecordingRepeatTranslations {
                    sweeps_per_channel: "Barridos por canal",
                    sweeps_per_channel_hint: "Repeticiones por canal para rechazar valores atípicos. 2 no se ofrece: se necesitan al menos 3 barridos.",
                },
                positions_mlp_hint: "La primera posición debe ser la posición de escucha principal.",
                duration_ignored_for_sweeps: "Se ignora en los barridos — el barrido por octavas se autocronometra.",
            },
        }
    }

    #[must_use]
    pub fn seconds(self, seconds: u32) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).seconds(seconds),
            ),
            Language::English => format!("{seconds} seconds"),
            Language::French => format!("{seconds} secondes"),
            Language::German => format!("{seconds} Sekunden"),
            Language::Spanish => format!("{seconds} segundos"),
        }
    }

    /// Status line shown after the user accepts parked `ReviewNeeded` takes.
    #[must_use]
    pub fn accepted_takes(self, accepted: usize) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).accepted_takes(accepted),
            ),
            Language::English => {
                format!("Accepted {accepted} take(s) despite quality warnings")
            }
            Language::French => {
                format!("{accepted} prise(s) acceptée(s) malgré les avertissements de qualité")
            }
            Language::German => {
                format!("{accepted} Take(s) trotz Qualitätswarnungen übernommen")
            }
            Language::Spanish => {
                format!("{accepted} toma(s) aceptada(s) a pesar de las advertencias de calidad")
            }
        }
    }

    /// Move-position modal body: where the mics go and the ~60 cm rule.
    #[must_use]
    pub fn move_position_body(self, next_seat: usize) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).move_position_body(next_seat),
            ),
            Language::English => format!(
                "Reposition every configured microphone to seat {next_seat}, then click Continue. Stay within ~60 cm of the main listening position. Click Cancel to stop the session and save what you have so far."
            ),
            Language::French => format!(
                "Placez chaque microphone configuré au siège {next_seat}, puis cliquez sur Continuer. Restez à ~60 cm de la position d’écoute principale. Cliquez sur Annuler pour arrêter la session et sauvegarder l’existant."
            ),
            Language::German => format!(
                "Stellen Sie jedes konfigurierte Mikrofon an Sitzplatz {next_seat} und klicken Sie auf Weiter. Bleiben Sie innerhalb von ~60 cm um die Haupthörposition. Abbrechen beendet die Sitzung und speichert den bisherigen Stand."
            ),
            Language::Spanish => format!(
                "Coloque cada micrófono configurado en el asiento {next_seat} y pulse Continuar. Manténgase a ~60 cm de la posición de escucha principal. Pulse Cancelar para detener la sesión y guardar lo realizado."
            ),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ContextMenuTranslations {
    pub suspend_incompatible_and_play: &'static str,
    pub remove_incompatible_and_play: &'static str,
    pub cancel_playback: &'static str,
    pub play_now: &'static str,
    pub add_to_queue: &'static str,
    pub edit_metadata: &'static str,
    pub play_from_here: &'static str,
    pub remove_from_queue: &'static str,
    pub toggle_enabled: &'static str,
    pub move_up: &'static str,
    pub move_down: &'static str,
    pub remove_plugin: &'static str,
    pub remove_directory: &'static str,
    pub rescan_library: &'static str,
}

impl ContextMenuTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                suspend_incompatible_and_play: "Suspend incompatible and play",
                remove_incompatible_and_play: "Remove incompatible and play",
                cancel_playback: "Cancel playback",
                play_now: "Play Now",
                add_to_queue: "Add to Queue",
                edit_metadata: "Edit Metadata",
                play_from_here: "Play from Here",
                remove_from_queue: "Remove from Queue",
                toggle_enabled: "Toggle Enabled",
                move_up: "Move Up",
                move_down: "Move Down",
                remove_plugin: "Remove Plugin",
                remove_directory: "Remove Directory",
                rescan_library: "Rescan Library",
            },
            Language::French => Self {
                suspend_incompatible_and_play: "Suspendre les modules incompatibles et lire",
                remove_incompatible_and_play: "Supprimer les modules incompatibles et lire",
                cancel_playback: "Annuler la lecture",
                play_now: "Lire maintenant",
                add_to_queue: "Ajouter à la file d’attente",
                edit_metadata: "Modifier les métadonnées",
                play_from_here: "Lire à partir d’ici",
                remove_from_queue: "Retirer de la file d’attente",
                toggle_enabled: "Activer ou désactiver",
                move_up: "Déplacer vers le haut",
                move_down: "Déplacer vers le bas",
                remove_plugin: "Supprimer le module",
                remove_directory: "Supprimer le dossier",
                rescan_library: "Réanalyser la bibliothèque",
            },
            Language::German => Self {
                suspend_incompatible_and_play: "Inkompatible Plugins aussetzen und abspielen",
                remove_incompatible_and_play: "Inkompatible Plugins entfernen und abspielen",
                cancel_playback: "Wiedergabe abbrechen",
                play_now: "Jetzt abspielen",
                add_to_queue: "Zur Warteschlange hinzufügen",
                edit_metadata: "Metadaten bearbeiten",
                play_from_here: "Ab hier abspielen",
                remove_from_queue: "Aus Warteschlange entfernen",
                toggle_enabled: "Aktivierung umschalten",
                move_up: "Nach oben verschieben",
                move_down: "Nach unten verschieben",
                remove_plugin: "Plugin entfernen",
                remove_directory: "Verzeichnis entfernen",
                rescan_library: "Mediathek neu scannen",
            },
            Language::Spanish => Self {
                suspend_incompatible_and_play: "Suspender incompatibles y reproducir",
                remove_incompatible_and_play: "Eliminar incompatibles y reproducir",
                cancel_playback: "Cancelar reproducción",
                play_now: "Reproducir ahora",
                add_to_queue: "Añadir a la cola",
                edit_metadata: "Editar metadatos",
                play_from_here: "Reproducir desde aquí",
                remove_from_queue: "Eliminar de la cola",
                toggle_enabled: "Cambiar activación",
                move_up: "Mover arriba",
                move_down: "Mover abajo",
                remove_plugin: "Eliminar complemento",
                remove_directory: "Eliminar directorio",
                rescan_library: "Volver a analizar la biblioteca",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DialogTranslations {
    language: Language,
    pub global_keybindings: &'static str,
    pub jump_to_screens: &'static str,
    pub increase_volume: &'static str,
    pub decrease_volume: &'static str,
    pub show_keyboard_shortcuts: &'static str,
    pub show_help_support: &'static str,
    pub about: DialogAboutTranslations,
    pub help_fix_issues: &'static str,
    pub view_source_and_docs: &'static str,
    pub press_escape_or_help_to_close: &'static str,
    pub press_escape_or_question_to_close: &'static str,
    pub empty_library_welcome: &'static str,
    pub empty_library_title: &'static str,
    pub empty_library_description: &'static str,
    pub not_now: &'static str,
    pub add_music_folders: &'static str,
    pub add_remote_source: &'static str,
    pub edit_metadata: &'static str,
    pub preview: &'static str,
    pub search_musicbrainz: &'static str,
    pub load_apo: &'static str,
    pub load_sofa: &'static str,
    pub save_plugin_preset: &'static str,
    pub load_plugin_preset: &'static str,
    pub keyboard_shortcuts: &'static str,
    pub channel_conflict: &'static str,
    pub dont_show_again: &'static str,
    pub command_palette_placeholder: &'static str,
    pub command_palette_empty: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct DialogAboutTranslations {
    pub about_title: &'static str,
    pub app_name: &'static str,
    pub github_repository: &'static str,
    pub source_code_and_docs: &'static str,
    pub report_issues: &'static str,
    pub bug_tracker: &'static str,
    pub feature_requests: &'static str,
    pub github_discussions: &'static str,
    pub community_forum: &'static str,
    pub audio_science_review: &'static str,
    pub license_gpl: &'static str,
    pub open_source_license: &'static str,
    pub press_escape_to_close: &'static str,
    pub close: &'static str,
    pub help_support_title: &'static str,
    pub request_new_features: &'static str,
    pub share_feature_ideas: &'static str,
    pub report_bugs: &'static str,
}

impl DialogTranslations {
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                language,
                global_keybindings: "GLOBAL KEYBINDINGS",
                jump_to_screens: "Jump to Library/Queue/Plugins/Devices/Directories",
                increase_volume: "Increase volume",
                decrease_volume: "Decrease volume",
                show_keyboard_shortcuts: "Show keyboard shortcuts",
                show_help_support: "Show help & support",
                about: DialogAboutTranslations {
                    about_title: "About SOTF Player",
                    app_name: "SOTF Player",
                    github_repository: "GitHub Repository",
                    source_code_and_docs: "Source code and documentation",
                    report_issues: "Report Issues",
                    bug_tracker: "Bug tracker",
                    feature_requests: "Feature Requests",
                    github_discussions: "GitHub Discussions",
                    community_forum: "Community Forum",
                    audio_science_review: "Audio Science Review",
                    license_gpl: "License (GPL v3)",
                    open_source_license: "Open Source License",
                    press_escape_to_close: "Press ESC to close",
                    close: "Close",
                    help_support_title: "Help & Support",
                    request_new_features: "Request New Features",
                    share_feature_ideas: "Share your ideas for new features",
                    report_bugs: "Report Bugs",
                },
                help_fix_issues: "Help us fix issues you encounter",
                view_source_and_docs: "View source code and documentation",
                press_escape_or_help_to_close: "Press ESC or Shift-? to close",
                press_escape_or_question_to_close: "Press ESC or ? to close",
                empty_library_welcome: "Welcome to SOTF Player",
                empty_library_title: "Your music library is empty",
                empty_library_description: "Would you like to add music folders or remote sources?",
                not_now: "Not Now",
                add_music_folders: "Add Music Folders",
                add_remote_source: "Add Remote Source",
                edit_metadata: "Edit Metadata",
                preview: "Preview",
                search_musicbrainz: "Search MusicBrainz",
                load_apo: "Load APO File for EQ Plugin",
                load_sofa: "Load SOFA File for Binaural Decoder",
                save_plugin_preset: "Save Plugin Preset",
                load_plugin_preset: "Load Plugin Preset",
                keyboard_shortcuts: "Keyboard Shortcuts",
                channel_conflict: "Channel Conflict",
                dont_show_again: "Don't show again",
                command_palette_placeholder: "Type a command…",
                command_palette_empty: "No commands found",
            },
            Language::French => Self {
                language,
                global_keybindings: "RACCOURCIS GLOBAUX",
                jump_to_screens: "Ouvrir Bibliothèque/File d’attente/Modules/Appareils/Dossiers",
                increase_volume: "Augmenter le volume",
                decrease_volume: "Diminuer le volume",
                show_keyboard_shortcuts: "Afficher les raccourcis clavier",
                show_help_support: "Afficher l’aide et l’assistance",
                about: DialogAboutTranslations {
                    about_title: "À propos de SOTF Player",
                    app_name: "SOTF Player",
                    github_repository: "Dépôt GitHub",
                    source_code_and_docs: "Code source et documentation",
                    report_issues: "Signaler des problèmes",
                    bug_tracker: "Suivi des anomalies",
                    feature_requests: "Demandes de fonctionnalités",
                    github_discussions: "Discussions GitHub",
                    community_forum: "Forum communautaire",
                    audio_science_review: "Audio Science Review",
                    license_gpl: "Licence (GPL v3)",
                    open_source_license: "Licence libre",
                    press_escape_to_close: "Appuyez sur Échap pour fermer",
                    close: "Fermer",
                    help_support_title: "Aide et assistance",
                    request_new_features: "Proposer des fonctionnalités",
                    share_feature_ideas: "Partagez vos idées de nouvelles fonctionnalités",
                    report_bugs: "Signaler des anomalies",
                },
                help_fix_issues: "Aidez-nous à corriger les problèmes rencontrés",
                view_source_and_docs: "Voir le code source et la documentation",
                press_escape_or_help_to_close: "Appuyez sur Échap ou Maj-? pour fermer",
                press_escape_or_question_to_close: "Appuyez sur Échap ou ? pour fermer",
                empty_library_welcome: "Bienvenue dans SOTF Player",
                empty_library_title: "Votre bibliothèque musicale est vide",
                empty_library_description: "Voulez-vous ajouter des dossiers musicaux ou des sources distantes ?",
                not_now: "Pas maintenant",
                add_music_folders: "Ajouter des dossiers musicaux",
                add_remote_source: "Ajouter une source distante",
                edit_metadata: "Modifier les métadonnées",
                preview: "Aperçu",
                search_musicbrainz: "Rechercher dans MusicBrainz",
                load_apo: "Charger un fichier APO pour le module EQ",
                load_sofa: "Charger un fichier SOFA pour le décodeur binaural",
                save_plugin_preset: "Enregistrer le préréglage du module",
                load_plugin_preset: "Charger un préréglage de module",
                keyboard_shortcuts: "Raccourcis clavier",
                channel_conflict: "Conflit de canaux",
                dont_show_again: "Ne plus afficher",
                command_palette_placeholder: "Saisissez une commande…",
                command_palette_empty: "Aucune commande trouvée",
            },
            Language::German => Self {
                language,
                global_keybindings: "GLOBALE TASTENKÜRZEL",
                jump_to_screens: "Zu Mediathek/Warteschlange/Plugins/Geräten/Ordnern wechseln",
                increase_volume: "Lautstärke erhöhen",
                decrease_volume: "Lautstärke verringern",
                show_keyboard_shortcuts: "Tastenkürzel anzeigen",
                show_help_support: "Hilfe und Support anzeigen",
                about: DialogAboutTranslations {
                    about_title: "Über SOTF Player",
                    app_name: "SOTF Player",
                    github_repository: "GitHub-Repository",
                    source_code_and_docs: "Quellcode und Dokumentation",
                    report_issues: "Probleme melden",
                    bug_tracker: "Fehlerverfolgung",
                    feature_requests: "Funktionswünsche",
                    github_discussions: "GitHub-Diskussionen",
                    community_forum: "Community-Forum",
                    audio_science_review: "Audio Science Review",
                    license_gpl: "Lizenz (GPL v3)",
                    open_source_license: "Open-Source-Lizenz",
                    press_escape_to_close: "Zum Schließen ESC drücken",
                    close: "Schließen",
                    help_support_title: "Hilfe und Support",
                    request_new_features: "Neue Funktionen anfragen",
                    share_feature_ideas: "Teilen Sie Ihre Ideen für neue Funktionen",
                    report_bugs: "Fehler melden",
                },
                help_fix_issues: "Helfen Sie uns, aufgetretene Probleme zu beheben",
                view_source_and_docs: "Quellcode und Dokumentation anzeigen",
                press_escape_or_help_to_close: "Zum Schließen ESC oder Umschalt-? drücken",
                press_escape_or_question_to_close: "Zum Schließen ESC oder ? drücken",
                empty_library_welcome: "Willkommen bei SOTF Player",
                empty_library_title: "Ihre Musikbibliothek ist leer",
                empty_library_description: "Möchten Sie Musikordner oder entfernte Quellen hinzufügen?",
                not_now: "Nicht jetzt",
                add_music_folders: "Musikordner hinzufügen",
                add_remote_source: "Entfernte Quelle hinzufügen",
                edit_metadata: "Metadaten bearbeiten",
                preview: "Vorschau",
                search_musicbrainz: "MusicBrainz durchsuchen",
                load_apo: "APO-Datei für das EQ-Plugin laden",
                load_sofa: "SOFA-Datei für den binauralen Decoder laden",
                save_plugin_preset: "Plugin-Preset speichern",
                load_plugin_preset: "Plugin-Preset laden",
                keyboard_shortcuts: "Tastenkürzel",
                channel_conflict: "Kanalkonflikt",
                dont_show_again: "Nicht mehr anzeigen",
                command_palette_placeholder: "Befehl eingeben…",
                command_palette_empty: "Keine Befehle gefunden",
            },
            Language::Spanish => Self {
                language,
                global_keybindings: "ATAJOS GLOBALES",
                jump_to_screens: "Ir a Biblioteca/Cola/Complementos/Dispositivos/Carpetas",
                increase_volume: "Aumentar el volumen",
                decrease_volume: "Reducir el volumen",
                show_keyboard_shortcuts: "Mostrar atajos de teclado",
                show_help_support: "Mostrar ayuda y soporte",
                about: DialogAboutTranslations {
                    about_title: "Acerca de SOTF Player",
                    app_name: "SOTF Player",
                    github_repository: "Repositorio de GitHub",
                    source_code_and_docs: "Código fuente y documentación",
                    report_issues: "Informar de problemas",
                    bug_tracker: "Seguimiento de errores",
                    feature_requests: "Solicitudes de funciones",
                    github_discussions: "Debates de GitHub",
                    community_forum: "Foro de la comunidad",
                    audio_science_review: "Audio Science Review",
                    license_gpl: "Licencia (GPL v3)",
                    open_source_license: "Licencia de código abierto",
                    press_escape_to_close: "Pulse ESC para cerrar",
                    close: "Cerrar",
                    help_support_title: "Ayuda y soporte",
                    request_new_features: "Solicitar nuevas funciones",
                    share_feature_ideas: "Comparta sus ideas para nuevas funciones",
                    report_bugs: "Informar de errores",
                },
                help_fix_issues: "Ayúdenos a corregir los problemas que encuentre",
                view_source_and_docs: "Ver el código fuente y la documentación",
                press_escape_or_help_to_close: "Pulse ESC o Mayús-? para cerrar",
                press_escape_or_question_to_close: "Pulse ESC o ? para cerrar",
                empty_library_welcome: "Bienvenido a SOTF Player",
                empty_library_title: "Su biblioteca musical está vacía",
                empty_library_description: "¿Desea añadir carpetas de música o fuentes remotas?",
                not_now: "Ahora no",
                add_music_folders: "Añadir carpetas de música",
                add_remote_source: "Añadir fuente remota",
                edit_metadata: "Editar metadatos",
                preview: "Vista previa",
                search_musicbrainz: "Buscar en MusicBrainz",
                load_apo: "Cargar archivo APO para el complemento EQ",
                load_sofa: "Cargar archivo SOFA para el decodificador binaural",
                save_plugin_preset: "Guardar preajuste del complemento",
                load_plugin_preset: "Cargar preajuste del complemento",
                keyboard_shortcuts: "Atajos de teclado",
                channel_conflict: "Conflicto de canales",
                dont_show_again: "No volver a mostrar",
                command_palette_placeholder: "Escriba un comando…",
                command_palette_empty: "No se encontraron comandos",
            },
        }
    }

    #[must_use]
    pub fn screen_name(self, screen: crate::app::types::Screen) -> &'static str {
        use crate::app::types::Screen;

        match (self.language, screen) {
            (Language::Pseudo, screen) => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).screen_name(screen),
            ),
            (Language::French, Screen::Home | Screen::HomeShelf) => "Accueil",
            (Language::French, Screen::NowPlaying) => "Lecture en cours",
            (Language::French, Screen::Library) => "Bibliothèque",
            (Language::French, Screen::Streams) => "Flux",
            (Language::French, Screen::Queue) => "File d’attente",
            (Language::French, Screen::Playlists) => "Listes de lecture",
            (Language::French, Screen::Spectrum) => "Spectre",
            (Language::French, Screen::Settings | Screen::SettingsDetail) => "Paramètres",
            (
                Language::French | Language::German | Language::Spanish | Language::English,
                Screen::StudioHub | Screen::Studio,
            ) => "Studio",
            (Language::French, Screen::EqCurve) => "Courbe d’égalisation",
            (Language::French, Screen::Recording) => "Enregistrement",
            (Language::French, Screen::RoomEq) => "Correction de salle",
            (Language::French, Screen::HeadphoneEq) => "Égalisation casque",
            (
                Language::French | Language::German | Language::Spanish | Language::English,
                Screen::Spinorama,
            ) => "Spinorama",
            (Language::French, Screen::PluginGraph) => "Graphe des modules",
            (Language::French, Screen::ListeningTest) => "Entraînement auditif",
            (Language::German, Screen::Home | Screen::HomeShelf) => "Startseite",
            (Language::German, Screen::NowPlaying) => "Aktuelle Wiedergabe",
            (Language::German, Screen::Library) => "Mediathek",
            (Language::German | Language::English, Screen::Streams) => "Streams",
            (Language::German, Screen::Queue) => "Warteschlange",
            (Language::German, Screen::Playlists) => "Wiedergabelisten",
            (Language::German, Screen::Spectrum) => "Spektrum",
            (Language::German, Screen::Settings | Screen::SettingsDetail) => "Einstellungen",
            (Language::German, Screen::EqCurve) => "EQ-Kurve",
            (Language::German, Screen::Recording) => "Aufnahme",
            (Language::German, Screen::RoomEq) => "Raum-EQ",
            (Language::German, Screen::HeadphoneEq) => "Kopfhörer-EQ",
            (Language::German, Screen::PluginGraph) => "Plugin-Graph",
            (Language::German, Screen::ListeningTest) => "Gehörtraining",
            (Language::Spanish, Screen::Home | Screen::HomeShelf) => "Inicio",
            (Language::Spanish, Screen::NowPlaying) => "Reproduciendo",
            (Language::Spanish, Screen::Library) => "Biblioteca",
            (Language::Spanish, Screen::Streams) => "Emisiones",
            (Language::Spanish, Screen::Queue) => "Cola",
            (Language::Spanish, Screen::Playlists) => "Listas de reproducción",
            (Language::Spanish, Screen::Spectrum) => "Espectro",
            (Language::Spanish, Screen::Settings | Screen::SettingsDetail) => "Ajustes",
            (Language::Spanish, Screen::EqCurve) => "Curva de EQ",
            (Language::Spanish, Screen::Recording) => "Grabación",
            (Language::Spanish, Screen::RoomEq) => "EQ de sala",
            (Language::Spanish, Screen::HeadphoneEq) => "EQ de auriculares",
            (Language::Spanish, Screen::PluginGraph) => "Grafo de complementos",
            (Language::Spanish, Screen::ListeningTest) => "Entrenamiento auditivo",
            (Language::English, Screen::Home | Screen::HomeShelf) => "Home",
            (Language::English, Screen::NowPlaying) => "Now Playing",
            (Language::English, Screen::Library) => "Library",
            (Language::English, Screen::Queue) => "Queue",
            (Language::English, Screen::Playlists) => "Playlists",
            (Language::English, Screen::Spectrum) => "Spectrum",
            (Language::English, Screen::Settings | Screen::SettingsDetail) => "Settings",
            (Language::English, Screen::EqCurve) => "EQ Curve",
            (Language::English, Screen::Recording) => "Recording",
            (Language::English, Screen::RoomEq) => "Room EQ",
            (Language::English, Screen::HeadphoneEq) => "Headphone EQ",
            (Language::English, Screen::PluginGraph) => "Plugin Graph",
            (Language::English, Screen::ListeningTest) => "Ear Training",
        }
    }

    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn screen_overview(self, screen: crate::app::types::Screen) -> &'static str {
        use crate::app::types::Screen;

        match (self.language, screen) {
            (Language::Pseudo, screen) => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).screen_overview(screen),
            ),
            (Language::French, Screen::Home | Screen::HomeShelf) => {
                "Parcourez les albums et ouvrez un rayon pour afficher toute sa sélection."
            }
            (Language::French, Screen::NowPlaying | Screen::Queue) => {
                "Gérez la lecture en cours, l’ordre de la file et les indicateurs de niveau."
            }
            (Language::French, Screen::Library) => {
                "Recherchez, triez et filtrez votre collection musicale."
            }
            (Language::French, Screen::Streams) => {
                "Ajoutez, modifiez et lancez des flux audio distants."
            }
            (Language::French, Screen::Playlists) => {
                "Parcourez les listes de lecture et ajoutez leur contenu à la file."
            }
            (Language::French, Screen::Spectrum) => {
                "Inspectez le spectre fréquentiel en temps réel du signal lu."
            }
            (Language::French, Screen::Settings | Screen::SettingsDetail) => {
                "Configurez la bibliothèque, l’audio, l’apparence, les modules et les services."
            }
            (Language::French, Screen::StudioHub) => {
                "Choisissez un flux de travail Studio pour le traitement ou la mesure."
            }
            (Language::French, Screen::EqCurve) => {
                "Inspectez la réponse d’égalisation et ouvrez l’éditeur de filtres."
            }
            (Language::French, Screen::Studio) => {
                "Construisez et modifiez la chaîne de traitement audio."
            }
            (Language::French, Screen::Recording) => {
                "Enregistrez des mesures acoustiques avec un microphone étalonné."
            }
            (Language::French, Screen::RoomEq) => {
                "Transformez des mesures multicanales en correction de salle modifiable."
            }
            (Language::French, Screen::HeadphoneEq) => {
                "Adaptez une mesure de casque à une courbe cible et appliquez les filtres."
            }
            (Language::French, Screen::Spinorama) => {
                "Recherchez une enceinte mesurée et optimisez son égalisation."
            }
            (Language::French, Screen::PluginGraph) => {
                "Modifiez les nœuds, ports et connexions de la chaîne sans pointeur."
            }
            (Language::French, Screen::ListeningTest) => {
                "Entraînez l’identification des bandes EQ ou comparez deux chemins DSP à l’aveugle."
            }
            (Language::German, Screen::Home | Screen::HomeShelf) => {
                "Durchsuchen Sie Alben und öffnen Sie ein Regal, um die gesamte Auswahl zu sehen."
            }
            (Language::German, Screen::NowPlaying | Screen::Queue) => {
                "Verwalten Sie Wiedergabe, Warteschlangenreihenfolge und Pegelanzeigen."
            }
            (Language::German, Screen::Library) => {
                "Durchsuchen, sortieren und filtern Sie Ihre Musiksammlung."
            }
            (Language::German, Screen::Streams) => {
                "Fügen Sie entfernte Audiostreams hinzu, bearbeiten und starten Sie sie."
            }
            (Language::German, Screen::Playlists) => {
                "Durchsuchen Sie Wiedergabelisten und fügen Sie Inhalte zur Warteschlange hinzu."
            }
            (Language::German, Screen::Spectrum) => {
                "Prüfen Sie das Echtzeit-Frequenzspektrum des Wiedergabesignals."
            }
            (Language::German, Screen::Settings | Screen::SettingsDetail) => {
                "Konfigurieren Sie Mediathek, Audio, Darstellung, Plugins und Dienste."
            }
            (Language::German, Screen::StudioHub) => {
                "Wählen Sie einen Studio-Arbeitsablauf für Verarbeitung oder Messung."
            }
            (Language::German, Screen::EqCurve) => {
                "Prüfen Sie den EQ-Frequenzgang und öffnen Sie den Filtereditor."
            }
            (Language::German, Screen::Studio) => {
                "Erstellen und bearbeiten Sie die Audio-Signalkette."
            }
            (Language::German, Screen::Recording) => {
                "Nehmen Sie akustische Messungen mit einem kalibrierten Mikrofon auf."
            }
            (Language::German, Screen::RoomEq) => {
                "Erzeugen Sie aus Mehrkanalmessungen eine bearbeitbare Raumkorrektur."
            }
            (Language::German, Screen::HeadphoneEq) => {
                "Passen Sie eine Kopfhörermessung an eine Zielkurve an und wenden Sie Filter an."
            }
            (Language::German, Screen::Spinorama) => {
                "Suchen Sie einen gemessenen Lautsprecher und optimieren Sie dessen EQ."
            }
            (Language::German, Screen::PluginGraph) => {
                "Bearbeiten Sie Knoten, Ports und Verbindungen der Signalkette ohne Zeiger."
            }
            (Language::German, Screen::ListeningTest) => {
                "Trainieren Sie EQ-Bänder oder vergleichen Sie zwei DSP-Pfade im Blindversuch."
            }
            (Language::Spanish, Screen::Home | Screen::HomeShelf) => {
                "Explore álbumes y abra un estante para ver toda su selección."
            }
            (Language::Spanish, Screen::NowPlaying | Screen::Queue) => {
                "Gestione la reproducción, el orden de la cola y los medidores de nivel."
            }
            (Language::Spanish, Screen::Library) => "Busque, ordene y filtre su colección musical.",
            (Language::Spanish, Screen::Streams) => {
                "Añada, edite e inicie emisiones de audio remotas."
            }
            (Language::Spanish, Screen::Playlists) => {
                "Explore listas de reproducción y añada su contenido a la cola."
            }
            (Language::Spanish, Screen::Spectrum) => {
                "Inspeccione el espectro de frecuencias en tiempo real de la reproducción."
            }
            (Language::Spanish, Screen::Settings | Screen::SettingsDetail) => {
                "Configure la biblioteca, el audio, la apariencia, los complementos y los servicios."
            }
            (Language::Spanish, Screen::StudioHub) => {
                "Elija un flujo de Studio para procesamiento o medición."
            }
            (Language::Spanish, Screen::EqCurve) => {
                "Inspeccione la respuesta de EQ y abra el editor de filtros."
            }
            (Language::Spanish, Screen::Studio) => {
                "Cree y edite la cadena de procesamiento de audio."
            }
            (Language::Spanish, Screen::Recording) => {
                "Registre mediciones acústicas con un micrófono calibrado."
            }
            (Language::Spanish, Screen::RoomEq) => {
                "Convierta mediciones multicanal en una corrección de sala editable."
            }
            (Language::Spanish, Screen::HeadphoneEq) => {
                "Ajuste una medición de auriculares a una curva objetivo y aplique los filtros."
            }
            (Language::Spanish, Screen::Spinorama) => {
                "Busque un altavoz medido y optimice su ecualización."
            }
            (Language::Spanish, Screen::PluginGraph) => {
                "Edite nodos, puertos y conexiones de la cadena sin puntero."
            }
            (Language::Spanish, Screen::ListeningTest) => {
                "Entrene bandas EQ o compare dos rutas DSP mediante pruebas a ciegas."
            }
            (Language::English, Screen::Home | Screen::HomeShelf) => {
                "Browse albums and open a shelf to see its complete selection."
            }
            (Language::English, Screen::NowPlaying | Screen::Queue) => {
                "Manage current playback, queue order, and level meters."
            }
            (Language::English, Screen::Library) => {
                "Search, sort, and filter your music collection."
            }
            (Language::English, Screen::Streams) => "Add, edit, and play remote audio streams.",
            (Language::English, Screen::Playlists) => {
                "Browse playlists and add their content to the queue."
            }
            (Language::English, Screen::Spectrum) => {
                "Inspect the real-time frequency spectrum of the playback signal."
            }
            (Language::English, Screen::Settings | Screen::SettingsDetail) => {
                "Configure the library, audio, appearance, plugins, and services."
            }
            (Language::English, Screen::StudioHub) => {
                "Choose a Studio workflow for processing or measurement."
            }
            (Language::English, Screen::EqCurve) => {
                "Inspect the EQ response and open the filter editor."
            }
            (Language::English, Screen::Studio) => "Build and edit the audio processing chain.",
            (Language::English, Screen::Recording) => {
                "Record acoustic measurements with a calibrated microphone."
            }
            (Language::English, Screen::RoomEq) => {
                "Turn multichannel measurements into editable room correction."
            }
            (Language::English, Screen::HeadphoneEq) => {
                "Match a headphone measurement to a target curve and apply the filters."
            }
            (Language::English, Screen::Spinorama) => {
                "Find a measured speaker and optimize its equalization."
            }
            (Language::English, Screen::PluginGraph) => {
                "Edit chain nodes, ports, and connections without a pointer."
            }
            (Language::English, Screen::ListeningTest) => {
                "Train EQ-band recognition or compare two DSP paths with level-matched blind trials."
            }
        }
    }

    #[must_use]
    pub fn keyboard_shortcuts_for(self, screen: &'static str) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).keyboard_shortcuts_for(screen),
            ),
            Language::French => format!("Raccourcis clavier — {screen}"),
            Language::German => format!("Tastenkürzel — {screen}"),
            Language::Spanish => format!("Atajos de teclado — {screen}"),
            Language::English => format!("Keyboard Shortcuts — {screen}"),
        }
    }

    #[must_use]
    pub fn screen_keybindings(self, screen: &'static str) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).screen_keybindings(screen),
            ),
            Language::French => format!("RACCOURCIS — {}", screen.to_uppercase()),
            Language::German => format!("TASTENKÜRZEL — {}", screen.to_uppercase()),
            Language::Spanish => format!("ATAJOS — {}", screen.to_uppercase()),
            Language::English => format!("{} KEYBINDINGS", screen.to_uppercase()),
        }
    }

    #[must_use]
    pub fn version(self, version: &str) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::for_language(Language::English).version(version),
            ),
            Language::French | Language::German | Language::English => format!("Version {version}"),
            Language::Spanish => format!("Versión {version}"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ServerSettingsTranslations {
    pub serves_media: &'static str,
    pub sotf_api: &'static str,
    pub url: &'static str,
    pub token: &'static str,
    pub scan_to_add: &'static str,
    pub mpd_server: &'static str,
    pub tls: &'static str,
    pub authentication: &'static str,
    pub client_certificate_help: &'static str,
    pub dlna_server: &'static str,
    pub protocol: &'static str,
    pub http_compatibility: &'static str,
    pub remote_players: &'static str,
    pub api_address_help: &'static str,
    pub api_token_help: &'static str,
    pub no_remote_players: &'static str,
    pub selected: &'static str,
    pub certificate: &'static str,
    pub password: &'static str,
    pub add_server: &'static str,
    pub scan_qr: &'static str,
    pub test: &'static str,
    pub select: &'static str,
    pub remove: &'static str,
    pub enable: &'static str,
    pub disable: &'static str,
    pub show_qr: &'static str,
    pub hide_qr: &'static str,
    pub configured: &'static str,
    pub generated_when_qr_shown: &'static str,
}

impl ServerSettingsTranslations {
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                serves_media: "This machine serves your media",
                sotf_api: "SOTF API",
                url: "URL",
                token: "Token",
                scan_to_add: "Scan to add this SOTF API server. The bearer token is included.",
                mpd_server: "MPD Server",
                tls: "TLS",
                authentication: "Authentication",
                client_certificate_help: "Clients authenticate with a TLS certificate. Add trusted client fingerprints to allow access.",
                dlna_server: "DLNA Server",
                protocol: "Protocol",
                http_compatibility: "HTTP (no TLS — device compatibility)",
                remote_players: "Remote SOTF Players",
                api_address_help: "Use the SOTF API address, for example http://192.168.1.102:8732. This is separate from MPD port 6600.",
                api_token_help: "Enter the API authentication token shown in the server’s SOTF API settings. This token is not saved in remote_servers.json.",
                no_remote_players: "No remote SOTF players have been saved yet.",
                selected: "Selected",
                certificate: "Certificate",
                password: "Password",
                add_server: "Add Server",
                scan_qr: "Scan QR",
                test: "Test",
                select: "Select",
                remove: "Remove",
                enable: "Enable",
                disable: "Disable",
                show_qr: "Show QR",
                hide_qr: "Hide QR",
                configured: "Configured",
                generated_when_qr_shown: "Generated when QR is shown",
            },
            Language::French => Self {
                serves_media: "Cette machine diffuse vos médias",
                sotf_api: "API SOTF",
                url: "URL",
                token: "Jeton",
                scan_to_add: "Scannez pour ajouter ce serveur API SOTF. Le jeton d’accès est inclus.",
                mpd_server: "Serveur MPD",
                tls: "TLS",
                authentication: "Authentification",
                client_certificate_help: "Les clients s’authentifient avec un certificat TLS. Ajoutez les empreintes des clients approuvés pour autoriser l’accès.",
                dlna_server: "Serveur DLNA",
                protocol: "Protocole",
                http_compatibility: "HTTP (sans TLS — compatibilité des appareils)",
                remote_players: "Lecteurs SOTF distants",
                api_address_help: "Utilisez l’adresse de l’API SOTF, par exemple http://192.168.1.102:8732. Elle est distincte du port MPD 6600.",
                api_token_help: "Saisissez le jeton d’authentification affiché dans les paramètres API SOTF du serveur. Ce jeton n’est pas enregistré dans remote_servers.json.",
                no_remote_players: "Aucun lecteur SOTF distant n’est encore enregistré.",
                selected: "Sélectionné",
                certificate: "Certificat",
                password: "Mot de passe",
                add_server: "Ajouter un serveur",
                scan_qr: "Scanner le QR",
                test: "Tester",
                select: "Sélectionner",
                remove: "Supprimer",
                enable: "Activer",
                disable: "Désactiver",
                show_qr: "Afficher le QR",
                hide_qr: "Masquer le QR",
                configured: "Configuré",
                generated_when_qr_shown: "Généré à l’affichage du QR",
            },
            Language::German => Self {
                serves_media: "Dieser Computer stellt Ihre Medien bereit",
                sotf_api: "SOTF-API",
                url: "URL",
                token: "Token",
                scan_to_add: "Scannen Sie den Code, um diesen SOTF-API-Server hinzuzufügen. Das Zugriffstoken ist enthalten.",
                mpd_server: "MPD-Server",
                tls: "TLS",
                authentication: "Authentifizierung",
                client_certificate_help: "Clients authentifizieren sich mit einem TLS-Zertifikat. Fügen Sie Fingerabdrücke vertrauenswürdiger Clients hinzu, um den Zugriff zu erlauben.",
                dlna_server: "DLNA-Server",
                protocol: "Protokoll",
                http_compatibility: "HTTP (ohne TLS — Gerätekompatibilität)",
                remote_players: "Entfernte SOTF-Player",
                api_address_help: "Verwenden Sie die SOTF-API-Adresse, zum Beispiel http://192.168.1.102:8732. Sie ist vom MPD-Port 6600 getrennt.",
                api_token_help: "Geben Sie das Authentifizierungstoken aus den SOTF-API-Einstellungen des Servers ein. Dieses Token wird nicht in remote_servers.json gespeichert.",
                no_remote_players: "Es wurden noch keine entfernten SOTF-Player gespeichert.",
                selected: "Ausgewählt",
                certificate: "Zertifikat",
                password: "Passwort",
                add_server: "Server hinzufügen",
                scan_qr: "QR scannen",
                test: "Testen",
                select: "Auswählen",
                remove: "Entfernen",
                enable: "Aktivieren",
                disable: "Deaktivieren",
                show_qr: "QR anzeigen",
                hide_qr: "QR ausblenden",
                configured: "Konfiguriert",
                generated_when_qr_shown: "Wird beim Anzeigen des QR-Codes erzeugt",
            },
            Language::Spanish => Self {
                serves_media: "Este equipo sirve sus archivos multimedia",
                sotf_api: "API de SOTF",
                url: "URL",
                token: "Token",
                scan_to_add: "Escanee para añadir este servidor de API de SOTF. Se incluye el token de acceso.",
                mpd_server: "Servidor MPD",
                tls: "TLS",
                authentication: "Autenticación",
                client_certificate_help: "Los clientes se autentican con un certificado TLS. Añada las huellas de clientes de confianza para permitir el acceso.",
                dlna_server: "Servidor DLNA",
                protocol: "Protocolo",
                http_compatibility: "HTTP (sin TLS — compatibilidad de dispositivos)",
                remote_players: "Reproductores SOTF remotos",
                api_address_help: "Use la dirección de la API de SOTF, por ejemplo http://192.168.1.102:8732. Es independiente del puerto MPD 6600.",
                api_token_help: "Introduzca el token de autenticación mostrado en los ajustes de la API de SOTF del servidor. Este token no se guarda en remote_servers.json.",
                no_remote_players: "Aún no se han guardado reproductores SOTF remotos.",
                selected: "Seleccionado",
                certificate: "Certificado",
                password: "Contraseña",
                add_server: "Añadir servidor",
                scan_qr: "Escanear QR",
                test: "Probar",
                select: "Seleccionar",
                remove: "Quitar",
                enable: "Activar",
                disable: "Desactivar",
                show_qr: "Mostrar QR",
                hide_qr: "Ocultar QR",
                configured: "Configurado",
                generated_when_qr_shown: "Se genera al mostrar el QR",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PhoneTranslations {
    language: Language,
    pub home: &'static str,
    pub screen_guide: &'static str,
    pub show_tutorial: &'static str,
    pub home_empty: &'static str,
    pub see_all: &'static str,
    pub search_library: &'static str,
    pub queue_empty: &'static str,
    pub nothing_playing: &'static str,
    pub choose_music: &'static str,
    pub up_next: &'static str,
    pub plugin_chain: &'static str,
    pub add: &'static str,
    pub no_plugin_selected: &'static str,
    pub add_filter: &'static str,
    pub reset: &'static str,
    pub delete_filter: &'static str,
    pub no_touch_parameters: &'static str,
    pub edit: &'static str,
    pub filters: &'static str,
    pub open_rack_editor: &'static str,
    pub remove: &'static str,
    pub no_saved_streams: &'static str,
    pub play: &'static str,
    pub back: &'static str,
    pub next: &'static str,
    pub search_shortcuts: &'static str,
    pub magic_radio: &'static str,
    pub back_to_genres: &'static str,
    pub show_navigation: &'static str,
    pub hide_navigation: &'static str,
    pub wizard: &'static str,
}

impl PhoneTranslations {
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                language: Language::English,
                home: "Home",
                screen_guide: "Screen Guide",
                show_tutorial: "Show Tutorial",
                home_empty: "Add albums to your library to build Home shelves.",
                see_all: "See all",
                search_library: "Search albums, artists, tracks",
                queue_empty: "Queue is empty.",
                nothing_playing: "Nothing playing",
                choose_music: "Choose music from Library",
                up_next: "Up Next",
                plugin_chain: "Plugin Chain",
                add: "Add",
                no_plugin_selected: "No plugin selected.",
                add_filter: "+ Add Filter",
                reset: "Reset",
                delete_filter: "Delete Filter",
                no_touch_parameters: "No touch-editable parameters for this plugin yet.",
                edit: "Edit",
                filters: "Filters",
                open_rack_editor: "Open Rack Editor",
                remove: "Remove",
                no_saved_streams: "No saved streams",
                play: "Play",
                back: "Back",
                next: "Next",
                search_shortcuts: "Search shortcuts",
                magic_radio: "Magic Radio",
                back_to_genres: "← Back to Genres",
                show_navigation: "Show navigation",
                hide_navigation: "Hide navigation",
                wizard: "Wizard",
            },
            Language::French => Self {
                language: Language::French,
                home: "Accueil",
                screen_guide: "Guide des écrans",
                show_tutorial: "Afficher le tutoriel",
                home_empty: "Ajoutez des albums à votre bibliothèque pour créer les rayons d’accueil.",
                see_all: "Tout voir",
                search_library: "Rechercher des albums, artistes ou pistes",
                queue_empty: "La file d’attente est vide.",
                nothing_playing: "Rien en cours",
                choose_music: "Choisissez de la musique dans la bibliothèque",
                up_next: "À suivre",
                plugin_chain: "Chaîne de traitement",
                add: "Ajouter",
                no_plugin_selected: "Aucun module sélectionné.",
                add_filter: "+ Ajouter un filtre",
                reset: "Réinitialiser",
                delete_filter: "Supprimer le filtre",
                no_touch_parameters: "Ce module ne propose pas encore de paramètres tactiles.",
                edit: "Modifier",
                filters: "Filtres",
                open_rack_editor: "Ouvrir l’éditeur de rack",
                remove: "Supprimer",
                no_saved_streams: "Aucun flux enregistré",
                play: "Lire",
                back: "Retour",
                next: "Suivant",
                search_shortcuts: "Rechercher des raccourcis",
                magic_radio: "Radio magique",
                back_to_genres: "← Retour aux genres",
                show_navigation: "Afficher la navigation",
                hide_navigation: "Masquer la navigation",
                wizard: "Assistant",
            },
            Language::German => Self {
                language: Language::German,
                home: "Startseite",
                screen_guide: "Bildschirmübersicht",
                show_tutorial: "Tutorial anzeigen",
                home_empty: "Fügen Sie Ihrer Mediathek Alben hinzu, um Startseitenregale zu erstellen.",
                see_all: "Alle anzeigen",
                search_library: "Alben, Künstler und Titel durchsuchen",
                queue_empty: "Die Warteschlange ist leer.",
                nothing_playing: "Nichts spielt gerade",
                choose_music: "Wähle Musik aus der Bibliothek",
                up_next: "Als Nächstes",
                plugin_chain: "Signalkette",
                add: "Hinzufügen",
                no_plugin_selected: "Kein Plugin ausgewählt.",
                add_filter: "+ Filter hinzufügen",
                reset: "Zurücksetzen",
                delete_filter: "Filter löschen",
                no_touch_parameters: "Für dieses Plugin sind noch keine Touch-Parameter verfügbar.",
                edit: "Bearbeiten",
                filters: "Filter",
                open_rack_editor: "Rack-Editor öffnen",
                remove: "Entfernen",
                no_saved_streams: "Keine gespeicherten Streams",
                play: "Abspielen",
                back: "Zurück",
                next: "Weiter",
                search_shortcuts: "Tastenkürzel durchsuchen",
                magic_radio: "Magic Radio",
                back_to_genres: "← Zurück zu den Genres",
                show_navigation: "Navigation anzeigen",
                hide_navigation: "Navigation ausblenden",
                wizard: "Assistent",
            },
            Language::Spanish => Self {
                language: Language::Spanish,
                home: "Inicio",
                screen_guide: "Guía de pantallas",
                show_tutorial: "Mostrar tutorial",
                home_empty: "Añada álbumes a su biblioteca para crear estantes de inicio.",
                see_all: "Ver todo",
                search_library: "Buscar álbumes, artistas y pistas",
                queue_empty: "La cola está vacía.",
                nothing_playing: "Nada en reproducción",
                choose_music: "Elige música de la Biblioteca",
                up_next: "A continuación",
                plugin_chain: "Cadena de señal",
                add: "Añadir",
                no_plugin_selected: "Ningún complemento seleccionado.",
                add_filter: "+ Añadir filtro",
                reset: "Restablecer",
                delete_filter: "Eliminar filtro",
                no_touch_parameters: "Este complemento aún no tiene parámetros editables de forma táctil.",
                edit: "Editar",
                filters: "Filtros",
                open_rack_editor: "Abrir editor de rack",
                remove: "Eliminar",
                no_saved_streams: "No hay emisiones guardadas",
                play: "Reproducir",
                back: "Atrás",
                next: "Siguiente",
                search_shortcuts: "Buscar atajos",
                magic_radio: "Radio mágica",
                back_to_genres: "← Volver a los géneros",
                show_navigation: "Mostrar navegación",
                hide_navigation: "Ocultar navegación",
                wizard: "Asistente",
            },
        }
    }
}

impl PhoneTranslations {
    #[must_use]
    pub fn active(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).active(),
            ),
            Language::English => "Active",
            Language::French => "Actif",
            Language::German => "Aktiv",
            Language::Spanish => "Activo",
        }
    }

    #[must_use]
    pub fn muted(self) -> &'static str {
        match self.language {
            Language::Pseudo => {
                pseudo_borrowed(self.language, Self::for_language(Language::English).muted())
            }
            Language::English => "Muted",
            Language::French => "Muet",
            Language::German => "Stumm",
            Language::Spanish => "Silenciado",
        }
    }

    #[must_use]
    pub fn done(self) -> &'static str {
        match self.language {
            Language::Pseudo => {
                pseudo_borrowed(self.language, Self::for_language(Language::English).done())
            }
            Language::English => "Done",
            Language::French => "Terminé",
            Language::German => "Fertig",
            Language::Spanish => "Listo",
        }
    }

    #[must_use]
    pub fn tracks(self, count: usize) -> String {
        let value = match self.language {
            Language::Pseudo => Self::for_language(Language::English).tracks(count),
            Language::English if count == 1 => "1 track".to_string(),
            Language::English => format!("{count} tracks"),
            Language::French if count == 1 => "1 piste".to_string(),
            Language::French => format!("{count} pistes"),
            Language::German if count == 1 => "1 Titel".to_string(),
            Language::German => format!("{count} Titel"),
            Language::Spanish if count == 1 => "1 pista".to_string(),
            Language::Spanish => format!("{count} pistas"),
        };
        if self.language == Language::Pseudo {
            pseudo_owned(self.language, value)
        } else {
            value
        }
    }

    #[must_use]
    pub fn untitled(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).untitled(),
            ),
            Language::English => "Untitled",
            Language::French => "Sans titre",
            Language::German => "Ohne Titel",
            Language::Spanish => "Sin título",
        }
    }

    #[must_use]
    pub fn unknown_artist(self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).unknown_artist(),
            ),
            Language::English => "Unknown artist",
            Language::French => "Artiste inconnu",
            Language::German => "Unbekannter Künstler",
            Language::Spanish => "Artista desconocido",
        }
    }

    #[must_use]
    pub fn decrease(self, label: &str) -> String {
        let value = match self.language {
            Language::Pseudo => Self::for_language(Language::English).decrease(label),
            Language::English => format!("Decrease {label}"),
            Language::French => format!("Diminuer {label}"),
            Language::German => format!("{label} verringern"),
            Language::Spanish => format!("Disminuir {label}"),
        };
        if self.language == Language::Pseudo {
            pseudo_owned(self.language, value)
        } else {
            value
        }
    }

    #[must_use]
    pub fn increase(self, label: &str) -> String {
        let value = match self.language {
            Language::Pseudo => Self::for_language(Language::English).increase(label),
            Language::English => format!("Increase {label}"),
            Language::French => format!("Augmenter {label}"),
            Language::German => format!("{label} erhöhen"),
            Language::Spanish => format!("Aumentar {label}"),
        };
        if self.language == Language::Pseudo {
            pseudo_owned(self.language, value)
        } else {
            value
        }
    }
}

/// Copy used by the compact phone-only tool wrappers. Kept separate from
/// `PhoneTranslations` so each translation bundle remains focused and below
/// the project struct-field budget.
#[derive(Debug, Clone, Copy)]
pub struct PhoneToolTranslations {
    pub spectrum: &'static str,
    pub held_analyzer_frame: &'static str,
    pub smoothed_live_analyzer: &'static str,
    pub live_analyzer: &'static str,
    pub plugin_graph: &'static str,
    pub signal_flow: &'static str,
    pub remote_sources: &'static str,
    pub on: &'static str,
    pub off: &'static str,
    pub hold: &'static str,
    pub smooth: &'static str,
    pub graph: &'static str,
    pub list: &'static str,
    pub actions: &'static str,
    pub sources: &'static str,
    pub more: &'static str,
    pub plugin_rack: &'static str,
    pub eq: &'static str,
    pub bypass: &'static str,
}

impl PhoneToolTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                spectrum: "Spectrum",
                held_analyzer_frame: "Held analyzer frame",
                smoothed_live_analyzer: "Smoothed live analyzer",
                live_analyzer: "Live analyzer",
                plugin_graph: "Plugin Graph",
                signal_flow: "Signal flow",
                remote_sources: "Remote and internet sources",
                on: "On",
                off: "Off",
                hold: "Hold",
                smooth: "Smooth",
                graph: "Graph",
                list: "List",
                actions: "Actions",
                sources: "Sources",
                more: "More",
                plugin_rack: "Plugin Rack",
                eq: "EQ",
                bypass: "Bypass",
            },
            Language::French => Self {
                spectrum: "Spectre",
                held_analyzer_frame: "Image d’analyse figée",
                smoothed_live_analyzer: "Analyseur en direct lissé",
                live_analyzer: "Analyseur en direct",
                plugin_graph: "Graphe des modules",
                signal_flow: "Flux du signal",
                remote_sources: "Sources distantes et Internet",
                on: "Activé",
                off: "Désactivé",
                hold: "Figer",
                smooth: "Lisser",
                graph: "Graphe",
                list: "Liste",
                actions: "Actions",
                sources: "Sources",
                more: "Plus",
                plugin_rack: "Rack de modules",
                eq: "Égaliseur",
                bypass: "Contourner",
            },
            Language::German => Self {
                spectrum: "Spektrum",
                held_analyzer_frame: "Gehaltenes Analysatorbild",
                smoothed_live_analyzer: "Geglätteter Live-Analysator",
                live_analyzer: "Live-Analysator",
                plugin_graph: "Plugin-Diagramm",
                signal_flow: "Signalfluss",
                remote_sources: "Remote- und Internetquellen",
                on: "Ein",
                off: "Aus",
                hold: "Halten",
                smooth: "Glätten",
                graph: "Diagramm",
                list: "Liste",
                actions: "Aktionen",
                sources: "Quellen",
                more: "Mehr",
                plugin_rack: "Plugin-Rack",
                eq: "EQ",
                bypass: "Umgehen",
            },
            Language::Spanish => Self {
                spectrum: "Espectro",
                held_analyzer_frame: "Fotograma de analizador retenido",
                smoothed_live_analyzer: "Analizador en directo suavizado",
                live_analyzer: "Analizador en directo",
                plugin_graph: "Gráfico de complementos",
                signal_flow: "Flujo de señal",
                remote_sources: "Fuentes remotas y de Internet",
                on: "Activado",
                off: "Desactivado",
                hold: "Retener",
                smooth: "Suavizar",
                graph: "Gráfico",
                list: "Lista",
                actions: "Acciones",
                sources: "Fuentes",
                more: "Más",
                plugin_rack: "Rack de complementos",
                eq: "EQ",
                bypass: "Omitir",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PhoneLibraryTranslations {
    pub import_music: &'static str,
    pub year: &'static str,
    pub genre: &'static str,
    pub artist: &'static str,
    pub album: &'static str,
    pub tracks: &'static str,
    pub composer: &'static str,
    pub stereo: &'static str,
    pub multichannel: &'static str,
}

impl PhoneLibraryTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                import_music: "Import Music",
                year: "Year",
                genre: "Genre",
                artist: "Artist",
                album: "Album",
                tracks: "Tracks",
                composer: "Composer",
                stereo: "Stereo",
                multichannel: "Multichannel",
            },
            Language::French => Self {
                import_music: "Importer de la musique",
                year: "Année",
                genre: "Genre",
                artist: "Artiste",
                album: "Album",
                tracks: "Pistes",
                composer: "Compositeur",
                stereo: "Stéréo",
                multichannel: "Multicanal",
            },
            Language::German => Self {
                import_music: "Musik importieren",
                year: "Jahr",
                genre: "Genre",
                artist: "Künstler",
                album: "Album",
                tracks: "Titel",
                composer: "Komponist",
                stereo: "Stereo",
                multichannel: "Mehrkanal",
            },
            Language::Spanish => Self {
                import_music: "Importar música",
                year: "Año",
                genre: "Género",
                artist: "Artista",
                album: "Álbum",
                tracks: "Pistas",
                composer: "Compositor",
                stereo: "Estéreo",
                multichannel: "Multicanal",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RoomEqReportTranslations {
    chart: RoomEqChartTranslations,
}

impl std::ops::Deref for RoomEqReportTranslations {
    type Target = RoomEqChartTranslations;

    fn deref(&self) -> &Self::Target {
        &self.chart
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RoomEqChartTranslations {
    overview: RoomEqOverviewTranslations,
    pub crossover_frequencies: &'static str,
    pub original_vs_corrected: &'static str,
    pub sum: &'static str,
    pub original: &'static str,
    pub tonal_balance: &'static str,
    pub phase_response: &'static str,
    pub ir: &'static str,
    pub group_delay: &'static str,
    pub smoothing: &'static str,
    pub auto: &'static str,
    pub trend: &'static str,
    pub normalize: &'static str,
    pub channel: &'static str,
    pub main_ms: &'static str,
    pub pre_peak_db: &'static str,
    pub post_peak_db: &'static str,
    pub pre_audible_db: &'static str,
    pub post_audible_db: &'static str,
    pub penalty: &'static str,
    pub fir_temporal_masking: &'static str,
    pub epa_temporal_masking: &'static str,
    pub modal: &'static str,
    pub fir_ir: &'static str,
    pub current_phase: &'static str,
    pub optimization_process: &'static str,
    pub iterations: &'static str,
    pub loss: &'static str,
    pub target_curve: &'static str,
    pub chart_unavailable: &'static str,
}

impl std::ops::Deref for RoomEqChartTranslations {
    type Target = RoomEqOverviewTranslations;

    fn deref(&self) -> &Self::Target {
        &self.overview
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RoomEqOverviewTranslations {
    pub optimization_summary: &'static str,
    pub bass_management: &'static str,
    pub bass_routing_graph: &'static str,
    pub rms_programme_gain: &'static str,
    pub all_channels_overview: &'static str,
    pub epa_scores: &'static str,
    pub metric: &'static str,
    pub before_eq: &'static str,
    pub after_eq: &'static str,
    pub delta: &'static str,
    pub preference: &'static str,
    pub evaluation: &'static str,
    pub potency: &'static str,
    pub activity: &'static str,
    pub sharpness_acum: &'static str,
    pub roughness: &'static str,
    pub total_loudness_sone: &'static str,
    pub loudness_balance: &'static str,
    pub epa_interpretation: &'static str,
    pub eq_filters: &'static str,
    pub impulse_response: &'static str,
    pub type_label: &'static str,
    pub crossover_label: &'static str,
    pub room_eq_filters: &'static str,
    pub broadband_precorrection_filters: &'static str,
}

impl RoomEqReportTranslations {
    #[must_use]
    pub fn summary_labels(language: Language) -> [&'static str; 8] {
        match language {
            Language::English => [
                "Version",
                "Algorithm",
                "Loss function",
                "Score Before",
                "Score After",
                "Improvement",
                "Timestamp",
                "EPA Preference (avg)",
            ],
            Language::French => [
                "Version",
                "Algorithme",
                "Fonction de coût",
                "Score avant",
                "Score après",
                "Amélioration",
                "Horodatage",
                "Préférence EPA (moyenne)",
            ],
            Language::German => [
                "Version",
                "Algorithmus",
                "Verlustfunktion",
                "Bewertung vorher",
                "Bewertung nachher",
                "Verbesserung",
                "Zeitstempel",
                "EPA-Präferenz (Mittelwert)",
            ],
            Language::Spanish => [
                "Versión",
                "Algoritmo",
                "Función de pérdida",
                "Puntuación anterior",
                "Puntuación posterior",
                "Mejora",
                "Marca de tiempo",
                "Preferencia EPA (media)",
            ],
            Language::Pseudo => [
                "[Vëřšïöñ]",
                "[Ålgöřïţhm]",
                "[Ŀöšš füñçţïöñ]",
                "[Šçöřë bëföřë]",
                "[Šçöřë åfţëř]",
                "[Ïmþřövëmëñţ]",
                "[Ţïmëšţåmþ]",
                "[ËÞÅ þřëfëřëñçë (åvg)]",
            ],
        }
    }

    #[must_use]
    pub fn source_labels(language: Language) -> [&'static str; 4] {
        match language {
            Language::English => ["Measurement sources", "Microphone", "Position", "Unknown"],
            Language::French => ["Sources des mesures", "Microphone", "Position", "Inconnu"],
            Language::German => ["Messquellen", "Mikrofon", "Position", "Unbekannt"],
            Language::Spanish => [
                "Fuentes de medición",
                "Micrófono",
                "Posición",
                "Desconocido",
            ],
            Language::Pseudo => [
                "[Mëåšüřëmëñţ šöüřçëš]",
                "[Mïçřöþhöñë]",
                "[Þöšïţïöñ]",
                "[Üñķñöwñ]",
            ],
        }
    }

    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                chart: RoomEqChartTranslations {
                    overview: RoomEqOverviewTranslations {
                        optimization_summary: "Optimization Summary",
                        bass_management: "Bass Management",
                        bass_routing_graph: "Bass Management Routing Graph",
                        rms_programme_gain: "RMS programme gain",
                        all_channels_overview: "All Channels Overview",
                        epa_scores: "EPA Psychoacoustic Scores",
                        metric: "Metric",
                        before_eq: "Before EQ",
                        after_eq: "After EQ",
                        delta: "Delta",
                        preference: "Preference",
                        evaluation: "Evaluation",
                        potency: "Potency",
                        activity: "Activity",
                        sharpness_acum: "Sharpness (acum)",
                        roughness: "Roughness",
                        total_loudness_sone: "Total loudness (sone)",
                        loudness_balance: "Loudness balance",
                        epa_interpretation: "Higher is better for Preference / Evaluation / Total loudness / Loudness balance; lower is better for Activity / Sharpness deviation / Roughness.",
                        eq_filters: "EQ Filters",
                        impulse_response: "Impulse Response",
                        type_label: "Type:",
                        crossover_label: "Crossover:",
                        room_eq_filters: "Room EQ Filters",
                        broadband_precorrection_filters: "Broadband Pre-correction Filters",
                    },
                    crossover_frequencies: "Crossover Frequencies",
                    original_vs_corrected: "Original vs Corrected",
                    sum: "Sum",
                    original: "Original",
                    tonal_balance: "Tonal Balance",
                    phase_response: "Phase Response",
                    ir: "IR",
                    group_delay: "Group Delay",
                    smoothing: "Smoothing",
                    auto: "Auto",
                    trend: "Trend",
                    normalize: "Normalize",
                    channel: "Channel",
                    main_ms: "Main (ms)",
                    pre_peak_db: "Pre peak (dB)",
                    post_peak_db: "Post peak (dB)",
                    pre_audible_db: "Pre audible (dB)",
                    post_audible_db: "Post audible (dB)",
                    penalty: "Penalty",
                    fir_temporal_masking: "FIR Temporal Masking",
                    epa_temporal_masking: "EPA Temporal Masking",
                    modal: "Modal",
                    fir_ir: "FIR IR",
                    current_phase: "Current phase:",
                    optimization_process: "Optimization Process",
                    iterations: "Iterations",
                    loss: "Loss",
                    target_curve: "Target Curve",
                    chart_unavailable: "Unable to render chart",
                },
            },
            Language::French => Self {
                chart: RoomEqChartTranslations {
                    overview: RoomEqOverviewTranslations {
                        optimization_summary: "Résumé de l’optimisation",
                        bass_management: "Gestion des graves",
                        bass_routing_graph: "Graphe de routage des graves",
                        rms_programme_gain: "Gain RMS du programme",
                        all_channels_overview: "Vue d’ensemble des canaux",
                        epa_scores: "Scores psychoacoustiques EPA",
                        metric: "Mesure",
                        before_eq: "Avant EQ",
                        after_eq: "Après EQ",
                        delta: "Écart",
                        preference: "Préférence",
                        evaluation: "Évaluation",
                        potency: "Puissance",
                        activity: "Activité",
                        sharpness_acum: "Acuité (acum)",
                        roughness: "Rugosité",
                        total_loudness_sone: "Sonie totale (sone)",
                        loudness_balance: "Équilibre de sonie",
                        epa_interpretation: "Une valeur élevée est préférable pour Préférence / Évaluation / Sonie totale / Équilibre de sonie ; une valeur faible est préférable pour Activité / Écart d’acuité / Rugosité.",
                        eq_filters: "Filtres d’égalisation",
                        impulse_response: "Réponse impulsionnelle",
                        type_label: "Type :",
                        crossover_label: "Filtre répartiteur :",
                        room_eq_filters: "Filtres de correction de salle",
                        broadband_precorrection_filters: "Filtres de précorrection large bande",
                    },
                    crossover_frequencies: "Fréquences de coupure",
                    original_vs_corrected: "Original et corrigé",
                    sum: "Somme",
                    original: "Original",
                    tonal_balance: "Équilibre tonal",
                    phase_response: "Réponse de phase",
                    ir: "RI",
                    group_delay: "Retard de groupe",
                    smoothing: "Lissage",
                    auto: "Auto",
                    trend: "Tendance",
                    normalize: "Normaliser",
                    channel: "Canal",
                    main_ms: "Principal (ms)",
                    pre_peak_db: "Pic avant (dB)",
                    post_peak_db: "Pic après (dB)",
                    pre_audible_db: "Audible avant (dB)",
                    post_audible_db: "Audible après (dB)",
                    penalty: "Pénalité",
                    fir_temporal_masking: "Masquage temporel FIR",
                    epa_temporal_masking: "Masquage temporel EPA",
                    modal: "Modal",
                    fir_ir: "RI FIR",
                    current_phase: "Phase actuelle :",
                    optimization_process: "Processus d’optimisation",
                    iterations: "Itérations",
                    loss: "Perte",
                    target_curve: "Courbe cible",
                    chart_unavailable: "Impossible d’afficher le graphique",
                },
            },
            Language::German => Self {
                chart: RoomEqChartTranslations {
                    overview: RoomEqOverviewTranslations {
                        optimization_summary: "Optimierungsübersicht",
                        bass_management: "Bassmanagement",
                        bass_routing_graph: "Routing-Graph des Bassmanagements",
                        rms_programme_gain: "RMS-Programmverstärkung",
                        all_channels_overview: "Übersicht aller Kanäle",
                        epa_scores: "Psychoakustische EPA-Werte",
                        metric: "Messgröße",
                        before_eq: "Vor EQ",
                        after_eq: "Nach EQ",
                        delta: "Differenz",
                        preference: "Präferenz",
                        evaluation: "Bewertung",
                        potency: "Potenz",
                        activity: "Aktivität",
                        sharpness_acum: "Schärfe (acum)",
                        roughness: "Rauigkeit",
                        total_loudness_sone: "Gesamtlautheit (Sone)",
                        loudness_balance: "Lautheitsbalance",
                        epa_interpretation: "Höher ist besser für Präferenz / Bewertung / Gesamtlautheit / Lautheitsbalance; niedriger ist besser für Aktivität / Schärfeabweichung / Rauigkeit.",
                        eq_filters: "EQ-Filter",
                        impulse_response: "Impulsantwort",
                        type_label: "Typ:",
                        crossover_label: "Frequenzweiche:",
                        room_eq_filters: "Raum-EQ-Filter",
                        broadband_precorrection_filters: "Breitband-Vorkorrekturfilter",
                    },
                    crossover_frequencies: "Trennfrequenzen",
                    original_vs_corrected: "Original und korrigiert",
                    sum: "Summe",
                    original: "Original",
                    tonal_balance: "Tonale Balance",
                    phase_response: "Phasengang",
                    ir: "IR",
                    group_delay: "Gruppenlaufzeit",
                    smoothing: "Glättung",
                    auto: "Auto",
                    trend: "Trend",
                    normalize: "Normalisieren",
                    channel: "Kanal",
                    main_ms: "Hauptsignal (ms)",
                    pre_peak_db: "Vor-Pegelspitze (dB)",
                    post_peak_db: "Nach-Pegelspitze (dB)",
                    pre_audible_db: "Vorher hörbar (dB)",
                    post_audible_db: "Nachher hörbar (dB)",
                    penalty: "Strafwert",
                    fir_temporal_masking: "Zeitliche FIR-Maskierung",
                    epa_temporal_masking: "Zeitliche EPA-Maskierung",
                    modal: "Modal",
                    fir_ir: "FIR-IR",
                    current_phase: "Aktuelle Phase:",
                    optimization_process: "Optimierungsverlauf",
                    iterations: "Iterationen",
                    loss: "Verlust",
                    target_curve: "Zielkurve",
                    chart_unavailable: "Diagramm kann nicht angezeigt werden",
                },
            },
            Language::Spanish => Self {
                chart: RoomEqChartTranslations {
                    overview: RoomEqOverviewTranslations {
                        optimization_summary: "Resumen de optimización",
                        bass_management: "Gestión de graves",
                        bass_routing_graph: "Grafo de enrutamiento de graves",
                        rms_programme_gain: "Ganancia RMS del programa",
                        all_channels_overview: "Resumen de todos los canales",
                        epa_scores: "Puntuaciones psicoacústicas EPA",
                        metric: "Métrica",
                        before_eq: "Antes de EQ",
                        after_eq: "Después de EQ",
                        delta: "Diferencia",
                        preference: "Preferencia",
                        evaluation: "Evaluación",
                        potency: "Potencia",
                        activity: "Actividad",
                        sharpness_acum: "Agudeza (acum)",
                        roughness: "Aspereza",
                        total_loudness_sone: "Sonoridad total (sone)",
                        loudness_balance: "Equilibrio de sonoridad",
                        epa_interpretation: "Un valor alto es mejor para Preferencia / Evaluación / Sonoridad total / Equilibrio de sonoridad; uno bajo es mejor para Actividad / Desviación de agudeza / Aspereza.",
                        eq_filters: "Filtros de EQ",
                        impulse_response: "Respuesta al impulso",
                        type_label: "Tipo:",
                        crossover_label: "Crossover:",
                        room_eq_filters: "Filtros de EQ de sala",
                        broadband_precorrection_filters: "Filtros de precorrección de banda ancha",
                    },
                    crossover_frequencies: "Frecuencias de cruce",
                    original_vs_corrected: "Original y corregido",
                    sum: "Suma",
                    original: "Original",
                    tonal_balance: "Equilibrio tonal",
                    phase_response: "Respuesta de fase",
                    ir: "RI",
                    group_delay: "Retardo de grupo",
                    smoothing: "Suavizado",
                    auto: "Auto",
                    trend: "Tendencia",
                    normalize: "Normalizar",
                    channel: "Canal",
                    main_ms: "Principal (ms)",
                    pre_peak_db: "Pico previo (dB)",
                    post_peak_db: "Pico posterior (dB)",
                    pre_audible_db: "Audible previo (dB)",
                    post_audible_db: "Audible posterior (dB)",
                    penalty: "Penalización",
                    fir_temporal_masking: "Enmascaramiento temporal FIR",
                    epa_temporal_masking: "Enmascaramiento temporal EPA",
                    modal: "Modal",
                    fir_ir: "RI FIR",
                    current_phase: "Fase actual:",
                    optimization_process: "Proceso de optimización",
                    iterations: "Iteraciones",
                    loss: "Pérdida",
                    target_curve: "Curva objetivo",
                    chart_unavailable: "No se puede mostrar el gráfico",
                },
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LevelMeterTranslations {
    pub gain_reduction: &'static str,
    pub peak: &'static str,
    pub true_peak: &'static str,
    pub max_true_peak: &'static str,
    pub max_momentary: &'static str,
    pub max_shortterm: &'static str,
    pub true_peak_unavailable: &'static str,
    pub lufs: &'static str,
    pub lra: &'static str,
    pub lra_not_stable: &'static str,
    pub peak_spread: &'static str,
    pub even: &'static str,
    pub stereo_width: &'static str,
    pub mono: &'static str,
    pub wide: &'static str,
    pub meters: &'static str,
    pub level_meters: &'static str,
    pub stereo_width_unavailable: &'static str,
    pub group: &'static str,
    pub selected: &'static str,
    pub mute: &'static str,
    pub solo: &'static str,
    pub dim: &'static str,
    pub no_data: &'static str,
    pub no_data_hint: &'static str,
    pub loudness_start: &'static str,
    pub loudness_pause: &'static str,
    pub loudness_continue: &'static str,
    pub loudness_reset: &'static str,
    pub loudness_retry: &'static str,
    pub integrated_running: &'static str,
    pub integrated_paused: &'static str,
    pub control_waiting: &'static str,
    pub control_monitor_changed: &'static str,
    pub control_superseded: &'static str,
    pub control_unavailable: &'static str,
    pub control_id_exhausted: &'static str,
    pub control_submission_failed: &'static str,
}

impl LevelMeterTranslations {
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                gain_reduction: "Gain Reduction",
                peak: "Peak",
                true_peak: "True Peak",
                max_true_peak: "Max TP",
                max_momentary: "Max momentary",
                max_shortterm: "Max short-term",
                true_peak_unavailable: "Unavailable",
                lufs: "LUFS",
                lra: "LRA",
                lra_not_stable: "Not stable",
                peak_spread: "Peak Spread",
                even: "Even",
                stereo_width: "Stereo Width",
                mono: "Mono",
                wide: "Wide",
                meters: "Meters",
                level_meters: "Level Meters",
                stereo_width_unavailable: "Stereo width requires two active channels",
                group: "Group",
                selected: "Selected",
                mute: "Mute",
                solo: "Solo",
                dim: "Dim",
                no_data: "No meter data",
                no_data_hint: "Start playback to see live channel levels.",
                loudness_start: "Start I/LRA",
                loudness_pause: "Pause I/LRA",
                loudness_continue: "Continue I/LRA",
                loudness_reset: "Reset I/LRA",
                loudness_retry: "Retry",
                integrated_running: "I/LRA running",
                integrated_paused: "I/LRA paused",
                control_waiting: "Waiting for meter update",
                control_monitor_changed: "Monitor changed; request not confirmed",
                control_superseded: "Request superseded",
                control_unavailable: "Meter analyzer unavailable",
                control_id_exhausted: "Control request ID exhausted",
                control_submission_failed: "Control submission failed",
            },
            Language::French => Self {
                gain_reduction: "Réduction de gain",
                peak: "Crête",
                true_peak: "Crête vraie",
                max_true_peak: "TP max",
                max_momentary: "Max. momentané",
                max_shortterm: "Max. court terme",
                true_peak_unavailable: "Indisponible",
                lufs: "LUFS",
                lra: "LRA",
                lra_not_stable: "Pas encore stable",
                peak_spread: "Écart de crête",
                even: "Uniforme",
                stereo_width: "Largeur stéréo",
                mono: "Mono",
                wide: "Large",
                meters: "Indicateurs",
                level_meters: "Indicateurs de niveau",
                stereo_width_unavailable: "La largeur stéréo nécessite deux canaux actifs",
                group: "Groupe",
                selected: "Sélectionné",
                mute: "Muet",
                solo: "Solo",
                dim: "Atténuer",
                no_data: "Aucune donnée de niveau",
                no_data_hint: "Lancez la lecture pour voir les niveaux des canaux en direct.",
                loudness_start: "Démarrer I/LRA",
                loudness_pause: "Mettre I/LRA en pause",
                loudness_continue: "Reprendre I/LRA",
                loudness_reset: "Réinitialiser I/LRA",
                loudness_retry: "Réessayer",
                integrated_running: "I/LRA actif",
                integrated_paused: "I/LRA en pause",
                control_waiting: "En attente de la mise à jour du vumètre",
                control_monitor_changed: "Moniteur modifié ; commande non confirmée",
                control_superseded: "Commande remplacée",
                control_unavailable: "Analyseur de niveau indisponible",
                control_id_exhausted: "Identifiant de commande épuisé",
                control_submission_failed: "Échec de l’envoi de la commande",
            },
            Language::German => Self {
                gain_reduction: "Pegelreduktion",
                peak: "Spitze",
                true_peak: "True Peak",
                max_true_peak: "Max TP",
                max_momentary: "Max. Momentan",
                max_shortterm: "Max. Kurzzeit",
                true_peak_unavailable: "Nicht verfügbar",
                lufs: "LUFS",
                lra: "LRA",
                lra_not_stable: "Noch nicht stabil",
                peak_spread: "Spitzenstreuung",
                even: "Gleichmäßig",
                stereo_width: "Stereobreite",
                mono: "Mono",
                wide: "Breit",
                meters: "Anzeigen",
                level_meters: "Pegelanzeigen",
                stereo_width_unavailable: "Stereobreite erfordert zwei aktive Kanäle",
                group: "Gruppe",
                selected: "Ausgewählt",
                mute: "Stumm",
                solo: "Solo",
                dim: "Absenken",
                no_data: "Keine Pegeldaten",
                no_data_hint: "Starten Sie die Wiedergabe, um Live-Kanalpegel zu sehen.",
                loudness_start: "I/LRA starten",
                loudness_pause: "I/LRA pausieren",
                loudness_continue: "I/LRA fortsetzen",
                loudness_reset: "I/LRA zurücksetzen",
                loudness_retry: "Erneut versuchen",
                integrated_running: "I/LRA läuft",
                integrated_paused: "I/LRA pausiert",
                control_waiting: "Warte auf Pegelanzeige",
                control_monitor_changed: "Monitor geändert; Anfrage nicht bestätigt",
                control_superseded: "Anfrage überholt",
                control_unavailable: "Pegelanalysator nicht verfügbar",
                control_id_exhausted: "Befehls-ID erschöpft",
                control_submission_failed: "Befehl konnte nicht gesendet werden",
            },
            Language::Spanish => Self {
                gain_reduction: "Reducción de ganancia",
                peak: "Pico",
                true_peak: "Pico verdadero",
                max_true_peak: "Pico máx.",
                max_momentary: "Máx. momentáneo",
                max_shortterm: "Máx. corto plazo",
                true_peak_unavailable: "No disponible",
                lufs: "LUFS",
                lra: "LRA",
                lra_not_stable: "Aún no estable",
                peak_spread: "Dispersión de picos",
                even: "Uniforme",
                stereo_width: "Anchura estéreo",
                mono: "Mono",
                wide: "Amplio",
                meters: "Medidores",
                level_meters: "Medidores de nivel",
                stereo_width_unavailable: "La anchura estéreo requiere dos canales activos",
                group: "Grupo",
                selected: "Seleccionado",
                mute: "Silenciar",
                solo: "Solo",
                dim: "Atenuar",
                no_data: "Sin datos de nivel",
                no_data_hint: "Inicie la reproducción para ver los niveles de canal en directo.",
                loudness_start: "Iniciar I/LRA",
                loudness_pause: "Pausar I/LRA",
                loudness_continue: "Continuar I/LRA",
                loudness_reset: "Restablecer I/LRA",
                loudness_retry: "Reintentar",
                integrated_running: "I/LRA en marcha",
                integrated_paused: "I/LRA en pausa",
                control_waiting: "Esperando la actualización del medidor",
                control_monitor_changed: "Monitor cambiado; solicitud sin confirmar",
                control_superseded: "Solicitud reemplazada",
                control_unavailable: "Analizador de nivel no disponible",
                control_id_exhausted: "Se agotó el ID de control",
                control_submission_failed: "No se pudo enviar el control",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EqBandActionTranslations {
    pub add: &'static str,
    pub remove: &'static str,
    pub reset: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct EqViewTranslations {
    pub no_bands: &'static str,
    pub chart_unavailable: &'static str,
    pub all_channels: &'static str,
    pub per_channel: &'static str,
    pub type_label: &'static str,
    pub algorithm: &'static str,
    pub active: &'static str,
    pub graph: &'static str,
    pub all: &'static str,
    pub per_channel_short: &'static str,
    pub copy_all_to_selected: &'static str,
    pub copy_selected_to_all: &'static str,
    pub confirm_copy_all_to_selected: &'static str,
    pub confirm_copy_selected_to_all: &'static str,
    pub solo: &'static str,
    pub mute: &'static str,
    pub frequency: &'static str,
    pub gain: &'static str,
    pub quality_factor: &'static str,
    pub filters: &'static str,
    pub fir_length: &'static str,
    pub phase: &'static str,
    pub minimum_phase: &'static str,
    pub linear_phase: &'static str,
    pub latency: &'static str,
    pub auto_gain: &'static str,
    pub on: &'static str,
    pub off: &'static str,
    pub mix: &'static str,
    pub band_actions: EqBandActionTranslations,
}

impl EqViewTranslations {
    #[must_use]
    pub fn wheel_hint(language: Language) -> &'static str {
        match language {
            Language::English => {
                "Scroll to navigate · Alt/Option + scroll: Q · Alt/Option + Shift + scroll: gain"
            }
            Language::French => {
                "Défilement : navigation · Alt/Option + défilement : Q · Alt/Option + Maj + défilement : gain"
            }
            Language::German => {
                "Scrollen: Navigation · Alt/Option + Scrollen: Q · Alt/Option + Umschalt + Scrollen: Verstärkung"
            }
            Language::Spanish => {
                "Desplazar: navegar · Alt/Option + desplazar: Q · Alt/Option + Mayús + desplazar: ganancia"
            }
            Language::Pseudo => {
                "[Scrôll: nàvïgàtïôn · Alt/Option + scrôll: Q · Alt/Option + Shift + scrôll: gàïn]"
            }
        }
    }

    #[must_use]
    pub fn frequency_axis(language: Language) -> &'static str {
        match language {
            Language::English => "Frequency (Hz)",
            Language::French => "Fréquence (Hz)",
            Language::German => "Frequenz (Hz)",
            Language::Spanish => "Frecuencia (Hz)",
            Language::Pseudo => "[Frèqüèncÿ (Hz)]",
        }
    }

    #[must_use]
    pub fn order(language: Language) -> &'static str {
        match language {
            Language::English => "Order",
            Language::French => "Ordre",
            Language::German => "Ordnung",
            Language::Spanish => "Orden",
            Language::Pseudo => "[Ôrdér]",
        }
    }

    #[must_use]
    pub fn topology(language: Language) -> &'static str {
        match language {
            Language::English => "Topology",
            Language::French | Language::German => "Topologie",
            Language::Spanish => "Topología",
            Language::Pseudo => "[Tôpôlôgÿ]",
        }
    }

    #[must_use]
    pub fn oversampling(language: Language) -> &'static str {
        match language {
            Language::English => "Oversampling",
            Language::French => "Suréchantillonnage",
            Language::German => "Überabtastung",
            Language::Spanish => "Sobremuestreo",
            Language::Pseudo => "[Ôvérsàmplïng]",
        }
    }

    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                no_bands: "No bands",
                chart_unavailable: "Unable to render chart",
                all_channels: "All Channels",
                per_channel: "Per Channel",
                type_label: "Type",
                algorithm: "Algorithm",
                active: "Active",
                graph: "Graph",
                all: "All",
                per_channel_short: "Per Ch",
                copy_all_to_selected: "Copy All → Selected",
                copy_selected_to_all: "Copy Selected → All",
                confirm_copy_all_to_selected: "Click Copy All → Selected again to replace this channel",
                confirm_copy_selected_to_all: "Click Copy Selected → All again to replace every channel",
                solo: "Solo",
                mute: "Mute",
                frequency: "Freq",
                gain: "Gain",
                quality_factor: "Q",
                filters: "Filters",
                fir_length: "FIR length",
                phase: "Phase",
                minimum_phase: "Minimum",
                linear_phase: "Linear",
                latency: "Latency",
                auto_gain: "Auto-gain",
                on: "On",
                off: "Off",
                mix: "Mix",
                band_actions: EqBandActionTranslations {
                    add: "Add band",
                    remove: "Remove selected band",
                    reset: "Reset selected band",
                },
            },
            Language::French => Self {
                no_bands: "Aucune bande",
                chart_unavailable: "Impossible d’afficher le graphique",
                all_channels: "Tous les canaux",
                per_channel: "Par canal",
                type_label: "Type",
                algorithm: "Algorithme",
                active: "Actif",
                graph: "Graphique",
                all: "Tous",
                per_channel_short: "Par canal",
                copy_all_to_selected: "Copier tout → sélection",
                copy_selected_to_all: "Copier la sélection → tout",
                confirm_copy_all_to_selected: "Cliquez à nouveau pour remplacer ce canal par les réglages globaux",
                confirm_copy_selected_to_all: "Cliquez à nouveau pour remplacer tous les canaux",
                solo: "Solo",
                mute: "Muet",
                frequency: "Fréq.",
                gain: "Gain",
                quality_factor: "Q",
                filters: "Filtres",
                fir_length: "Longueur FIR",
                phase: "Phase",
                minimum_phase: "Minimale",
                linear_phase: "Linéaire",
                latency: "Latence",
                auto_gain: "Gain auto",
                on: "Activé",
                off: "Désactivé",
                mix: "Mix",
                band_actions: EqBandActionTranslations {
                    add: "Ajouter une bande",
                    remove: "Supprimer la bande sélectionnée",
                    reset: "Réinitialiser la bande sélectionnée",
                },
            },
            Language::German => Self {
                no_bands: "Keine Bänder",
                chart_unavailable: "Diagramm kann nicht angezeigt werden",
                all_channels: "Alle Kanäle",
                per_channel: "Pro Kanal",
                type_label: "Typ",
                algorithm: "Algorithmus",
                active: "Aktiv",
                graph: "Diagramm",
                all: "Alle",
                per_channel_short: "Pro Kanal",
                copy_all_to_selected: "Alle → Auswahl kopieren",
                copy_selected_to_all: "Auswahl → Alle kopieren",
                confirm_copy_all_to_selected: "Erneut klicken, um diesen Kanal durch die globalen Werte zu ersetzen",
                confirm_copy_selected_to_all: "Erneut klicken, um alle Kanäle zu ersetzen",
                solo: "Solo",
                mute: "Stumm",
                frequency: "Freq.",
                gain: "Gain",
                quality_factor: "Q",
                filters: "Filter",
                fir_length: "FIR-Länge",
                phase: "Phase",
                minimum_phase: "Minimum",
                linear_phase: "Linear",
                latency: "Latenz",
                auto_gain: "Auto-Gain",
                on: "Ein",
                off: "Aus",
                mix: "Mix",
                band_actions: EqBandActionTranslations {
                    add: "Band hinzufügen",
                    remove: "Ausgewähltes Band entfernen",
                    reset: "Ausgewähltes Band zurücksetzen",
                },
            },
            Language::Spanish => Self {
                no_bands: "Sin bandas",
                chart_unavailable: "No se puede mostrar el gráfico",
                all_channels: "Todos los canales",
                per_channel: "Por canal",
                type_label: "Tipo",
                algorithm: "Algoritmo",
                active: "Activo",
                graph: "Gráfico",
                all: "Todos",
                per_channel_short: "Por canal",
                copy_all_to_selected: "Copiar todo → selección",
                copy_selected_to_all: "Copiar selección → todo",
                confirm_copy_all_to_selected: "Haz clic de nuevo para reemplazar este canal con los ajustes globales",
                confirm_copy_selected_to_all: "Haz clic de nuevo para reemplazar todos los canales",
                solo: "Solo",
                mute: "Silenciar",
                frequency: "Frec.",
                gain: "Ganancia",
                quality_factor: "Q",
                filters: "Filtros",
                fir_length: "Longitud FIR",
                phase: "Fase",
                minimum_phase: "Mínima",
                linear_phase: "Lineal",
                latency: "Latencia",
                auto_gain: "Ganancia auto",
                on: "Activado",
                off: "Desactivado",
                mix: "Mezcla",
                band_actions: EqBandActionTranslations {
                    add: "Añadir banda",
                    remove: "Eliminar banda seleccionada",
                    reset: "Restablecer banda seleccionada",
                },
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AppearanceTranslations {
    pub text_size: &'static str,
    pub text_size_description: &'static str,
    pub live_preview: &'static str,
    pub preview_description: &'static str,
    pub reduce_motion: &'static str,
    pub custom_theme_json: &'static str,
    pub buttons: &'static str,
    pub off: &'static str,
    pub on: &'static str,
    pub navigation_mode_description: &'static str,
    pub import: &'static str,
    pub clear: &'static str,
    pub apply: &'static str,
    pub primary_preview: &'static str,
    pub secondary_preview: &'static str,
    pub destructive_preview: &'static str,
    pub ghost_preview: &'static str,
    pub outline_preview: &'static str,
    pub primary_abbreviation: &'static str,
    pub secondary_abbreviation: &'static str,
    pub destructive_abbreviation: &'static str,
    pub ghost_abbreviation: &'static str,
    pub outline_abbreviation: &'static str,
    pub system: &'static str,
    pub interface_model: &'static str,
    pub light: &'static str,
    pub dark: &'static str,
    pub scheduled: &'static str,
}

impl AppearanceTranslations {
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                text_size: "Text size",
                text_size_description: "Scales the interface immediately and is saved with Appearance.",
                live_preview: "Live preview",
                preview_description: "Now Playing, Library, Queue, and Studio use this scale and density.",
                reduce_motion: "Reduce motion",
                custom_theme_json: "Custom theme JSON",
                buttons: "Buttons",
                off: "Off",
                on: "On",
                navigation_mode_description: "Standard shows one primary destination at a time. Expert enables the dense Library | Queue | Rack workspace.",
                import: "Import",
                clear: "Clear",
                apply: "Apply",
                primary_preview: "Primary variant preview",
                secondary_preview: "Secondary variant preview",
                destructive_preview: "Destructive variant preview",
                ghost_preview: "Ghost variant preview",
                outline_preview: "Outline variant preview",
                primary_abbreviation: "Pri",
                secondary_abbreviation: "Sec",
                destructive_abbreviation: "Del",
                ghost_abbreviation: "Gho",
                outline_abbreviation: "Out",
                system: "System",
                interface_model: "Interface model",
                light: "Light",
                dark: "Dark",
                scheduled: "Scheduled",
            },
            Language::French => Self {
                text_size: "Taille du texte",
                text_size_description: "Redimensionne immédiatement l’interface et enregistre le choix dans Apparence.",
                live_preview: "Aperçu en direct",
                preview_description: "Lecture en cours, Bibliothèque, File d’attente et Studio utilisent cette échelle et cette densité.",
                reduce_motion: "Réduire les animations",
                custom_theme_json: "JSON du thème personnalisé",
                buttons: "Boutons",
                off: "Désactivé",
                on: "Activé",
                navigation_mode_description: "Le mode Standard affiche une destination principale à la fois. Le mode Expert active l’espace dense Bibliothèque | File | Rack.",
                import: "Importer",
                clear: "Effacer",
                apply: "Appliquer",
                primary_preview: "Aperçu de la variante principale",
                secondary_preview: "Aperçu de la variante secondaire",
                destructive_preview: "Aperçu de la variante destructive",
                ghost_preview: "Aperçu de la variante fantôme",
                outline_preview: "Aperçu de la variante contour",
                primary_abbreviation: "Pri",
                secondary_abbreviation: "Sec",
                destructive_abbreviation: "Sup",
                ghost_abbreviation: "Fan",
                outline_abbreviation: "Con",
                system: "Système",
                interface_model: "Modèle d’interface",
                light: "Clair",
                dark: "Sombre",
                scheduled: "Planifié",
            },
            Language::German => Self {
                text_size: "Textgröße",
                text_size_description: "Skaliert die Oberfläche sofort und speichert die Auswahl unter Darstellung.",
                live_preview: "Live-Vorschau",
                preview_description: "Aktuelle Wiedergabe, Mediathek, Warteschlange und Studio verwenden diese Skalierung und Dichte.",
                reduce_motion: "Bewegung reduzieren",
                custom_theme_json: "Benutzerdefiniertes Theme-JSON",
                buttons: "Schaltflächen",
                off: "Aus",
                on: "Ein",
                navigation_mode_description: "Standard zeigt jeweils ein Hauptziel. Experte aktiviert den kompakten Arbeitsbereich Mediathek | Warteschlange | Rack.",
                import: "Importieren",
                clear: "Leeren",
                apply: "Anwenden",
                primary_preview: "Vorschau der primären Variante",
                secondary_preview: "Vorschau der sekundären Variante",
                destructive_preview: "Vorschau der destruktiven Variante",
                ghost_preview: "Vorschau der transparenten Variante",
                outline_preview: "Vorschau der Konturvariante",
                primary_abbreviation: "Pri",
                secondary_abbreviation: "Sek",
                destructive_abbreviation: "Lö",
                ghost_abbreviation: "Tra",
                outline_abbreviation: "Kon",
                system: "System",
                interface_model: "Interfacemodell",
                light: "Hell",
                dark: "Dunkel",
                scheduled: "Zeitplan",
            },
            Language::Spanish => Self {
                text_size: "Tamaño del texto",
                text_size_description: "Escala la interfaz inmediatamente y guarda la selección en Apariencia.",
                live_preview: "Vista previa en directo",
                preview_description: "Reproduciendo, Biblioteca, Cola y Studio usan esta escala y densidad.",
                reduce_motion: "Reducir movimiento",
                custom_theme_json: "JSON del tema personalizado",
                buttons: "Botones",
                off: "Desactivado",
                on: "Activado",
                navigation_mode_description: "Estándar muestra un destino principal cada vez. Experto activa el espacio denso Biblioteca | Cola | Rack.",
                import: "Importar",
                clear: "Borrar",
                apply: "Aplicar",
                primary_preview: "Vista previa de la variante principal",
                secondary_preview: "Vista previa de la variante secundaria",
                destructive_preview: "Vista previa de la variante destructiva",
                ghost_preview: "Vista previa de la variante fantasma",
                outline_preview: "Vista previa de la variante de contorno",
                primary_abbreviation: "Pri",
                secondary_abbreviation: "Sec",
                destructive_abbreviation: "Eli",
                ghost_abbreviation: "Fan",
                outline_abbreviation: "Con",
                system: "Sistema",
                interface_model: "Modelo de interfaz",
                light: "Claro",
                dark: "Oscuro",
                scheduled: "Programado",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SpeakerGraphTranslations {
    pub original: &'static str,
    pub total: &'static str,
    pub on_axis: &'static str,
    pub pir_unavailable: &'static str,
    pub horizontal_unavailable: &'static str,
    pub no_horizontal_curves: &'static str,
    pub vertical_unavailable: &'static str,
    pub no_vertical_curves: &'static str,
    pub search_speakers: &'static str,
    pub origin_version: &'static str,
}

impl SpeakerGraphTranslations {
    #[must_use]
    pub fn objective_help(language: Language, score: bool) -> &'static str {
        match (language, score) {
            (Language::English, false) => {
                "Correct the selected response while retaining the full speaker dataset for review."
            }
            (Language::English, true) => {
                "The preference-score objective requires the complete spinorama curves. A single response curve is not sufficient."
            }
            (Language::French, false) => {
                "Corrigez la réponse sélectionnée tout en conservant le jeu de données complet de l’enceinte pour l’examen."
            }
            (Language::French, true) => {
                "L’objectif de score de préférence nécessite les courbes spinorama complètes. Une seule courbe de réponse ne suffit pas."
            }
            (Language::German, false) => {
                "Korrigieren Sie den ausgewählten Frequenzgang und behalten Sie den vollständigen Lautsprecherdatensatz zur Prüfung bei."
            }
            (Language::German, true) => {
                "Das Präferenzscore-Ziel benötigt die vollständigen Spinorama-Kurven. Ein einzelner Frequenzgang reicht nicht aus."
            }
            (Language::Spanish, false) => {
                "Corrija la respuesta seleccionada y conserve el conjunto completo de datos del altavoz para su revisión."
            }
            (Language::Spanish, true) => {
                "El objetivo de puntuación de preferencia requiere las curvas spinorama completas. Una sola curva de respuesta no es suficiente."
            }
            (Language::Pseudo, false) => {
                "[Çöřřëçţ ţhë šëlëçţëð řëšþöñšë; řëţåïñ ţhë füll ðåţåšëţ föř řëvïëw.]"
            }
            (Language::Pseudo, true) => {
                "[Þřëfëřëñçë šçöřë řëqüïřëš çömþlëţë šþïñöřåmå çüřvëš, ñöţ å šïñglë řëšþöñšë.]"
            }
        }
    }

    #[must_use]
    pub fn directivity_review(language: Language) -> (&'static str, &'static str) {
        match language {
            Language::English => (
                "Directivity and off-axis checks",
                "Review the source responses together. Equalization changes their frequency response, not the speaker’s physical directivity.",
            ),
            Language::French => (
                "Directivité et réponses hors axe",
                "Examinez ensemble les réponses sources. L’égalisation modifie leur réponse en fréquence, pas la directivité physique de l’enceinte.",
            ),
            Language::German => (
                "Richtwirkung und außeraxiale Antworten",
                "Prüfen Sie die ursprünglichen Frequenzgänge gemeinsam. Die Entzerrung verändert deren Frequenzgang, nicht die physische Richtwirkung des Lautsprechers.",
            ),
            Language::Spanish => (
                "Directividad y respuestas fuera de eje",
                "Revise juntas las respuestas originales. La ecualización cambia su respuesta en frecuencia, no la directividad física del altavoz.",
            ),
            Language::Pseudo => (
                "[Ðïřëçţïvïţÿ åñð öff-åxïš çhëçķš]",
                "[Řëvïëw ţhë šöüřçë řëšþöñšëš ţögëţhëř. Ëqüålïžåţïöñ ðöëš ñöţ çhåñgë þhÿšïçål ðïřëçţïvïţÿ.]",
            ),
        }
    }

    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                original: "Original",
                total: "Total",
                on_axis: "On Axis",
                pir_unavailable: "PIR data not available",
                horizontal_unavailable: "Horizontal directivity data not available",
                no_horizontal_curves: "No horizontal curves found",
                vertical_unavailable: "Vertical directivity data not available",
                no_vertical_curves: "No vertical curves found",
                search_speakers: "Type to search speakers…",
                origin_version: "Origin / Version",
            },
            Language::French => Self {
                original: "Original",
                total: "Total",
                on_axis: "Dans l’axe",
                pir_unavailable: "Données PIR indisponibles",
                horizontal_unavailable: "Données de directivité horizontale indisponibles",
                no_horizontal_curves: "Aucune courbe horizontale trouvée",
                vertical_unavailable: "Données de directivité verticale indisponibles",
                no_vertical_curves: "Aucune courbe verticale trouvée",
                search_speakers: "Rechercher des enceintes…",
                origin_version: "Origine / Version",
            },
            Language::German => Self {
                original: "Original",
                total: "Gesamt",
                on_axis: "Auf Achse",
                pir_unavailable: "PIR-Daten nicht verfügbar",
                horizontal_unavailable: "Horizontale Richtwirkungsdaten nicht verfügbar",
                no_horizontal_curves: "Keine horizontalen Kurven gefunden",
                vertical_unavailable: "Vertikale Richtwirkungsdaten nicht verfügbar",
                no_vertical_curves: "Keine vertikalen Kurven gefunden",
                search_speakers: "Lautsprecher suchen…",
                origin_version: "Quelle / Version",
            },
            Language::Spanish => Self {
                original: "Original",
                total: "Total",
                on_axis: "En eje",
                pir_unavailable: "Datos PIR no disponibles",
                horizontal_unavailable: "Datos de directividad horizontal no disponibles",
                no_horizontal_curves: "No se encontraron curvas horizontales",
                vertical_unavailable: "Datos de directividad vertical no disponibles",
                no_vertical_curves: "No se encontraron curvas verticales",
                search_speakers: "Buscar altavoces…",
                origin_version: "Origen / Versión",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct HeadphoneGraphTranslations {
    pub filter_response: &'static str,
    pub sum: &'static str,
    pub deviation: &'static str,
    pub filter_vs_deviation: &'static str,
    pub error_details: &'static str,
    pub error: &'static str,
    pub original_corrected_target: &'static str,
    pub original: &'static str,
}

impl HeadphoneGraphTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                filter_response: "Filter Response",
                sum: "Sum",
                deviation: "Deviation",
                filter_vs_deviation: "Filter Response vs Deviation",
                error_details: "Error Details",
                error: "Error",
                original_corrected_target: "Original vs Corrected vs Target",
                original: "Original",
            },
            Language::French => Self {
                filter_response: "Réponse des filtres",
                sum: "Somme",
                deviation: "Écart",
                filter_vs_deviation: "Réponse des filtres et écart",
                error_details: "Détail de l’erreur",
                error: "Erreur",
                original_corrected_target: "Original, corrigé et cible",
                original: "Original",
            },
            Language::German => Self {
                filter_response: "Filterantwort",
                sum: "Summe",
                deviation: "Abweichung",
                filter_vs_deviation: "Filterantwort und Abweichung",
                error_details: "Fehlerdetails",
                error: "Fehler",
                original_corrected_target: "Original, korrigiert und Ziel",
                original: "Original",
            },
            Language::Spanish => Self {
                filter_response: "Respuesta de filtros",
                sum: "Suma",
                deviation: "Desviación",
                filter_vs_deviation: "Respuesta de filtros y desviación",
                error_details: "Detalles del error",
                error: "Error",
                original_corrected_target: "Original, corregido y objetivo",
                original: "Original",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct KeybindingTranslations {
    language: Language,
    pub keymap_preset: &'static str,
    pub comparison: &'static str,
    pub action: &'static str,
    pub default_preset: &'static str,
    pub customize: &'static str,
    pub customize_description: &'static str,
    pub edit: &'static str,
    pub custom: &'static str,
    pub capture_prompt: &'static str,
    pub cancel: &'static str,
    pub save: &'static str,
    pub overwrite: &'static str,
    pub reset_this: &'static str,
    pub reset_all: &'static str,
    pub reset_all_question: &'static str,
    pub reset_all_warning: &'static str,
    pub conflict_prefix: &'static str,
    pub not_assigned: &'static str,
}

impl KeybindingTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                language,
                keymap_preset: "Keymap Preset",
                comparison: "Keybinding Comparison",
                action: "Action",
                default_preset: "Default",
                customize: "Customize shortcuts",
                customize_description: "Choose an action, capture a key, and review conflicts before saving.",
                edit: "Edit",
                custom: "Custom",
                capture_prompt: "Press the new shortcut. Escape cancels; Tab leaves capture.",
                cancel: "Cancel",
                save: "Save shortcut",
                overwrite: "Overwrite conflict",
                reset_this: "Reset this shortcut",
                reset_all: "Reset all shortcuts…",
                reset_all_question: "Reset all custom shortcuts?",
                reset_all_warning: "This restores the selected preset for every customized action and cannot be undone.",
                conflict_prefix: "Already assigned to",
                not_assigned: "Not assigned",
            },
            Language::French => Self {
                language,
                keymap_preset: "Préréglage du clavier",
                comparison: "Comparaison des raccourcis",
                action: "Action",
                default_preset: "Par défaut",
                customize: "Personnaliser les raccourcis",
                customize_description: "Choisissez une action, saisissez une touche et vérifiez les conflits avant d’enregistrer.",
                edit: "Modifier",
                custom: "Personnalisé",
                capture_prompt: "Appuyez sur le nouveau raccourci. Échap annule ; Tab quitte la saisie.",
                cancel: "Annuler",
                save: "Enregistrer le raccourci",
                overwrite: "Remplacer le conflit",
                reset_this: "Réinitialiser ce raccourci",
                reset_all: "Réinitialiser tous les raccourcis…",
                reset_all_question: "Réinitialiser tous les raccourcis personnalisés ?",
                reset_all_warning: "Le préréglage sélectionné sera restauré pour chaque action personnalisée. Cette opération est irréversible.",
                conflict_prefix: "Déjà attribué à",
                not_assigned: "Non attribué",
            },
            Language::German => Self {
                language,
                keymap_preset: "Tastenbelegungs-Preset",
                comparison: "Vergleich der Tastenbelegungen",
                action: "Aktion",
                default_preset: "Standard",
                customize: "Tastenkürzel anpassen",
                customize_description: "Aktion wählen, Taste erfassen und Konflikte vor dem Speichern prüfen.",
                edit: "Bearbeiten",
                custom: "Benutzerdefiniert",
                capture_prompt: "Neues Tastenkürzel drücken. Escape bricht ab; Tab verlässt die Erfassung.",
                cancel: "Abbrechen",
                save: "Tastenkürzel speichern",
                overwrite: "Konflikt überschreiben",
                reset_this: "Dieses Tastenkürzel zurücksetzen",
                reset_all: "Alle Tastenkürzel zurücksetzen…",
                reset_all_question: "Alle benutzerdefinierten Tastenkürzel zurücksetzen?",
                reset_all_warning: "Dadurch wird für jede angepasste Aktion das gewählte Preset wiederhergestellt. Dies kann nicht rückgängig gemacht werden.",
                conflict_prefix: "Bereits zugewiesen zu",
                not_assigned: "Nicht zugewiesen",
            },
            Language::Spanish => Self {
                language,
                keymap_preset: "Preajuste de teclas",
                comparison: "Comparación de atajos",
                action: "Acción",
                default_preset: "Predeterminado",
                customize: "Personalizar atajos",
                customize_description: "Elija una acción, capture una tecla y revise los conflictos antes de guardar.",
                edit: "Editar",
                custom: "Personalizado",
                capture_prompt: "Pulse el nuevo atajo. Escape cancela; Tab sale de la captura.",
                cancel: "Cancelar",
                save: "Guardar atajo",
                overwrite: "Sobrescribir conflicto",
                reset_this: "Restablecer este atajo",
                reset_all: "Restablecer todos los atajos…",
                reset_all_question: "¿Restablecer todos los atajos personalizados?",
                reset_all_warning: "Se restaurará el preajuste elegido para cada acción personalizada. Esta acción no se puede deshacer.",
                conflict_prefix: "Ya está asignado a",
                not_assigned: "Sin asignar",
            },
        }
    }

    #[must_use]
    pub fn category_name(
        self,
        category: crate::app::keybindings::KeybindingCategory,
    ) -> &'static str {
        use crate::app::keybindings::KeybindingCategory;

        match (self.language, category) {
            (Language::Pseudo, category) => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).category_name(category),
            ),
            (Language::English, KeybindingCategory::Playback) => "Playback",
            (
                Language::English | Language::French | Language::German,
                KeybindingCategory::Navigation,
            ) => "Navigation",
            (Language::English, KeybindingCategory::ScreenSwitch) => "Screen Switching",
            (Language::English, KeybindingCategory::Library) => "Library",
            (Language::English, KeybindingCategory::Queue) => "Queue",
            (Language::English | Language::German, KeybindingCategory::Plugins) => "Plugins",
            (Language::English, KeybindingCategory::ListeningTests) => "Listening Tests",
            (Language::English, KeybindingCategory::LevelMeters) => "Level Meters",
            (Language::English | Language::German, KeybindingCategory::System) => "System",
            (Language::French, KeybindingCategory::Playback) => "Lecture",
            (Language::French, KeybindingCategory::ScreenSwitch) => "Changement d’écran",
            (Language::French, KeybindingCategory::Library) => "Bibliothèque",
            (Language::French, KeybindingCategory::Queue) => "File d’attente",
            (Language::French, KeybindingCategory::Plugins) => "Modules",
            (Language::French, KeybindingCategory::ListeningTests) => "Tests d’écoute",
            (Language::French, KeybindingCategory::LevelMeters) => "Indicateurs de niveau",
            (Language::French, KeybindingCategory::System) => "Système",
            (Language::German, KeybindingCategory::Playback) => "Wiedergabe",
            (Language::German, KeybindingCategory::ScreenSwitch) => "Bildschirmwechsel",
            (Language::German, KeybindingCategory::Library) => "Mediathek",
            (Language::German, KeybindingCategory::Queue) => "Warteschlange",
            (Language::German, KeybindingCategory::ListeningTests) => "Hörtests",
            (Language::German, KeybindingCategory::LevelMeters) => "Pegelanzeigen",
            (Language::Spanish, KeybindingCategory::Playback) => "Reproducción",
            (Language::Spanish, KeybindingCategory::Navigation) => "Navegación",
            (Language::Spanish, KeybindingCategory::ScreenSwitch) => "Cambio de pantalla",
            (Language::Spanish, KeybindingCategory::Library) => "Biblioteca",
            (Language::Spanish, KeybindingCategory::Queue) => "Cola",
            (Language::Spanish, KeybindingCategory::Plugins) => "Complementos",
            (Language::Spanish, KeybindingCategory::ListeningTests) => "Pruebas de escucha",
            (Language::Spanish, KeybindingCategory::LevelMeters) => "Medidores de nivel",
            (Language::Spanish, KeybindingCategory::System) => "Sistema",
        }
    }

    #[must_use]
    pub fn preset_description(self, preset: crate::app::keybindings::KeymapPreset) -> &'static str {
        use crate::app::keybindings::KeymapPreset;

        match (self.language, preset) {
            (Language::Pseudo, preset) => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).preset_description(preset),
            ),
            (Language::English, KeymapPreset::Default) => {
                "Default shortcuts optimized for the audio player"
            }
            (Language::English, KeymapPreset::Vim) => "Vim-style navigation",
            (Language::English, KeymapPreset::Emacs) => "Emacs-style navigation",
            (Language::English, KeymapPreset::VSCode) => "VSCode-style shortcuts",
            (Language::French, KeymapPreset::Default) => {
                "Raccourcis par défaut optimisés pour le lecteur audio"
            }
            (Language::French, KeymapPreset::Vim) => "Navigation de style Vim",
            (Language::French, KeymapPreset::Emacs) => "Navigation de style Emacs",
            (Language::French, KeymapPreset::VSCode) => "Raccourcis de style VSCode",
            (Language::German, KeymapPreset::Default) => {
                "Für den Audioplayer optimierte Standardbelegung"
            }
            (Language::German, KeymapPreset::Vim) => "Navigation im Vim-Stil",
            (Language::German, KeymapPreset::Emacs) => "Navigation im Emacs-Stil",
            (Language::German, KeymapPreset::VSCode) => "Tastenkürzel im VSCode-Stil",
            (Language::Spanish, KeymapPreset::Default) => {
                "Atajos predeterminados optimizados para el reproductor"
            }
            (Language::Spanish, KeymapPreset::Vim) => "Navegación al estilo Vim",
            (Language::Spanish, KeymapPreset::Emacs) => "Navegación al estilo Emacs",
            (Language::Spanish, KeymapPreset::VSCode) => "Atajos al estilo VSCode",
        }
    }

    #[must_use]
    pub fn preset_name(self, preset: crate::app::keybindings::KeymapPreset) -> &'static str {
        use crate::app::keybindings::KeymapPreset;

        match preset {
            KeymapPreset::Default => self.default_preset,
            KeymapPreset::Vim => "Vim",
            KeymapPreset::Emacs => "Emacs",
            KeymapPreset::VSCode => "VSCode",
        }
    }

    #[must_use]
    /// Returns the localized keybinding action description.
    ///
    /// # Panics
    /// Panics if the selected non-English locale has no description for the requested action.
    pub fn action_description(self, action: &'static str) -> &'static str {
        let translations = match self.language {
            Language::Pseudo => return pseudo_static(action),
            Language::English => return action,
            Language::French => FRENCH_KEYBINDING_ACTIONS,
            Language::German => GERMAN_KEYBINDING_ACTIONS,
            Language::Spanish => SPANISH_KEYBINDING_ACTIONS,
        };

        translations
            .iter()
            .find_map(|(source, translation)| (*source == action).then_some(*translation))
            .unwrap_or_else(|| panic!("missing localized keybinding action: {action}"))
    }
}

const FRENCH_KEYBINDING_ACTIONS: &[(&str, &str)] = &[
    ("Add album to queue", "Ajouter l’album à la file"),
    ("Open album details", "Ouvrir les détails de l’album"),
    (
        "Add library directory",
        "Ajouter un dossier à la bibliothèque",
    ),
    ("Add plugins", "Ajouter des modules"),
    ("Add selected plugin", "Ajouter le module sélectionné"),
    ("Add to queue", "Ajouter à la file"),
    (
        "Arm source / connect to selected node",
        "Armer la source ou connecter le nœud sélectionné",
    ),
    ("Back to Studio", "Retour au Studio"),
    ("Back to settings", "Retour aux paramètres"),
    ("Cancel/close", "Annuler ou fermer"),
    (
        "Capture current chain as path A or B",
        "Capturer la chaîne actuelle comme chemin A ou B",
    ),
    (
        "Switch A/B comparison path",
        "Basculer le chemin de comparaison A/B",
    ),
    (
        "Switch EQ trainer or blind comparison",
        "Basculer entre l’entraînement EQ et la comparaison aveugle",
    ),
    (
        "Start or restart the EQ training session",
        "Démarrer ou recommencer la session d’entraînement EQ",
    ),
    (
        "Play original or filtered EQ cue",
        "Lire le signal EQ original ou filtré",
    ),
    (
        "Select the previous or next EQ band",
        "Sélectionner la bande EQ précédente ou suivante",
    ),
    (
        "Submit the answer or advance to the next trial",
        "Valider la réponse ou passer à l’essai suivant",
    ),
    (
        "Choose the plugin added by A",
        "Choisir le module ajouté avec A",
    ),
    ("Clear entire queue", "Vider toute la file"),
    ("Clear mutes/solos", "Effacer les modes muet et solo"),
    ("Command palette", "Palette de commandes"),
    (
        "Collapse/expand artists in tree view",
        "Réduire ou développer les artistes dans l’arborescence",
    ),
    (
        "Commit the first/A or second/B answer",
        "Valider la réponse premier/A ou second/B",
    ),
    ("Cycle channel filter", "Changer le filtre de canaux"),
    ("Cycle language", "Changer de langue"),
    ("Cycle sort order", "Changer l’ordre de tri"),
    ("Cycle theme", "Changer de thème"),
    ("Decrease font size", "Réduire la taille de police"),
    ("Delete plugin", "Supprimer le module"),
    ("Devices", "Périphériques"),
    ("Directory Manager", "Gestionnaire de dossiers"),
    (
        "Disconnect selected node",
        "Déconnecter le nœud sélectionné",
    ),
    ("Ear Training", "Entraînement auditif"),
    ("Edit plugin", "Modifier le module"),
    ("Edit selected EQ", "Modifier l’égaliseur sélectionné"),
    ("Edit selected plugin", "Modifier le module sélectionné"),
    ("Expand/collapse", "Développer ou réduire"),
    (
        "Expand/collapse album tracks",
        "Développer ou réduire les pistes de l’album",
    ),
    (
        "Filter: All/Mono/Stereo/Multi/Mixed",
        "Filtrer : Tous/Mono/Stéréo/Multi/Mixte",
    ),
    ("First/last page", "Première ou dernière page"),
    ("Go to queue screen", "Ouvrir l’écran de la file"),
    ("Increase font size", "Augmenter la taille de police"),
    ("Jump by page", "Avancer par page"),
    ("Library", "Bibliothèque"),
    (
        "Move between stream fields",
        "Passer d’un champ de flux à l’autre",
    ),
    ("Move plugin down", "Descendre le module"),
    ("Move plugin up", "Monter le module"),
    ("Move selected node", "Déplacer le nœud sélectionné"),
    ("Move through queue", "Parcourir la file"),
    ("Move up/down", "Monter ou descendre"),
    (
        "Navigate albums/artists",
        "Parcourir les albums et les artistes",
    ),
    ("Navigate between steps", "Parcourir les étapes"),
    ("Navigate playlists", "Parcourir les listes de lecture"),
    ("Navigate queue items", "Parcourir les éléments de la file"),
    ("Next track", "Piste suivante"),
    (
        "Next/prev meter group",
        "Groupe d’indicateurs suivant ou précédent",
    ),
    ("Open playlist", "Ouvrir la liste de lecture"),
    (
        "Open selected studio tool",
        "Ouvrir l’outil Studio sélectionné",
    ),
    ("Page up/down", "Page précédente ou suivante"),
    (
        "Play available trial cues",
        "Lire les extraits d’essai disponibles",
    ),
    (
        "Toggle optional confidence and notes",
        "Afficher ou masquer la confiance et les notes facultatives",
    ),
    (
        "Toggle trial details",
        "Afficher ou masquer les détails des essais",
    ),
    (
        "Play selected album from start",
        "Lire l’album sélectionné depuis le début",
    ),
    ("Play stream", "Lire le flux"),
    ("Play/Pause", "Lecture/Pause"),
    (
        "Play/Pause synchronized transport",
        "Lecture/Pause du transport synchronisé",
    ),
    ("Plugins", "Modules"),
    ("Previous track", "Piste précédente"),
    ("Previous/next page", "Page précédente ou suivante"),
    (
        "Prepare deterministic level and latency matching",
        "Préparer l’alignement déterministe du niveau et de la latence",
    ),
    (
        "Proceed to next step or finish",
        "Passer à l’étape suivante ou terminer",
    ),
    ("Queue", "File d’attente"),
    ("Quick add plugins", "Ajouter rapidement des modules"),
    ("Quit", "Quitter"),
    ("Remove from queue", "Retirer de la file"),
    ("Remove item", "Supprimer l’élément"),
    ("Remove playlist", "Supprimer la liste de lecture"),
    ("Remove selected plugin", "Supprimer le module sélectionné"),
    ("Reset font size", "Réinitialiser la taille de police"),
    ("Save/Load preset", "Sauvegarder ou charger un préréglage"),
    ("Screen guide", "Guide de l’écran"),
    ("Search", "Rechercher"),
    ("Scan library", "Analyser la bibliothèque"),
    ("Search albums", "Rechercher des albums"),
    ("Select connection port", "Choisir le port de connexion"),
    ("Select next", "Sélectionner le suivant"),
    (
        "Select next / previous node",
        "Sélectionner le nœud suivant ou précédent",
    ),
    (
        "Select next / previous plugin",
        "Sélectionner le module suivant ou précédent",
    ),
    ("Select previous", "Sélectionner le précédent"),
    (
        "Set filter (All/Mono/Stereo/Multi/Mixed)",
        "Définir le filtre (Tous/Mono/Stéréo/Multi/Mixte)",
    ),
    (
        "Set sort (Artist/Album/Title/Year)",
        "Définir le tri (Artiste/Album/Titre/Année)",
    ),
    ("Settings", "Paramètres"),
    ("Show help", "Afficher l’aide"),
    ("Show keyboard shortcuts", "Afficher les raccourcis clavier"),
    (
        "Sort by Artist/Album/Title/Year",
        "Trier par Artiste/Album/Titre/Année",
    ),
    (
        "Start blind A/B or ABX trial",
        "Démarrer un essai aveugle A/B ou ABX",
    ),
    ("Toggle dim", "Activer ou désactiver l’atténuation"),
    ("Toggle mute", "Activer ou désactiver le mode muet"),
    ("Toggle on/off", "Activer ou désactiver"),
    (
        "Toggle selected plugin bypass",
        "Contourner ou réactiver le module sélectionné",
    ),
    ("Toggle solo", "Activer ou désactiver le solo"),
    (
        "Toggle tree view / flat view",
        "Basculer entre arborescence et liste",
    ),
    (
        "Toggle tree/list view",
        "Basculer entre arborescence et liste",
    ),
    ("Volume down", "Baisser le volume"),
    ("Volume up", "Augmenter le volume"),
];

const GERMAN_KEYBINDING_ACTIONS: &[(&str, &str)] = &[
    ("Add album to queue", "Album zur Warteschlange hinzufügen"),
    ("Open album details", "Albumdetails öffnen"),
    ("Add library directory", "Mediathekordner hinzufügen"),
    ("Add plugins", "Plugins hinzufügen"),
    ("Add selected plugin", "Ausgewähltes Plugin hinzufügen"),
    ("Add to queue", "Zur Warteschlange hinzufügen"),
    (
        "Arm source / connect to selected node",
        "Quelle vormerken oder mit ausgewähltem Knoten verbinden",
    ),
    ("Back to Studio", "Zurück zum Studio"),
    ("Back to settings", "Zurück zu den Einstellungen"),
    ("Cancel/close", "Abbrechen oder schließen"),
    (
        "Capture current chain as path A or B",
        "Aktuelle Kette als Pfad A oder B übernehmen",
    ),
    ("Switch A/B comparison path", "A/B-Vergleichspfad wechseln"),
    (
        "Switch EQ trainer or blind comparison",
        "Zwischen EQ-Training und Blindvergleich wechseln",
    ),
    (
        "Start or restart the EQ training session",
        "EQ-Trainingssitzung starten oder neu starten",
    ),
    (
        "Play original or filtered EQ cue",
        "Originales oder gefiltertes EQ-Signal abspielen",
    ),
    (
        "Select the previous or next EQ band",
        "Vorheriges oder nächstes EQ-Band auswählen",
    ),
    (
        "Submit the answer or advance to the next trial",
        "Antwort bestätigen oder zum nächsten Versuch wechseln",
    ),
    (
        "Choose the plugin added by A",
        "Mit A hinzuzufügendes Plugin wählen",
    ),
    ("Clear entire queue", "Gesamte Warteschlange leeren"),
    ("Clear mutes/solos", "Stumm- und Soloschaltungen aufheben"),
    ("Command palette", "Befehlspalette"),
    (
        "Collapse/expand artists in tree view",
        "Interpreten in der Baumansicht ein- oder ausklappen",
    ),
    (
        "Commit the first/A or second/B answer",
        "Antwort Erstes/A oder Zweites/B bestätigen",
    ),
    ("Cycle channel filter", "Kanalfilter wechseln"),
    ("Cycle language", "Sprache wechseln"),
    ("Cycle sort order", "Sortierung wechseln"),
    ("Cycle theme", "Theme wechseln"),
    ("Decrease font size", "Schrift verkleinern"),
    ("Delete plugin", "Plugin löschen"),
    ("Devices", "Geräte"),
    ("Directory Manager", "Ordnerverwaltung"),
    ("Disconnect selected node", "Ausgewählten Knoten trennen"),
    ("Ear Training", "Gehörbildung"),
    ("Edit plugin", "Plugin bearbeiten"),
    ("Edit selected EQ", "Ausgewählten EQ bearbeiten"),
    ("Edit selected plugin", "Ausgewähltes Plugin bearbeiten"),
    ("Expand/collapse", "Ein- oder ausklappen"),
    (
        "Expand/collapse album tracks",
        "Albumtitel ein- oder ausklappen",
    ),
    (
        "Filter: All/Mono/Stereo/Multi/Mixed",
        "Filtern: Alle/Mono/Stereo/Mehrkanal/Gemischt",
    ),
    ("First/last page", "Erste oder letzte Seite"),
    ("Go to queue screen", "Warteschlange öffnen"),
    ("Increase font size", "Schrift vergrößern"),
    ("Jump by page", "Seitenweise springen"),
    ("Library", "Mediathek"),
    (
        "Move between stream fields",
        "Zwischen Stream-Feldern wechseln",
    ),
    ("Move plugin down", "Plugin nach unten verschieben"),
    ("Move plugin up", "Plugin nach oben verschieben"),
    ("Move selected node", "Ausgewählten Knoten verschieben"),
    ("Move through queue", "Warteschlange durchlaufen"),
    ("Move up/down", "Nach oben oder unten verschieben"),
    (
        "Navigate albums/artists",
        "Alben und Interpreten durchsuchen",
    ),
    ("Navigate between steps", "Zwischen Schritten wechseln"),
    ("Navigate playlists", "Wiedergabelisten durchsuchen"),
    ("Navigate queue items", "Warteschlangenelemente durchsuchen"),
    ("Next track", "Nächster Titel"),
    (
        "Next/prev meter group",
        "Nächste oder vorherige Pegelgruppe",
    ),
    ("Open playlist", "Wiedergabeliste öffnen"),
    (
        "Open selected studio tool",
        "Ausgewähltes Studio-Werkzeug öffnen",
    ),
    ("Page up/down", "Seite vor oder zurück"),
    (
        "Play available trial cues",
        "Verfügbare Testsignale abspielen",
    ),
    (
        "Toggle optional confidence and notes",
        "Optionale Sicherheit und Notizen ein-/ausblenden",
    ),
    ("Toggle trial details", "Versuchsdetails ein-/ausblenden"),
    (
        "Play selected album from start",
        "Ausgewähltes Album von Anfang an abspielen",
    ),
    ("Play stream", "Stream abspielen"),
    ("Play/Pause", "Wiedergabe/Pause"),
    (
        "Play/Pause synchronized transport",
        "Synchronisierten Transport starten oder pausieren",
    ),
    ("Plugins", "Plugins"),
    ("Previous track", "Vorheriger Titel"),
    ("Previous/next page", "Vorherige oder nächste Seite"),
    (
        "Prepare deterministic level and latency matching",
        "Deterministischen Pegel- und Latenzabgleich vorbereiten",
    ),
    (
        "Proceed to next step or finish",
        "Zum nächsten Schritt wechseln oder abschließen",
    ),
    ("Queue", "Warteschlange"),
    ("Quick add plugins", "Plugins schnell hinzufügen"),
    ("Quit", "Beenden"),
    ("Remove from queue", "Aus Warteschlange entfernen"),
    ("Remove item", "Element entfernen"),
    ("Remove playlist", "Wiedergabeliste entfernen"),
    ("Remove selected plugin", "Ausgewähltes Plugin entfernen"),
    ("Reset font size", "Schriftgröße zurücksetzen"),
    ("Save/Load preset", "Preset speichern oder laden"),
    ("Screen guide", "Bildschirmhilfe"),
    ("Search", "Suchen"),
    ("Scan library", "Mediathek scannen"),
    ("Search albums", "Alben suchen"),
    ("Select connection port", "Verbindungsport auswählen"),
    ("Select next", "Nächstes auswählen"),
    (
        "Select next / previous node",
        "Nächsten oder vorherigen Knoten auswählen",
    ),
    (
        "Select next / previous plugin",
        "Nächstes oder vorheriges Plugin auswählen",
    ),
    ("Select previous", "Vorheriges auswählen"),
    (
        "Set filter (All/Mono/Stereo/Multi/Mixed)",
        "Filter setzen (Alle/Mono/Stereo/Mehrkanal/Gemischt)",
    ),
    (
        "Set sort (Artist/Album/Title/Year)",
        "Sortierung setzen (Interpret/Album/Titel/Jahr)",
    ),
    ("Settings", "Einstellungen"),
    ("Show help", "Hilfe anzeigen"),
    ("Show keyboard shortcuts", "Tastenkürzel anzeigen"),
    (
        "Sort by Artist/Album/Title/Year",
        "Nach Interpret/Album/Titel/Jahr sortieren",
    ),
    (
        "Start blind A/B or ABX trial",
        "Blinden A/B- oder ABX-Versuch starten",
    ),
    ("Toggle dim", "Absenkung umschalten"),
    ("Toggle mute", "Stummschaltung umschalten"),
    ("Toggle on/off", "Ein- oder ausschalten"),
    (
        "Toggle selected plugin bypass",
        "Bypass des ausgewählten Plugins umschalten",
    ),
    ("Toggle solo", "Solo umschalten"),
    (
        "Toggle tree view / flat view",
        "Zwischen Baum- und Listenansicht wechseln",
    ),
    (
        "Toggle tree/list view",
        "Zwischen Baum- und Listenansicht wechseln",
    ),
    ("Volume down", "Leiser"),
    ("Volume up", "Lauter"),
];

const SPANISH_KEYBINDING_ACTIONS: &[(&str, &str)] = &[
    ("Add album to queue", "Añadir el álbum a la cola"),
    ("Open album details", "Abrir los detalles del álbum"),
    (
        "Add library directory",
        "Añadir una carpeta a la biblioteca",
    ),
    ("Add plugins", "Añadir complementos"),
    ("Add selected plugin", "Añadir el complemento seleccionado"),
    ("Add to queue", "Añadir a la cola"),
    (
        "Arm source / connect to selected node",
        "Preparar el origen o conectarlo al nodo seleccionado",
    ),
    ("Back to Studio", "Volver a Estudio"),
    ("Back to settings", "Volver a Ajustes"),
    ("Cancel/close", "Cancelar o cerrar"),
    (
        "Capture current chain as path A or B",
        "Capturar la cadena actual como ruta A o B",
    ),
    (
        "Switch A/B comparison path",
        "Cambiar la ruta de comparación A/B",
    ),
    (
        "Switch EQ trainer or blind comparison",
        "Cambiar entre el entrenador EQ y la comparación a ciegas",
    ),
    (
        "Start or restart the EQ training session",
        "Iniciar o reiniciar la sesión de entrenamiento EQ",
    ),
    (
        "Play original or filtered EQ cue",
        "Reproducir la señal EQ original o filtrada",
    ),
    (
        "Select the previous or next EQ band",
        "Seleccionar la banda EQ anterior o siguiente",
    ),
    (
        "Submit the answer or advance to the next trial",
        "Enviar la respuesta o avanzar a la prueba siguiente",
    ),
    (
        "Choose the plugin added by A",
        "Elegir el complemento que se añadirá con A",
    ),
    ("Clear entire queue", "Vaciar toda la cola"),
    ("Clear mutes/solos", "Desactivar silencios y solos"),
    ("Command palette", "Paleta de comandos"),
    (
        "Collapse/expand artists in tree view",
        "Contraer o expandir artistas en la vista de árbol",
    ),
    (
        "Commit the first/A or second/B answer",
        "Confirmar la respuesta primero/A o segundo/B",
    ),
    ("Cycle channel filter", "Cambiar el filtro de canales"),
    ("Cycle language", "Cambiar el idioma"),
    ("Cycle sort order", "Cambiar el orden"),
    ("Cycle theme", "Cambiar el tema"),
    ("Decrease font size", "Reducir la fuente"),
    ("Delete plugin", "Eliminar complemento"),
    ("Devices", "Dispositivos"),
    ("Directory Manager", "Gestor de carpetas"),
    (
        "Disconnect selected node",
        "Desconectar el nodo seleccionado",
    ),
    ("Ear Training", "Entrenamiento auditivo"),
    ("Edit plugin", "Editar complemento"),
    ("Edit selected EQ", "Editar el ecualizador seleccionado"),
    ("Edit selected plugin", "Editar el complemento seleccionado"),
    ("Expand/collapse", "Expandir o contraer"),
    (
        "Expand/collapse album tracks",
        "Expandir o contraer las pistas del álbum",
    ),
    (
        "Filter: All/Mono/Stereo/Multi/Mixed",
        "Filtrar: Todo/Mono/Estéreo/Multicanal/Mixto",
    ),
    ("First/last page", "Primera o última página"),
    ("Go to queue screen", "Abrir la pantalla de cola"),
    ("Increase font size", "Aumentar la fuente"),
    ("Jump by page", "Saltar por páginas"),
    ("Library", "Biblioteca"),
    (
        "Move between stream fields",
        "Moverse entre campos del flujo",
    ),
    ("Move plugin down", "Bajar el complemento"),
    ("Move plugin up", "Subir el complemento"),
    ("Move selected node", "Mover el nodo seleccionado"),
    ("Move through queue", "Recorrer la cola"),
    ("Move up/down", "Mover arriba o abajo"),
    ("Navigate albums/artists", "Recorrer álbumes y artistas"),
    ("Navigate between steps", "Recorrer los pasos"),
    ("Navigate playlists", "Recorrer las listas"),
    ("Navigate queue items", "Recorrer los elementos de la cola"),
    ("Next track", "Pista siguiente"),
    (
        "Next/prev meter group",
        "Grupo de medidores siguiente o anterior",
    ),
    ("Open playlist", "Abrir lista"),
    (
        "Open selected studio tool",
        "Abrir la herramienta de Estudio seleccionada",
    ),
    ("Page up/down", "Página anterior o siguiente"),
    (
        "Play available trial cues",
        "Reproducir las señales de prueba disponibles",
    ),
    (
        "Toggle optional confidence and notes",
        "Mostrar u ocultar confianza y notas opcionales",
    ),
    (
        "Toggle trial details",
        "Mostrar u ocultar detalles de las pruebas",
    ),
    (
        "Play selected album from start",
        "Reproducir el álbum seleccionado desde el principio",
    ),
    ("Play stream", "Reproducir flujo"),
    ("Play/Pause", "Reproducir/Pausar"),
    (
        "Play/Pause synchronized transport",
        "Reproducir o pausar el transporte sincronizado",
    ),
    ("Plugins", "Complementos"),
    ("Previous track", "Pista anterior"),
    ("Previous/next page", "Página anterior o siguiente"),
    (
        "Prepare deterministic level and latency matching",
        "Preparar la igualación determinista de nivel y latencia",
    ),
    (
        "Proceed to next step or finish",
        "Ir al paso siguiente o finalizar",
    ),
    ("Queue", "Cola"),
    ("Quick add plugins", "Añadir complementos rápidamente"),
    ("Quit", "Salir"),
    ("Remove from queue", "Quitar de la cola"),
    ("Remove item", "Quitar elemento"),
    ("Remove playlist", "Quitar lista"),
    (
        "Remove selected plugin",
        "Quitar el complemento seleccionado",
    ),
    ("Reset font size", "Restablecer la fuente"),
    ("Save/Load preset", "Guardar o cargar un preajuste"),
    ("Screen guide", "Guía de la pantalla"),
    ("Search", "Buscar"),
    ("Scan library", "Analizar la biblioteca"),
    ("Search albums", "Buscar álbumes"),
    ("Select connection port", "Seleccionar puerto de conexión"),
    ("Select next", "Seleccionar siguiente"),
    (
        "Select next / previous node",
        "Seleccionar el nodo siguiente o anterior",
    ),
    (
        "Select next / previous plugin",
        "Seleccionar el complemento siguiente o anterior",
    ),
    ("Select previous", "Seleccionar anterior"),
    (
        "Set filter (All/Mono/Stereo/Multi/Mixed)",
        "Definir filtro (Todo/Mono/Estéreo/Multicanal/Mixto)",
    ),
    (
        "Set sort (Artist/Album/Title/Year)",
        "Definir orden (Artista/Álbum/Título/Año)",
    ),
    ("Settings", "Ajustes"),
    ("Show help", "Mostrar ayuda"),
    ("Show keyboard shortcuts", "Mostrar atajos de teclado"),
    (
        "Sort by Artist/Album/Title/Year",
        "Ordenar por Artista/Álbum/Título/Año",
    ),
    (
        "Start blind A/B or ABX trial",
        "Iniciar una prueba ciega A/B o ABX",
    ),
    ("Toggle dim", "Activar o desactivar atenuación"),
    ("Toggle mute", "Activar o desactivar silencio"),
    ("Toggle on/off", "Activar o desactivar"),
    (
        "Toggle selected plugin bypass",
        "Omitir o reactivar el complemento seleccionado",
    ),
    ("Toggle solo", "Activar o desactivar solo"),
    (
        "Toggle tree view / flat view",
        "Alternar entre vista de árbol y lista",
    ),
    (
        "Toggle tree/list view",
        "Alternar entre vista de árbol y lista",
    ),
    ("Volume down", "Bajar volumen"),
    ("Volume up", "Subir volumen"),
];

#[derive(Debug, Clone, Copy)]
pub struct SidebarTranslations {
    pub expand: &'static str,
    pub collapse: &'static str,
    pub tools: &'static str,
    pub learning: &'static str,
    pub studio_graph: &'static str,
}

impl SidebarTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                expand: "Expand sidebar",
                collapse: "Collapse sidebar",
                tools: "Tools",
                learning: "Learning",
                studio_graph: "Studio Graph",
            },
            Language::French => Self {
                expand: "Développer la barre latérale",
                collapse: "Réduire la barre latérale",
                tools: "Outils",
                learning: "Apprentissage",
                studio_graph: "Graphe du studio",
            },
            Language::German => Self {
                expand: "Seitenleiste erweitern",
                collapse: "Seitenleiste einklappen",
                tools: "Werkzeuge",
                learning: "Lernen",
                studio_graph: "Studio-Graph",
            },
            Language::Spanish => Self {
                expand: "Expandir la barra lateral",
                collapse: "Contraer la barra lateral",
                tools: "Herramientas",
                learning: "Aprendizaje",
                studio_graph: "Grafo del estudio",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FooterTranslations {
    pub hal_input_active: &'static str,
    pub processing_system_audio: &'static str,
    pub hide: &'static str,
    pub previous_track: &'static str,
    pub seek_back_30s: &'static str,
    pub play: &'static str,
    pub pause: &'static str,
    pub seek_forward_30s: &'static str,
    pub next_track: &'static str,
    pub shuffle: &'static str,
    pub repeat: &'static str,
    pub volume: &'static str,
    pub volume_adjust_hint: &'static str,
    pub mute: &'static str,
    pub unmute: &'static str,
    pub seek_unavailable: &'static str,
}

impl FooterTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                hal_input_active: "HAL Input Active",
                processing_system_audio: "Processing system audio",
                hide: "Hide",
                previous_track: "Previous track",
                seek_back_30s: "Seek back 30 seconds",
                play: "Play",
                pause: "Pause",
                seek_forward_30s: "Seek forward 30 seconds",
                next_track: "Next track",
                shuffle: "Shuffle",
                repeat: "Repeat",
                volume: "Volume",
                volume_adjust_hint: "Use arrow keys or scroll to adjust volume",
                mute: "Mute",
                unmute: "Unmute",
                seek_unavailable: "Seeking is unavailable for live or unknown-duration audio",
            },
            Language::French => Self {
                hal_input_active: "Entrée HAL active",
                processing_system_audio: "Traitement de l’audio système",
                hide: "Masquer",
                previous_track: "Piste précédente",
                seek_back_30s: "Reculer de 30 secondes",
                play: "Lecture",
                pause: "Pause",
                seek_forward_30s: "Avancer de 30 secondes",
                next_track: "Piste suivante",
                shuffle: "Lecture aléatoire",
                repeat: "Répéter",
                volume: "Volume",
                volume_adjust_hint: "Utilisez les flèches ou la molette pour régler le volume",
                mute: "Couper le son",
                unmute: "Rétablir le son",
                seek_unavailable: "La recherche est indisponible pour l’audio en direct ou de durée inconnue",
            },
            Language::German => Self {
                hal_input_active: "HAL-Eingang aktiv",
                processing_system_audio: "Systemaudio wird verarbeitet",
                hide: "Ausblenden",
                previous_track: "Vorheriger Titel",
                seek_back_30s: "30 Sekunden zurück",
                play: "Wiedergabe",
                pause: "Pause",
                seek_forward_30s: "30 Sekunden vor",
                next_track: "Nächster Titel",
                shuffle: "Zufallswiedergabe",
                repeat: "Wiederholen",
                volume: "Lautstärke",
                volume_adjust_hint: "Lautstärke mit den Pfeiltasten oder dem Mausrad ändern",
                mute: "Stummschalten",
                unmute: "Stummschaltung aufheben",
                seek_unavailable: "Spulen ist bei Live-Audio oder unbekannter Dauer nicht verfügbar",
            },
            Language::Spanish => Self {
                hal_input_active: "Entrada HAL activa",
                processing_system_audio: "Procesando el audio del sistema",
                shuffle: "Aleatorio",
                repeat: "Repetir",
                hide: "Ocultar",
                previous_track: "Pista anterior",
                seek_back_30s: "Retroceder 30 segundos",
                play: "Reproducir",
                pause: "Pausa",
                seek_forward_30s: "Avanzar 30 segundos",
                next_track: "Pista siguiente",
                volume: "Volumen",
                volume_adjust_hint: "Use las flechas o la rueda para ajustar el volumen",
                mute: "Silenciar",
                unmute: "Activar sonido",
                seek_unavailable: "La búsqueda no está disponible para audio en directo o de duración desconocida",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AudioDeviceTranslations {
    pub audio_source: &'static str,
    pub file_player: &'static str,
    pub hal_device: &'static str,
    pub hal_configuration: &'static str,
    pub sample_rate: &'static str,
    pub channels: &'static str,
    pub buffer_size: &'static str,
    pub wireless_devices: &'static str,
}

impl AudioDeviceTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                audio_source: "Audio Source",
                file_player: "File Player",
                hal_device: "Systemwide input",
                hal_configuration: "Systemwide input format",
                sample_rate: "Sample Rate",
                channels: "Channels",
                buffer_size: "Buffer Size",
                wireless_devices: "AirPlay and Bluetooth",
            },
            Language::French => Self {
                audio_source: "Source audio",
                file_player: "Lecteur de fichiers",
                hal_device: "Entrée audio système",
                hal_configuration: "Format de l’entrée audio système",
                sample_rate: "Fréquence d’échantillonnage",
                channels: "Canaux",
                buffer_size: "Taille du tampon",
                wireless_devices: "AirPlay et Bluetooth",
            },
            Language::German => Self {
                audio_source: "Audioquelle",
                file_player: "Dateiplayer",
                hal_device: "Systemweiter Eingang",
                hal_configuration: "Format des systemweiten Eingangs",
                sample_rate: "Abtastrate",
                channels: "Kanäle",
                buffer_size: "Puffergröße",
                wireless_devices: "AirPlay und Bluetooth",
            },
            Language::Spanish => Self {
                audio_source: "Fuente de audio",
                file_player: "Reproductor de archivos",
                hal_device: "Entrada de audio del sistema",
                hal_configuration: "Formato de entrada del sistema",
                sample_rate: "Frecuencia de muestreo",
                channels: "Canales",
                buffer_size: "Tamaño del búfer",
                wireless_devices: "AirPlay y Bluetooth",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RecordingTranslations {
    language: Language,
    pub ctc_matrix: &'static str,
    pub loopback_input: &'static str,
    pub positions: &'static str,
    pub calibration_graph_unavailable: &'static str,
    pub cancel_session: &'static str,
    pub continue_action: &'static str,
    pub reported_dbspl: &'static str,
}

impl RecordingTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                language,
                ctc_matrix: "CTC Matrix",
                loopback_input: "Loopback Input",
                positions: "Positions",
                calibration_graph_unavailable: "Unable to render calibration graph",
                cancel_session: "Cancel session",
                continue_action: "Continue",
                reported_dbspl: "Reported dB SPL",
            },
            Language::French => Self {
                language,
                ctc_matrix: "Matrice CTC",
                loopback_input: "Entrée de bouclage",
                positions: "Positions",
                calibration_graph_unavailable: "Impossible d’afficher le graphique d’étalonnage",
                cancel_session: "Annuler la session",
                continue_action: "Continuer",
                reported_dbspl: "Niveau déclaré en dB SPL",
            },
            Language::German => Self {
                language,
                ctc_matrix: "CTC-Matrix",
                loopback_input: "Loopback-Eingang",
                positions: "Positionen",
                calibration_graph_unavailable: "Kalibrierungsdiagramm kann nicht angezeigt werden",
                cancel_session: "Sitzung abbrechen",
                continue_action: "Weiter",
                reported_dbspl: "Gemeldeter dB-SPL-Wert",
            },
            Language::Spanish => Self {
                language,
                ctc_matrix: "Matriz CTC",
                loopback_input: "Entrada de retorno",
                positions: "Posiciones",
                calibration_graph_unavailable: "No se puede mostrar el gráfico de calibración",
                cancel_session: "Cancelar sesión",
                continue_action: "Continuar",
                reported_dbspl: "dB SPL indicado",
            },
        }
    }

    #[must_use]
    pub fn step_label(self, step: RecordingStep) -> &'static str {
        match (self.language, step) {
            (Language::Pseudo, step) => pseudo_borrowed(
                self.language,
                Self::for_language(Language::English).step_label(step),
            ),
            (Language::English | Language::French, RecordingStep::Config) => "Config",
            (Language::English, RecordingStep::SplCalibration) => "SPL Calibration",
            (Language::English | Language::French, RecordingStep::Capture) => "Capture",
            (Language::English, RecordingStep::Probe) => "Probe",
            (Language::English, RecordingStep::BassAnchor) => "Bass Anchor",
            (Language::English, RecordingStep::Evaluating) => "Evaluating",
            (Language::English, RecordingStep::Saving) => "Saving",
            (Language::French, RecordingStep::SplCalibration) => "Calibrage SPL",
            (Language::French, RecordingStep::Probe) => "Sonde",
            (Language::French | Language::Spanish, RecordingStep::BassAnchor) => "Graves",
            (Language::French, RecordingStep::Evaluating) => "Évaluation",
            (Language::French, RecordingStep::Saving) => "Sauvegarde",
            (Language::German, RecordingStep::Config) => "Konfig.",
            (Language::German, RecordingStep::SplCalibration) => "SPL-Kal.",
            (Language::German, RecordingStep::Capture) => "Aufnahme",
            (Language::German, RecordingStep::Probe) => "Impuls",
            (Language::German, RecordingStep::BassAnchor) => "Bass",
            (Language::German, RecordingStep::Evaluating) => "Auswertung",
            (Language::German, RecordingStep::Saving) => "Speichern",
            (Language::Spanish, RecordingStep::Config) => "Config.",
            (Language::Spanish, RecordingStep::SplCalibration) => "Calibración SPL",
            (Language::Spanish, RecordingStep::Capture) => "Captura",
            (Language::Spanish, RecordingStep::Probe) => "Sonda",
            (Language::Spanish, RecordingStep::Evaluating) => "Evaluación",
            (Language::Spanish, RecordingStep::Saving) => "Guardado",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FederationTranslations {
    pub streaming: &'static str,
    pub streaming_sources: &'static str,
    pub description: &'static str,
    pub status: &'static str,
    pub no_remote_sources: &'static str,
    pub cancel_scan: &'static str,
    pub test: &'static str,
    pub scan: &'static str,
    pub login: &'static str,
    pub logout: &'static str,
    pub logged_in: &'static str,
    pub not_logged_in: &'static str,
    pub login_starting: &'static str,
    pub login_open_page: &'static str,
    pub login_code_label: &'static str,
    pub login_code_expires: &'static str,
    pub copy_code: &'static str,
    pub cancel_login: &'static str,
    pub login_waiting_browser: &'static str,
}

impl FederationTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                streaming: "Streaming",
                streaming_sources: "Streaming sources",
                description: "Configure streaming services, radio stations, and remote players.",
                status: "Status:",
                no_remote_sources: "No remote sources configured yet. Add one using the buttons above.",
                cancel_scan: "Cancel federation scan",
                test: "Test",
                scan: "Scan",
                login: "Login",
                logout: "Logout",
                logged_in: "Logged in",
                not_logged_in: "Not logged in",
                login_starting: "Starting login…",
                login_open_page: "Open this page to sign in:",
                login_code_label: "Code:",
                login_code_expires: "The code expires in a few minutes.",
                copy_code: "Copy",
                cancel_login: "Cancel",
                login_waiting_browser: "Waiting for authorization in the browser…",
            },
            Language::French => Self {
                streaming: "Diffusion",
                streaming_sources: "Sources de streaming",
                description: "Configurez les services de diffusion, les radios et les lecteurs distants.",
                status: "État :",
                no_remote_sources: "Aucune source distante configurée. Ajoutez-en une avec les boutons ci-dessus.",
                cancel_scan: "Annuler l’analyse de fédération",
                test: "Tester",
                scan: "Analyser",
                login: "Connexion",
                logout: "Déconnexion",
                logged_in: "Connecté",
                not_logged_in: "Non connecté",
                login_starting: "Ouverture de la connexion…",
                login_open_page: "Ouvrez cette page pour vous connecter :",
                login_code_label: "Code :",
                login_code_expires: "Le code expire dans quelques minutes.",
                copy_code: "Copier",
                cancel_login: "Annuler",
                login_waiting_browser: "En attente de l’autorisation dans le navigateur…",
            },
            Language::German => Self {
                streaming: "Streaming",
                streaming_sources: "Streaming-Quellen",
                description: "Konfigurieren Sie Streamingdienste, Radiosender und entfernte Player.",
                status: "Status:",
                no_remote_sources: "Noch keine entfernten Quellen konfiguriert. Fügen Sie oben eine hinzu.",
                cancel_scan: "Verbundscan abbrechen",
                test: "Testen",
                scan: "Scannen",
                login: "Anmelden",
                logout: "Abmelden",
                logged_in: "Angemeldet",
                not_logged_in: "Nicht angemeldet",
                login_starting: "Anmeldung wird gestartet…",
                login_open_page: "Öffnen Sie diese Seite zur Anmeldung:",
                login_code_label: "Code:",
                login_code_expires: "Der Code läuft in wenigen Minuten ab.",
                copy_code: "Kopieren",
                cancel_login: "Abbrechen",
                login_waiting_browser: "Warten auf Autorisierung im Browser…",
            },
            Language::Spanish => Self {
                streaming: "Emisiones",
                streaming_sources: "Fuentes de streaming",
                description: "Configure servicios de emisión, emisoras de radio y reproductores remotos.",
                status: "Estado:",
                no_remote_sources: "Aún no hay fuentes remotas configuradas. Añada una con los botones superiores.",
                cancel_scan: "Cancelar análisis de federación",
                test: "Probar",
                scan: "Analizar",
                login: "Iniciar sesión",
                logout: "Cerrar sesión",
                logged_in: "Sesión iniciada",
                not_logged_in: "Sesión no iniciada",
                login_starting: "Iniciando sesión…",
                login_open_page: "Abra esta página para iniciar sesión:",
                login_code_label: "Código:",
                login_code_expires: "El código caduca en unos minutos.",
                copy_code: "Copiar",
                cancel_login: "Cancelar",
                login_waiting_browser: "Esperando autorización en el navegador…",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ABCompareTranslations {
    pub path_a: &'static str,
    pub path_b: &'static str,
    pub use_path_a: &'static str,
    pub use_path_b: &'static str,
    pub path_a_active: &'static str,
    pub path_b_active: &'static str,
    pub active: &'static str,
    pub bypass: &'static str,
    pub resume: &'static str,
    pub bypassed: &'static str,
    pub comparison_warning: &'static str,
    pub plugin: &'static str,
    pub plugins: &'static str,
    pub loaded: &'static str,
    pub unknown: &'static str,
}

impl ABCompareTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                path_a: "PATH A",
                path_b: "PATH B",
                use_path_a: "Use A",
                use_path_b: "Use B",
                path_a_active: "Path A active",
                path_b_active: "Path B active",
                active: "ACTIVE",
                bypass: "Bypass",
                resume: "Resume",
                bypassed: "Bypassed — dry signal",
                comparison_warning: "Paths can differ in level or latency. Enable Auto Gain for level-matched comparisons. Press A to switch paths.",
                plugin: "plugin",
                plugins: "plugins",
                loaded: "Loaded",
                unknown: "Unknown",
            },
            Language::French => Self {
                path_a: "CHEMIN A",
                path_b: "CHEMIN B",
                use_path_a: "Utiliser A",
                use_path_b: "Utiliser B",
                path_a_active: "Chemin A actif",
                path_b_active: "Chemin B actif",
                active: "ACTIF",
                bypass: "Contourner",
                resume: "Reprendre",
                bypassed: "Contourné — signal direct",
                comparison_warning: "Les chemins peuvent différer en niveau ou en latence. Activez le gain automatique pour comparer les niveaux. Appuyez sur A pour changer de chemin.",
                plugin: "module",
                plugins: "modules",
                loaded: "Chargé",
                unknown: "Inconnu",
            },
            Language::German => Self {
                path_a: "PFAD A",
                path_b: "PFAD B",
                use_path_a: "A verwenden",
                use_path_b: "B verwenden",
                path_a_active: "Pfad A aktiv",
                path_b_active: "Pfad B aktiv",
                active: "AKTIV",
                bypass: "Umgehen",
                resume: "Fortsetzen",
                bypassed: "Umgangen — Direktsignal",
                comparison_warning: "Pfade können sich in Pegel oder Latenz unterscheiden. Aktivieren Sie Auto Gain für pegelgleiche Vergleiche. Drücken Sie A, um den Pfad zu wechseln.",
                plugin: "Plugin",
                plugins: "Plugins",
                loaded: "Geladen",
                unknown: "Unbekannt",
            },
            Language::Spanish => Self {
                path_a: "RUTA A",
                path_b: "RUTA B",
                use_path_a: "Usar A",
                use_path_b: "Usar B",
                path_a_active: "Ruta A activa",
                path_b_active: "Ruta B activa",
                active: "ACTIVA",
                bypass: "Omitir",
                resume: "Reanudar",
                bypassed: "Omitido — señal directa",
                comparison_warning: "Las rutas pueden diferir en nivel o latencia. Active Ganancia automática para comparar niveles. Pulse A para cambiar de ruta.",
                plugin: "complemento",
                plugins: "complementos",
                loaded: "Cargado",
                unknown: "Desconocido",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SpectrumTranslations {
    pub no_signal: &'static str,
    pub data_unavailable: &'static str,
    pub tilt: &'static str,
    pub reference: &'static str,
    pub analyzer: &'static str,
    pub bins: &'static str,
    pub minimum_frequency: &'static str,
    pub maximum_frequency: &'static str,
    pub smoothing: &'static str,
    pub hold: &'static str,
    pub none: &'static str,
    pub standard: &'static str,
    pub custom: &'static str,
    pub frequency_axis: &'static str,
    pub min_frequency_short: &'static str,
}

impl SpectrumTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                no_signal: "No signal",
                data_unavailable: "No spectrum data available. Play audio to see visualization.",
                tilt: "Tilt",
                reference: "Reference",
                analyzer: "Spectrum Analyzer",
                bins: "Bins",
                minimum_frequency: "Min Hz",
                maximum_frequency: "Max Hz",
                smoothing: "Smoothing",
                hold: "Hold",
                none: "None",
                standard: "Standard",
                custom: "Custom",
                frequency_axis: "Frequency (Hz)",
                min_frequency_short: "Min Freq",
            },
            Language::French => Self {
                no_signal: "Aucun signal",
                data_unavailable: "Aucune donn\u{e9}e spectrale disponible. Lancez la lecture pour voir la visualisation.",
                tilt: "Inclinaison",
                reference: "Référence",
                analyzer: "Analyseur de spectre",
                bins: "Bins",
                minimum_frequency: "Hz min.",
                maximum_frequency: "Hz max.",
                smoothing: "Lissage",
                hold: "Maintenir",
                none: "Aucune",
                standard: "Standard",
                custom: "Personnalisé",
                frequency_axis: "Fréquence (Hz)",
                min_frequency_short: "Fréq. min.",
            },
            Language::German => Self {
                no_signal: "Kein Signal",
                data_unavailable: "Keine Spektraldaten verfügbar. Starten Sie die Wiedergabe, um die Visualisierung zu sehen.",
                tilt: "Neigung",
                reference: "Referenz",
                analyzer: "Spektrumanalysator",
                bins: "Bins",
                minimum_frequency: "Min. Hz",
                maximum_frequency: "Max. Hz",
                smoothing: "Glättung",
                hold: "Halten",
                none: "Keine",
                standard: "Standard",
                custom: "Benutzerdefiniert",
                frequency_axis: "Frequenz (Hz)",
                min_frequency_short: "Min. Frequenz",
            },
            Language::Spanish => Self {
                no_signal: "Sin señal",
                data_unavailable: "No hay datos de espectro disponibles. Reproduzca audio para ver la visualización.",
                tilt: "Inclinación",
                reference: "Referencia",
                analyzer: "Analizador de espectro",
                bins: "Bins",
                minimum_frequency: "Hz mín.",
                maximum_frequency: "Hz máx.",
                smoothing: "Suavizado",
                hold: "Mantener",
                none: "Ninguna",
                standard: "Estándar",
                custom: "Personalizado",
                frequency_axis: "Frecuencia (Hz)",
                min_frequency_short: "Frec. mín.",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CastTranslations {
    pub cast: &'static str,
    pub devices: &'static str,
    pub no_devices: &'static str,
    pub preferences: &'static str,
    pub refresh: &'static str,
    pub scan: &'static str,
    pub scanning: &'static str,
}

impl CastTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                cast: "Cast",
                devices: "Cast Devices",
                no_devices: "No Cast devices found",
                preferences: "Preferences",
                refresh: "Refresh",
                scan: "Scan Cast",
                scanning: "Scanning",
            },
            Language::French => Self {
                cast: "Diffuser",
                devices: "Appareils de diffusion",
                no_devices: "Aucun appareil de diffusion trouvé",
                preferences: "Préférences",
                refresh: "Actualiser",
                scan: "Rechercher des appareils",
                scanning: "Recherche en cours",
            },
            Language::German => Self {
                cast: "Übertragen",
                devices: "Übertragungsgeräte",
                no_devices: "Keine Übertragungsgeräte gefunden",
                preferences: "Einstellungen",
                refresh: "Aktualisieren",
                scan: "Geräte suchen",
                scanning: "Suche läuft",
            },
            Language::Spanish => Self {
                cast: "Transmitir",
                devices: "Dispositivos de transmisión",
                no_devices: "No se encontraron dispositivos de transmisión",
                preferences: "Preferencias",
                refresh: "Actualizar",
                scan: "Buscar dispositivos",
                scanning: "Buscando dispositivos",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PlaybackApplyTranslations {
    pub title: &'static str,
    pub description: &'static str,
    pub clear_eq: &'static str,
}

impl PlaybackApplyTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                title: "Apply to Playback",
                description: "Apply the EQ to your current playback to hear the difference.",
                clear_eq: "Clear EQ",
            },
            Language::French => Self {
                title: "Appliquer à la lecture",
                description: "Appliquez l’égalisation à la lecture en cours pour entendre la différence.",
                clear_eq: "Effacer l’EQ",
            },
            Language::German => Self {
                title: "Auf Wiedergabe anwenden",
                description: "Wenden Sie den EQ auf die aktuelle Wiedergabe an, um den Unterschied zu hören.",
                clear_eq: "EQ entfernen",
            },
            Language::Spanish => Self {
                title: "Aplicar a la reproducción",
                description: "Aplique la EQ a la reproducción actual para escuchar la diferencia.",
                clear_eq: "Borrar EQ",
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MultibandPresetTranslations {
    custom: &'static str,
    balanced: &'static str,
    wide_mids: &'static str,
    high_detail: &'static str,
}

impl MultibandPresetTranslations {
    #[must_use]
    pub const fn labels(self) -> [&'static str; 4] {
        [self.custom, self.balanced, self.wide_mids, self.high_detail]
    }
}

#[derive(Debug, Clone, Copy)]
pub struct UpmixerSummaryTranslations {
    pub output: &'static str,
    pub width: &'static str,
    pub center: &'static str,
    pub rear: &'static str,
    pub height: &'static str,
    pub lfe: &'static str,
    pub cap: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct SpatialPluginTranslations {
    pub view_2d: &'static str,
    pub view_3d: &'static str,
    pub spl_mode: &'static str,
    pub correlation_mode: &'static str,
    pub reference_channel: &'static str,
    pub view_label: &'static str,
    pub orbit_hint: &'static str,
    pub reset_camera: &'static str,
    pub correlation_label: &'static str,
    pub no_layout: &'static str,
    pub waiting_data: &'static str,
    pub waiting_correlation: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct PluginCommonTranslations {
    language: Language,
    pub spatial: SpatialPluginTranslations,
    pub global: &'static str,
    pub bands: &'static str,
    pub detection: &'static str,
    pub resolution: &'static str,
    pub reset_hint: &'static str,
    pub load: &'static str,
    pub more: &'static str,
    pub configuration: &'static str,
    pub no_controls: &'static str,
    pub previous_value: &'static str,
    pub next_value: &'static str,
    pub denoiser_noise_floor: &'static str,
    pub denoiser_snr: &'static str,
    pub denoiser_reduction: &'static str,
    pub denoiser_profile: &'static str,
    pub denoiser_learning: &'static str,
    pub denoiser_active: &'static str,
    pub denoiser_captured: &'static str,
    pub denoiser_none: &'static str,
    pub convolution_ir: &'static str,
    pub convolution_preview: &'static str,
    pub xtc_geometry: &'static str,
    pub crossfeed_signal: &'static str,
    pub binaural_hrtf: &'static str,
    pub upmixer_summary: UpmixerSummaryTranslations,
    pub multiband_presets: MultibandPresetTranslations,
}

impl PluginCommonTranslations {
    #[must_use]
    pub fn plugin_count(self, count: usize) -> String {
        let noun = match (self.language, count == 1) {
            (Language::German, true) => "Plugin",
            (Language::German, false) => "Plugins",
            (_, true) => "plugin",
            (_, false) => "plugins",
        };
        let label = format!("{count} {noun}");
        if self.language == Language::Pseudo {
            super::pseudo_expand(&label)
        } else {
            label
        }
    }
    #[must_use]
    pub fn solo_action(self, soloed: bool) -> &'static str {
        match (self.language, soloed) {
            (Language::English, false) => "Solo plugin",
            (Language::English, true) => "Disable plugin solo",
            (Language::French, false) => "Mettre le plugin en solo",
            (Language::French, true) => "Désactiver le solo du plugin",
            (Language::German, false) => "Plugin solo schalten",
            (Language::German, true) => "Plugin-Solo deaktivieren",
            (Language::Spanish, false) => "Poner el plugin en solo",
            (Language::Spanish, true) => "Desactivar el solo del plugin",
            (Language::Pseudo, soloed) => {
                pseudo_static(Self::for_language(Language::English).solo_action(soloed))
            }
        }
    }
    pub fn bypass_labels(self) -> [&'static str; 4] {
        match self.language {
            Language::English => ["Active", "Bypassed", "Bypass plugin", "Activate plugin"],
            Language::French => [
                "Actif",
                "Contourné",
                "Contourner le plugin",
                "Activer le plugin",
            ],
            Language::German => ["Aktiv", "Umgangen", "Plugin umgehen", "Plugin aktivieren"],
            Language::Spanish => ["Activo", "Omitido", "Omitir el plugin", "Activar el plugin"],
            Language::Pseudo => Self::for_language(Language::English)
                .bypass_labels()
                .map(pseudo_static),
        }
    }
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                language,
                global: "Global",
                bands: "Bands",
                detection: "Detection",
                resolution: "Resolution",
                reset_hint: "Double-click a control to reset it",
                load: "Load",
                more: "More",
                configuration: "Configuration",
                no_controls: "No configurable controls",
                spatial: SpatialPluginTranslations {
                    view_2d: "Show the 2D spatial view",
                    view_3d: "Show the 3D spatial view",
                    spl_mode: "Show sound pressure level",
                    correlation_mode: "Show channel correlation",
                    reference_channel: "Correlation reference channel",
                    view_label: "Spatial view",
                    orbit_hint: "Drag to orbit · scroll to zoom",
                    reset_camera: "Reset camera",
                    correlation_label: "Correlation",
                    no_layout: "No speaker layout available",
                    waiting_data: "Waiting for analyzer data",
                    waiting_correlation: "Waiting for correlation data",
                },
                previous_value: "Previous",
                next_value: "Next",
                denoiser_noise_floor: "Noise floor",
                denoiser_snr: "SNR",
                denoiser_reduction: "Reduction",
                denoiser_profile: "Noise profile",
                denoiser_learning: "Learning",
                denoiser_active: "Active",
                denoiser_captured: "Captured",
                denoiser_none: "None",
                convolution_ir: "Impulse response",
                convolution_preview: "Preview follows the loaded file",
                xtc_geometry: "Speaker / listener geometry",
                crossfeed_signal: "Stereo crossfeed",
                binaural_hrtf: "Binaural HRTF",
                upmixer_summary: UpmixerSummaryTranslations {
                    output: "Out",
                    width: "Width",
                    center: "Center",
                    rear: "Rear",
                    height: "Top",
                    lfe: "LFE",
                    cap: "Cap",
                },
                multiband_presets: MultibandPresetTranslations {
                    custom: "Custom",
                    balanced: "Balanced",
                    wide_mids: "Wide Mids",
                    high_detail: "High Detail",
                },
            },
            Language::French => Self {
                language,
                global: "Global",
                bands: "Bandes",
                detection: "Détection",
                resolution: "Résolution",
                reset_hint: "Double-cliquez sur un contrôle pour le réinitialiser",
                load: "Charger",
                more: "Plus",
                configuration: "Configuration",
                no_controls: "Aucun contrôle configurable",
                spatial: SpatialPluginTranslations {
                    view_2d: "Afficher la vue spatiale 2D",
                    view_3d: "Afficher la vue spatiale 3D",
                    spl_mode: "Afficher le niveau de pression acoustique",
                    correlation_mode: "Afficher la corrélation des canaux",
                    reference_channel: "Canal de référence pour la corrélation",
                    view_label: "Vue spatiale",
                    orbit_hint: "Faites glisser pour orbiter · faites défiler pour zoomer",
                    reset_camera: "Réinitialiser la caméra",
                    correlation_label: "Corrélation",
                    no_layout: "Aucune disposition d’enceintes disponible",
                    waiting_data: "En attente des données de l’analyseur",
                    waiting_correlation: "En attente des données de corrélation",
                },
                previous_value: "Précédent",
                next_value: "Suivant",
                denoiser_noise_floor: "Bruit de fond",
                denoiser_snr: "SNR",
                denoiser_reduction: "Réduction",
                denoiser_profile: "Profil de bruit",
                denoiser_learning: "Apprentissage",
                denoiser_active: "Actif",
                denoiser_captured: "Capturé",
                denoiser_none: "Aucun",
                convolution_ir: "Réponse impulsionnelle",
                convolution_preview: "L'aperçu suit le fichier chargé",
                xtc_geometry: "Géométrie haut-parleurs / auditeur",
                crossfeed_signal: "Crossfeed stéréo",
                binaural_hrtf: "HRTF binaural",
                upmixer_summary: UpmixerSummaryTranslations {
                    output: "Sortie",
                    width: "Largeur",
                    center: "Centre",
                    rear: "Arrière",
                    height: "Hauteur",
                    lfe: "LFE",
                    cap: "Limite",
                },
                multiband_presets: MultibandPresetTranslations {
                    custom: "Personnalisé",
                    balanced: "Équilibré",
                    wide_mids: "Médiums larges",
                    high_detail: "Détails aigus",
                },
            },
            Language::German => Self {
                language,
                global: "Global",
                bands: "Bänder",
                detection: "Erkennung",
                resolution: "Auflösung",
                reset_hint: "Steuerelement zum Zurücksetzen doppelklicken",
                load: "Laden",
                more: "Mehr",
                configuration: "Konfiguration",
                no_controls: "Keine konfigurierbaren Steuerelemente",
                spatial: SpatialPluginTranslations {
                    view_2d: "Räumliche 2D-Ansicht anzeigen",
                    view_3d: "Räumliche 3D-Ansicht anzeigen",
                    spl_mode: "Schalldruckpegel anzeigen",
                    correlation_mode: "Kanalkorrelation anzeigen",
                    reference_channel: "Referenzkanal für die Korrelation",
                    view_label: "Räumliche Ansicht",
                    orbit_hint: "Ziehen zum Drehen · Scrollen zum Zoomen",
                    reset_camera: "Kamera zurücksetzen",
                    correlation_label: "Korrelation",
                    no_layout: "Kein Lautsprecherlayout verfügbar",
                    waiting_data: "Warten auf Analysedaten",
                    waiting_correlation: "Warten auf Korrelationsdaten",
                },
                previous_value: "Zurück",
                next_value: "Weiter",
                denoiser_noise_floor: "Rauschpegel",
                denoiser_snr: "SNR",
                denoiser_reduction: "Reduktion",
                denoiser_profile: "Rauschprofil",
                denoiser_learning: "Lernen",
                denoiser_active: "Aktiv",
                denoiser_captured: "Erfasst",
                denoiser_none: "Keine",
                convolution_ir: "Impulsantwort",
                convolution_preview: "Vorschau folgt der geladenen Datei",
                xtc_geometry: "Lautsprecher-/Hörer-Geometrie",
                crossfeed_signal: "Stereo-Crossfeed",
                binaural_hrtf: "Binaurales HRTF",
                upmixer_summary: UpmixerSummaryTranslations {
                    output: "Ausgang",
                    width: "Breite",
                    center: "Mitte",
                    rear: "Hinten",
                    height: "Höhe",
                    lfe: "LFE",
                    cap: "Grenze",
                },
                multiband_presets: MultibandPresetTranslations {
                    custom: "Benutzerdefiniert",
                    balanced: "Ausgewogen",
                    wide_mids: "Breite Mitten",
                    high_detail: "Hohe Detailtreue",
                },
            },
            Language::Spanish => Self {
                language,
                global: "Global",
                bands: "Bandas",
                detection: "Detección",
                resolution: "Resolución",
                reset_hint: "Haga doble clic en un control para restablecerlo",
                load: "Cargar",
                more: "Más",
                configuration: "Configuración",
                no_controls: "No hay controles configurables",
                spatial: SpatialPluginTranslations {
                    view_2d: "Mostrar la vista espacial 2D",
                    view_3d: "Mostrar la vista espacial 3D",
                    spl_mode: "Mostrar el nivel de presión sonora",
                    correlation_mode: "Mostrar la correlación de canales",
                    reference_channel: "Canal de referencia de correlación",
                    view_label: "Vista espacial",
                    orbit_hint: "Arrastre para orbitar · desplácese para ampliar",
                    reset_camera: "Restablecer cámara",
                    correlation_label: "Correlación",
                    no_layout: "No hay una disposición de altavoces disponible",
                    waiting_data: "Esperando datos del analizador",
                    waiting_correlation: "Esperando datos de correlación",
                },
                previous_value: "Anterior",
                next_value: "Siguiente",
                denoiser_noise_floor: "Ruido de fondo",
                denoiser_snr: "SNR",
                denoiser_reduction: "Reducción",
                denoiser_profile: "Perfil de ruido",
                denoiser_learning: "Aprendiendo",
                denoiser_active: "Activo",
                denoiser_captured: "Capturado",
                denoiser_none: "Ninguno",
                convolution_ir: "Respuesta al impulso",
                convolution_preview: "La vista previa sigue el archivo cargado",
                xtc_geometry: "Geometría de altavoces / oyente",
                crossfeed_signal: "Crossfeed estéreo",
                binaural_hrtf: "HRTF binaural",
                upmixer_summary: UpmixerSummaryTranslations {
                    output: "Salida",
                    width: "Anchura",
                    center: "Centro",
                    rear: "Traseros",
                    height: "Altura",
                    lfe: "LFE",
                    cap: "Límite",
                },
                multiband_presets: MultibandPresetTranslations {
                    custom: "Personalizado",
                    balanced: "Equilibrado",
                    wide_mids: "Medios amplios",
                    high_detail: "Detalle alto",
                },
            },
        }
    }

    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn description(self, plugin_type: &sotf_audio_player::PluginType) -> &'static str {
        use sotf_audio_player::PluginType;

        match self.language {
            Language::Pseudo => {
                pseudo_static(Self::for_language(Language::English).description(plugin_type))
            }
            Language::English => match plugin_type {
                PluginType::EQ => "Shape frequency balance with parametric filters.",
                PluginType::Gain => "Adjust the overall signal level.",
                PluginType::Dither => {
                    "Decorrelate quantization error when reducing integer output bit depth."
                }
                PluginType::AAE => {
                    "Enhance room ambience adaptively with processing inspired by LARES."
                }
                PluginType::Upmixer => "Expand stereo into a configurable multichannel output.",
                PluginType::Compressor => "Reduce dynamic range above a threshold.",
                PluginType::Limiter => "Keep peaks below a defined output ceiling.",
                PluginType::Gate => "Attenuate signals that fall below a threshold.",
                PluginType::Expander => "Increase dynamic contrast below a threshold.",
                PluginType::MultibandCompressor => {
                    "Compress independent frequency bands with separate dynamics."
                }
                PluginType::MultibandExpander => {
                    "Expand independent frequency bands with separate dynamics."
                }
                PluginType::LoudnessCompensation => {
                    "Adapt tonal balance to the listening level using equal-loudness curves."
                }
                PluginType::FletcherMunson => {
                    "Apply classic equal-loudness compensation for quieter listening."
                }
                PluginType::BinauralDecoder => "Render spatial audio for headphones with an HRTF.",
                PluginType::Convolution => {
                    "Apply an impulse response with low-latency FFT convolution."
                }
                PluginType::LoudnessMonitor => {
                    "Measure programme loudness, peaks, and loudness range."
                }
                PluginType::SpectrumAnalyzer => {
                    "Display the real-time frequency spectrum without changing audio."
                }
                PluginType::ChannelMuteSolo => "Mute, solo, and trim individual channels.",
                PluginType::Matrix => "Route and mix channels with a configurable matrix.",
                PluginType::XTC => {
                    "Reduce loudspeaker crosstalk for a focused stereo listening position."
                }
                PluginType::Denoiser => "Reduce steady background noise with spectral processing.",
                PluginType::Declick => "Detect and repair short clicks in the time domain.",
                PluginType::HissReducer => "Reduce broadband high-frequency hiss.",
                PluginType::SpeechDenoiser => "Suppress noise in speech with the RNNoise model.",
                PluginType::Pnd => "Correct pitch drift while preserving duration.",
                PluginType::ABCompare => "Compare two processing paths with matched switching.",
                PluginType::Crossover => "Split channels into frequency bands for loudspeakers.",
                PluginType::BandSplit => "Split a signal into independently routed bands.",
                PluginType::BandMerge => "Recombine compatible bands into one signal.",
                PluginType::Downmix => "Fold multichannel audio into fewer output channels.",
                PluginType::MonoToStereo => "Create a stereo output from a mono input.",
                PluginType::Crossfeed => {
                    "Blend headphone channels to approximate loudspeaker listening."
                }
                PluginType::Delay => "Delay channels for timing and alignment.",
                PluginType::Aec => "Cancel acoustic echo from a reference signal.",
                PluginType::Beamformer => "Combine microphone channels for directional pickup.",
                PluginType::AmbisonicsDecoder => {
                    "Decode first-order Ambisonics into a loudspeaker or binaural layout."
                }
                PluginType::StereoImager => "Adjust stereo width in independent frequency bands.",
                PluginType::DeEsser => "Reduce harsh sibilance in speech and vocals.",
                PluginType::TransientShaper => {
                    "Adjust the attack and sustain portions of transients."
                }
                PluginType::Saturation => {
                    "Add controlled harmonic colour with saturation or exciter modes."
                }
                PluginType::AnalogEq => "Shape tone with a three-band analog-style equalizer.",
                PluginType::AnalogLimiter => {
                    "Limit peaks with analog-style drive and output controls."
                }
                PluginType::AnalogCompressor => {
                    "Control dynamics with an analog-style compressor and color controls."
                }
                PluginType::DynamicEq => "Apply frequency-selective compression and expansion.",
                PluginType::LinearPhaseEq => {
                    "Apply parametric EQ as linear or minimum-phase FIR convolution."
                }
                PluginType::SpectralCompressor => {
                    "Control dynamics independently in FFT frequency bins."
                }
                PluginType::External => {
                    "Host a discovered third-party audio effect in an isolated worker."
                }
            },
            Language::French => match plugin_type {
                PluginType::EQ => "Modelez l’équilibre spectral avec des filtres paramétriques.",
                PluginType::Gain => "Réglez le niveau général du signal.",
                PluginType::Dither => {
                    "Décorrélez l’erreur de quantification lors de la réduction de la profondeur en bits."
                }
                PluginType::AAE => {
                    "Renforcez l’ambiance de la pièce avec un traitement adaptatif inspiré de LARES."
                }
                PluginType::Upmixer => {
                    "Étendez la stéréo vers une sortie multicanale configurable."
                }
                PluginType::Compressor => "Réduisez la dynamique au-dessus d’un seuil.",
                PluginType::Limiter => "Maintenez les crêtes sous un plafond de sortie.",
                PluginType::Gate => "Atténuez les signaux sous un seuil.",
                PluginType::Expander => "Augmentez le contraste dynamique sous un seuil.",
                PluginType::MultibandCompressor => {
                    "Compressez séparément plusieurs bandes de fréquences."
                }
                PluginType::MultibandExpander => {
                    "Étendez séparément plusieurs bandes de fréquences."
                }
                PluginType::LoudnessCompensation => {
                    "Adaptez l’équilibre tonal au niveau d’écoute avec des courbes isosoniques."
                }
                PluginType::FletcherMunson => {
                    "Appliquez la compensation isosonique classique à faible niveau."
                }
                PluginType::BinauralDecoder => "Restituez l’audio spatial au casque avec une HRTF.",
                PluginType::Convolution => {
                    "Appliquez une réponse impulsionnelle par convolution FFT à faible latence."
                }
                PluginType::LoudnessMonitor => "Mesurez la sonie, les crêtes et la plage de sonie.",
                PluginType::SpectrumAnalyzer => {
                    "Affichez le spectre en temps réel sans modifier l’audio."
                }
                PluginType::ChannelMuteSolo => "Coupez, isolez et ajustez chaque canal.",
                PluginType::Matrix => {
                    "Routez et mélangez les canaux avec une matrice configurable."
                }
                PluginType::XTC => {
                    "Réduisez la diaphonie des enceintes pour une position d’écoute précise."
                }
                PluginType::Denoiser => "Réduisez le bruit de fond stable par traitement spectral.",
                PluginType::Declick => {
                    "Détectez et réparez les clics brefs dans le domaine temporel."
                }
                PluginType::HissReducer => "Réduisez le souffle large bande dans les aigus.",
                PluginType::SpeechDenoiser => {
                    "Supprimez le bruit de la parole avec le modèle RNNoise."
                }
                PluginType::Pnd => "Corrigez la dérive de hauteur sans modifier la durée.",
                PluginType::ABCompare => {
                    "Comparez deux chemins de traitement avec une commutation alignée."
                }
                PluginType::Crossover => "Répartissez les canaux en bandes pour les haut-parleurs.",
                PluginType::BandSplit => "Séparez un signal en bandes routables indépendamment.",
                PluginType::BandMerge => "Recombinez des bandes compatibles en un signal.",
                PluginType::Downmix => "Réduisez un mixage multicanal vers moins de sorties.",
                PluginType::MonoToStereo => "Créez une sortie stéréo depuis une entrée mono.",
                PluginType::Crossfeed => {
                    "Mélangez les canaux du casque pour simuler l’écoute sur enceintes."
                }
                PluginType::Delay => "Retardez les canaux pour le calage temporel.",
                PluginType::Aec => "Annulez l’écho acoustique à partir d’un signal de référence.",
                PluginType::Beamformer => {
                    "Combinez les microphones pour une captation directionnelle."
                }
                PluginType::AmbisonicsDecoder => {
                    "Décodez l’Ambisonie du premier ordre vers des enceintes ou un casque."
                }
                PluginType::StereoImager => {
                    "Réglez la largeur stéréo dans plusieurs bandes de fréquences."
                }
                PluginType::DeEsser => "Réduisez les sifflantes agressives de la voix.",
                PluginType::TransientShaper => "Réglez l’attaque et le maintien des transitoires.",
                PluginType::Saturation => {
                    "Ajoutez une coloration harmonique contrôlée ou de l’excitation."
                }
                PluginType::AnalogEq => {
                    "Façonnez le timbre avec un égaliseur trois bandes de style analogique."
                }
                PluginType::AnalogLimiter => {
                    "Limitez les crêtes avec un modèle analogique et des commandes de sortie."
                }
                PluginType::AnalogCompressor => {
                    "Contrôlez la dynamique avec un compresseur analogique et des commandes de couleur."
                }
                PluginType::DynamicEq => {
                    "Appliquez compression et expansion de façon sélective en fréquence."
                }
                PluginType::LinearPhaseEq => {
                    "Appliquez un égaliseur paramétrique FIR à phase linéaire ou minimale."
                }
                PluginType::SpectralCompressor => {
                    "Contrôlez séparément la dynamique de chaque bin FFT."
                }
                PluginType::External => {
                    "Hébergez un effet audio tiers détecté dans un processus isolé."
                }
            },
            Language::German => match plugin_type {
                PluginType::EQ => "Formen Sie den Frequenzgang mit parametrischen Filtern.",
                PluginType::Gain => "Passen Sie den Gesamtpegel des Signals an.",
                PluginType::Dither => {
                    "Dekorrelieren Sie Quantisierungsfehler beim Reduzieren der Ausgabebittiefe."
                }
                PluginType::AAE => {
                    "Verstärken Sie Raumatmosphäre adaptiv mit LARES-inspirierter Verarbeitung."
                }
                PluginType::Upmixer => {
                    "Erweitern Sie Stereo auf eine konfigurierbare Mehrkanalausgabe."
                }
                PluginType::Compressor => {
                    "Verringern Sie die Dynamik oberhalb eines Schwellenwerts."
                }
                PluginType::Limiter => "Halten Sie Spitzen unter einer Ausgangsgrenze.",
                PluginType::Gate => "Dämpfen Sie Signale unterhalb eines Schwellenwerts.",
                PluginType::Expander => {
                    "Erhöhen Sie den Dynamikkontrast unterhalb eines Schwellenwerts."
                }
                PluginType::MultibandCompressor => {
                    "Komprimieren Sie mehrere Frequenzbänder unabhängig."
                }
                PluginType::MultibandExpander => {
                    "Expandieren Sie mehrere Frequenzbänder unabhängig."
                }
                PluginType::LoudnessCompensation => {
                    "Passen Sie die Klangbalance mit Kurven gleicher Lautheit an den Hörpegel an."
                }
                PluginType::FletcherMunson => {
                    "Wenden Sie klassische Lautheitskorrektur für leises Hören an."
                }
                PluginType::BinauralDecoder => {
                    "Geben Sie räumliches Audio mit einer HRTF über Kopfhörer wieder."
                }
                PluginType::Convolution => {
                    "Wenden Sie eine Impulsantwort mit latenzarmer FFT-Faltung an."
                }
                PluginType::LoudnessMonitor => {
                    "Messen Sie Programmlautheit, Spitzen und Lautheitsbereich."
                }
                PluginType::SpectrumAnalyzer => {
                    "Zeigen Sie das Echtzeitspektrum an, ohne das Audio zu verändern."
                }
                PluginType::ChannelMuteSolo => {
                    "Schalten Sie einzelne Kanäle stumm, solo oder passen Sie ihren Pegel an."
                }
                PluginType::Matrix => {
                    "Routen und mischen Sie Kanäle mit einer konfigurierbaren Matrix."
                }
                PluginType::XTC => {
                    "Reduzieren Sie Lautsprecherübersprechen für eine feste Hörposition."
                }
                PluginType::Denoiser => {
                    "Reduzieren Sie gleichmäßiges Hintergrundrauschen spektral."
                }
                PluginType::Declick => "Erkennen und reparieren Sie kurze Klicks im Zeitbereich.",
                PluginType::HissReducer => "Reduzieren Sie breitbandiges Hochfrequenzrauschen.",
                PluginType::SpeechDenoiser => {
                    "Unterdrücken Sie Sprachrauschen mit dem RNNoise-Modell."
                }
                PluginType::Pnd => "Tonhöhendrift korrigieren und die Dauer beibehalten.",
                PluginType::ABCompare => {
                    "Vergleichen Sie zwei Verarbeitungswege mit abgestimmtem Umschalten."
                }
                PluginType::Crossover => {
                    "Teilen Sie Kanäle in Frequenzbänder für Lautsprecher auf."
                }
                PluginType::BandSplit => "Teilen Sie ein Signal in getrennt routbare Bänder.",
                PluginType::BandMerge => "Führen Sie kompatible Bänder wieder zusammen.",
                PluginType::Downmix => "Mischen Sie Mehrkanalaudio auf weniger Ausgänge herunter.",
                PluginType::MonoToStereo => "Erzeugen Sie Stereo aus einem Monoeingang.",
                PluginType::Crossfeed => {
                    "Mischen Sie Kopfhörerkanäle für eine lautsprecherähnliche Wiedergabe."
                }
                PluginType::Delay => "Verzögern Sie Kanäle für Zeit- und Laufzeitausrichtung.",
                PluginType::Aec => "Unterdrücken Sie akustisches Echo mit einem Referenzsignal.",
                PluginType::Beamformer => "Kombinieren Sie Mikrofonkanäle für gerichtete Aufnahme.",
                PluginType::AmbisonicsDecoder => {
                    "Dekodieren Sie Ambisonics erster Ordnung für Lautsprecher oder Kopfhörer."
                }
                PluginType::StereoImager => {
                    "Passen Sie die Stereobreite in getrennten Frequenzbändern an."
                }
                PluginType::DeEsser => "Reduzieren Sie scharfe Zischlaute in Sprache und Gesang.",
                PluginType::TransientShaper => "Passen Sie Attack und Sustain von Transienten an.",
                PluginType::Saturation => {
                    "Fügen Sie kontrollierte harmonische Färbung oder Anregung hinzu."
                }
                PluginType::AnalogEq => {
                    "Formen Sie den Klang mit einem dreibandigen Equalizer im Analogstil."
                }
                PluginType::AnalogLimiter => {
                    "Begrenzen Sie Spitzen mit einem Analogmodell und Ausgangsreglern."
                }
                PluginType::AnalogCompressor => {
                    "Kontrollieren Sie die Dynamik mit einem Analogkompressor und Klangreglern."
                }
                PluginType::DynamicEq => {
                    "Wenden Sie frequenzselektive Kompression und Expansion an."
                }
                PluginType::LinearPhaseEq => {
                    "Wenden Sie parametrischen EQ als FIR-Filter mit linearer oder minimaler Phase an."
                }
                PluginType::SpectralCompressor => {
                    "Regeln Sie die Dynamik in einzelnen FFT-Frequenzbins."
                }
                PluginType::External => {
                    "Hosten Sie einen erkannten Audioeffekt eines Drittanbieters in einem isolierten Prozess."
                }
            },
            Language::Spanish => match plugin_type {
                PluginType::EQ => "Modele el equilibrio tonal con filtros paramétricos.",
                PluginType::Gain => "Ajuste el nivel general de la señal.",
                PluginType::Dither => {
                    "Descorrelacione el error de cuantización al reducir la profundidad de bits de salida."
                }
                PluginType::AAE => {
                    "Mejore el ambiente de sala con procesamiento adaptativo inspirado en LARES."
                }
                PluginType::Upmixer => "Expanda estéreo a una salida multicanal configurable.",
                PluginType::Compressor => "Reduzca la dinámica por encima de un umbral.",
                PluginType::Limiter => "Mantenga los picos por debajo de un techo de salida.",
                PluginType::Gate => "Atenúe las señales que queden bajo un umbral.",
                PluginType::Expander => "Aumente el contraste dinámico bajo un umbral.",
                PluginType::MultibandCompressor => {
                    "Comprima por separado varias bandas de frecuencia."
                }
                PluginType::MultibandExpander => {
                    "Expanda por separado varias bandas de frecuencia."
                }
                PluginType::LoudnessCompensation => {
                    "Adapte el equilibrio tonal al nivel de escucha con curvas isofónicas."
                }
                PluginType::FletcherMunson => {
                    "Aplique compensación isofónica clásica para escuchar a bajo nivel."
                }
                PluginType::BinauralDecoder => {
                    "Reproduzca audio espacial por auriculares mediante una HRTF."
                }
                PluginType::Convolution => {
                    "Aplique una respuesta al impulso con convolución FFT de baja latencia."
                }
                PluginType::LoudnessMonitor => {
                    "Mida sonoridad de programa, picos y rango de sonoridad."
                }
                PluginType::SpectrumAnalyzer => {
                    "Muestre el espectro en tiempo real sin alterar el audio."
                }
                PluginType::ChannelMuteSolo => "Silencie, aísle y ajuste canales individuales.",
                PluginType::Matrix => "Enrute y mezcle canales con una matriz configurable.",
                PluginType::XTC => {
                    "Reduzca la diafonía de altavoces para una posición de escucha precisa."
                }
                PluginType::Denoiser => {
                    "Reduzca ruido de fondo estable mediante proceso espectral."
                }
                PluginType::Declick => "Detecte y repare clics breves en el dominio temporal.",
                PluginType::HissReducer => "Reduzca siseo de alta frecuencia de banda ancha.",
                PluginType::SpeechDenoiser => "Suprima ruido en voz mediante el modelo RNNoise.",
                PluginType::Pnd => "Corrija la deriva de tono conservando la duración.",
                PluginType::ABCompare => "Compare dos rutas de proceso con conmutación igualada.",
                PluginType::Crossover => "Divida canales en bandas para altavoces.",
                PluginType::BandSplit => "Separe una señal en bandas enrutables por separado.",
                PluginType::BandMerge => "Recombine bandas compatibles en una señal.",
                PluginType::Downmix => "Reduzca audio multicanal a menos canales de salida.",
                PluginType::MonoToStereo => "Cree una salida estéreo desde una entrada mono.",
                PluginType::Crossfeed => {
                    "Mezcle canales de auriculares para aproximar la escucha con altavoces."
                }
                PluginType::Delay => "Retrase canales para ajustar tiempo y alineación.",
                PluginType::Aec => "Cancele eco acústico a partir de una señal de referencia.",
                PluginType::Beamformer => {
                    "Combine canales de micrófono para una captación direccional."
                }
                PluginType::AmbisonicsDecoder => {
                    "Decodifique Ambisonics de primer orden para altavoces o auriculares."
                }
                PluginType::StereoImager => {
                    "Ajuste la anchura estéreo en bandas de frecuencia independientes."
                }
                PluginType::DeEsser => "Reduzca sibilancia agresiva en voz y canto.",
                PluginType::TransientShaper => {
                    "Ajuste el ataque y el sostenimiento de los transitorios."
                }
                PluginType::Saturation => {
                    "Añada color armónico controlado con saturación o excitación."
                }
                PluginType::AnalogEq => {
                    "Modele el tono con un ecualizador de tres bandas de estilo analógico."
                }
                PluginType::AnalogLimiter => {
                    "Limite los picos con un modelo analógico y controles de salida."
                }
                PluginType::AnalogCompressor => {
                    "Controle la dinámica con un compresor analógico y controles de color."
                }
                PluginType::DynamicEq => {
                    "Aplique compresión y expansión selectivas por frecuencia."
                }
                PluginType::LinearPhaseEq => {
                    "Aplique EQ paramétrica como FIR de fase lineal o mínima."
                }
                PluginType::SpectralCompressor => {
                    "Controle la dinámica por separado en cada bin FFT."
                }
                PluginType::External => {
                    "Aloje un efecto de audio de terceros detectado en un proceso aislado."
                }
            },
        }
    }

    #[must_use]
    pub fn label(self, label: &'static str) -> &'static str {
        let translations = match self.language {
            Language::Pseudo => return pseudo_static(label),
            Language::English => return label,
            Language::French => FRENCH_PLUGIN_LABELS,
            Language::German => GERMAN_PLUGIN_LABELS,
            Language::Spanish => SPANISH_PLUGIN_LABELS,
        };

        translations
            .iter()
            .find_map(|(source, translation)| (*source == label).then_some(*translation))
            .unwrap_or(label)
    }

    #[must_use]
    pub fn editor_too_narrow(self) -> &'static str {
        match self.language {
            Language::English => "The editor is too narrow. Widen the window or reduce UI zoom.",
            Language::French => {
                "L’éditeur est trop étroit. Agrandissez la fenêtre ou réduisez le zoom de l’interface."
            }
            Language::German => {
                "Der Editor ist zu schmal. Verbreitern Sie das Fenster oder verkleinern Sie den UI-Zoom."
            }
            Language::Spanish => {
                "El editor es demasiado estrecho. Amplíe la ventana o reduzca el zoom de la interfaz."
            }
            Language::Pseudo => {
                pseudo_static("The editor is too narrow. Widen the window or reduce UI zoom.")
            }
        }
    }

    #[doc(hidden)]
    #[must_use]
    pub fn has_localized_label(self, label: &str) -> bool {
        let translations = match self.language {
            Language::Pseudo | Language::English => return true,
            Language::French => FRENCH_PLUGIN_LABELS,
            Language::German => GERMAN_PLUGIN_LABELS,
            Language::Spanish => SPANISH_PLUGIN_LABELS,
        };

        translations
            .iter()
            .find_map(|(source, translation)| (*source == label).then_some(*translation))
            .is_some_and(|translation| !translation.trim().is_empty())
    }
}

const FRENCH_PLUGIN_LABELS: &[(&str, &str)] = &[
    ("Surround Input & Bass", "Entrée surround et basses"),
    (
        "Derived bass retains full-range mains. Managed bass uses LFE as the subwoofer feed; disable downstream bass management for these channels. Summed bass can exceed digital headroom.",
        "Les basses dérivées conservent les enceintes principales pleine bande. Les basses gérées utilisent le LFE comme sortie caisson ; désactivez la gestion des basses en aval pour ces canaux. La somme des basses peut dépasser la marge numérique.",
    ),
    (
        "Change-only tracking: no fixed reference pitch.",
        "Suivi des variations : aucune hauteur de référence fixe.",
    ),
    (
        "Fixed-reference pitch correction.",
        "Correction de hauteur avec référence fixe.",
    ),
    ("FORMANTS", "FORMANTS"),
    ("Modulation & diffusion", "Modulation et diffusion"),
    ("Knee & response", "Coude et réponse"),
    ("Knee & detection", "Coude et détection"),
    ("Soft Knee", "Coude progressif"),
    ("ISP Limit", "Limitation inter-échantillons"),
    ("Feed Forward", "Détection en amont"),
    ("Timing detail", "Détails temporels"),
    ("Output leveling", "Ajustement du niveau de sortie"),
    ("Auto Makeup", "Compensation automatique"),
    ("Measured Auto Makeup", "Compensation automatique mesurée"),
    ("Hold & lookahead", "Maintien et anticipation"),
    ("Timing & lookahead", "Temporisation et anticipation"),
    ("Dual Release", "Relâchement à deux temps"),
    ("Detector & linking", "Détecteur et liaison"),
    ("Knee & hysteresis", "Coude et hystérésis"),
    ("CONFIG", "CONFIGURATION"),
    ("PRIMARY", "PRINCIPAL"),
    ("On", "Activé"),
    ("Off", "Désactivé"),
    ("Makeup Gain", "Gain de compensation"),
    ("Link Channels", "Lier les canaux"),
    ("Linked", "Liés"),
    ("Unlinked", "Indépendants"),
    ("SETUP", "CONFIGURATION"),
    ("CHANNELS", "CANAUX"),
    ("GLOBAL", "GLOBAL"),
    ("DYNAMICS", "DYNAMIQUE"),
    ("TIMING", "TEMPORISATION"),
    ("OUTPUT", "SORTIE"),
    ("Primary", "Principal"),
    ("Spatial", "Spatial"),
    ("Bass & Output", "Graves et sortie"),
    ("Output", "Sortie"),
    ("LFE & Bass", "LFE et graves"),
    ("SubHarmonic", "Sous-harmonique"),
    ("Low Latency", "Faible latence"),
    ("Bypass All", "Tout contourner"),
    ("Bypass Decorr", "Contourner la décorrélation"),
    ("Bypass Trans", "Contourner les transitoires"),
    ("ML Detect", "Détection ML"),
    ("Multi Source", "Multi-source"),
    ("Binaural", "Binaural"),
    ("Auto Gain", "Gain automatique"),
    ("Dialogue", "Dialogue"),
    ("Ambient", "Ambiance"),
    ("Height", "Hauteur"),
    ("HR Direct", "Direct HR"),
    ("Decorrelation", "Décorrélation"),
    ("Analysis", "Analyse"),
    ("Diagnostic", "Diagnostic"),
    ("Source Extraction", "Extraction des sources"),
    ("Bands", "Bandes"),
    ("Response", "Réponse"),
    ("Band", "Bande"),
    ("live GR", "GR en direct"),
    (
        "Impulse response selected",
        "Réponse impulsionnelle sélectionnée",
    ),
    (
        "Choose or drop an impulse-response WAV file",
        "Choisissez ou déposez un fichier WAV de réponse impulsionnelle",
    ),
    (
        "Use the file picker below to load an IR",
        "Utilisez le sélecteur ci-dessous pour charger une RI",
    ),
    ("Distance", "Distance"),
    ("Angle", "Angle"),
    ("Head offset", "Décalage de tête"),
    ("Yaw", "Lacet"),
    ("Thresh", "Seuil"),
    ("Ratio", "Rapport"),
    ("Attack", "Attaque"),
    ("Release", "Relâchement"),
    ("Mix", "Mixage"),
    ("Freq", "Fréq."),
    ("Gain", "Gain"),
    ("Active", "Actif"),
    ("Solo", "Solo"),
    ("Q", "Q"),
    ("Mono", "Mono"),
    ("Left", "Gauche"),
    ("Right", "Droite"),
    ("Ch", "Can."),
    ("Enabled", "Activé"),
    ("Bypassed", "Contourné"),
    ("SOFA loaded", "SOFA chargé"),
    ("Select a SOFA file", "Sélectionner un fichier SOFA"),
    ("Dim Gain", "Gain d’atténuation"),
    ("Fade Time", "Durée du fondu"),
    ("Knee", "Coude"),
    ("Link", "Lier"),
    ("Bins", "Bins"),
    ("Min Hz", "Hz min."),
    ("Max Hz", "Hz max."),
    ("Smooth", "Lissage"),
    ("AutoGain", "Gain automatique"),
    ("Bypass", "Contourner"),
    ("Link Amt", "Quantité de liaison"),
    ("Link Ch", "Lier les canaux"),
    ("Lookahead", "Anticipation"),
    ("M/S Mode", "Mode M/S"),
    ("Preset", "Préréglage"),
    ("SC Tilt", "Pente du sidechain"),
    ("XOver 1", "Coupure 1"),
    ("XOver 2", "Coupure 2"),
    ("XOver 3", "Coupure 3"),
    ("XOver 4", "Coupure 4"),
    ("AG Max", "Gain auto max."),
    ("AG Smooth", "Lissage du gain auto"),
    ("Amb Boost", "Renfort d’ambiance"),
    ("Bandpass", "Passe-bande"),
    ("Bleed", "Fuite"),
    ("Boost", "Renfort"),
    ("Centroid", "Centroïde"),
    ("Coherence", "Cohérence"),
    ("Density", "Densité"),
    ("Dir Leak", "Fuite directionnelle"),
    ("Duration", "Durée"),
    ("Top Gain", "Gain hauteur"),
    ("HF Cap", "Limite des aigus"),
    ("LFE Cut", "Coupure LFE"),
    ("LFE Gain", "Gain LFE"),
    ("LFO Rate", "Vitesse du LFO"),
    ("Rear Boost", "Renfort arrière"),
    ("Reflection", "Réflexion"),
    ("Safety", "Sécurité"),
    ("Sharpen", "Accentuation"),
    ("Threshold", "Seuil"),
    ("Range", "Plage"),
    ("Hyst", "Hystérésis"),
    ("Hold", "Maintien"),
    ("Makeup", "Compensation"),
    ("Trans Red", "Réduction des transitoires"),
    ("Variance", "Variance"),
    ("Voice Hi", "Voix haute"),
    ("Voice Lo", "Voix basse"),
    ("Weight", "Pondération"),
    ("Advanced", "Avancé"),
    ("Cancel Learn", "Annuler l’apprentissage"),
    ("Clear Profile", "Effacer le profil"),
    ("Custom", "Personnalisé"),
    ("Frequency (Hz)", "Fréquence (Hz)"),
    ("Learn Noise", "Apprendre le bruit"),
    ("Matrix preset", "Préréglage matrice"),
    ("Polarity", "Polarité"),
    ("Ref channel", "Canal de référence"),
    ("Route", "Route"),
    ("Target response", "Réponse cible"),
    ("Value unavailable", "Valeur indisponible"),
    (
        "Off silences the route; On starts at 0 dB. Alt+wheel adjusts gain; double-click a cell to clear it.",
        "Off coupe la route ; On démarre à 0 dB. Alt+molette ajuste le gain ; double-cliquez sur une cellule pour l’effacer.",
    ),
];

const GERMAN_PLUGIN_LABELS: &[(&str, &str)] = &[
    ("Surround Input & Bass", "Surround-Eingang & Bass"),
    (
        "Derived bass retains full-range mains. Managed bass uses LFE as the subwoofer feed; disable downstream bass management for these channels. Summed bass can exceed digital headroom.",
        "Abgeleiteter Bass behält Vollbereichs-Hauptkanäle bei. Verwalteter Bass nutzt den LFE als Subwoofer-Signal; deaktivieren Sie nachgeschaltetes Bassmanagement für diese Kanäle. Summierter Bass kann den digitalen Headroom überschreiten.",
    ),
    (
        "Change-only tracking: no fixed reference pitch.",
        "Änderungsverfolgung: keine feste Referenztonhöhe.",
    ),
    (
        "Fixed-reference pitch correction.",
        "Tonhöhenkorrektur mit fester Referenz.",
    ),
    ("FORMANTS", "FORMANTEN"),
    ("Modulation & diffusion", "Modulation und Diffusion"),
    ("Knee & response", "Knie und Ansprechverhalten"),
    ("Knee & detection", "Knie und Erkennung"),
    ("Soft Knee", "Weiches Knie"),
    ("ISP Limit", "Intersample-Begrenzung"),
    ("Feed Forward", "Vorwärtsregelung"),
    ("Timing detail", "Zeitverhalten im Detail"),
    ("Output leveling", "Ausgangspegelanpassung"),
    ("Auto Makeup", "Automatische Pegelanpassung"),
    (
        "Measured Auto Makeup",
        "Gemessene automatische Pegelanpassung",
    ),
    ("Hold & lookahead", "Haltezeit und Vorausschau"),
    ("Timing & lookahead", "Zeitverhalten und Vorausschau"),
    ("Dual Release", "Zweistufige Rücklaufzeit"),
    ("Detector & linking", "Detektor und Kopplung"),
    ("Knee & hysteresis", "Knie und Hysterese"),
    ("CONFIG", "KONFIGURATION"),
    ("PRIMARY", "HAUPTEINSTELLUNGEN"),
    ("On", "Ein"),
    ("Off", "Aus"),
    ("Makeup Gain", "Aufholverstärkung"),
    ("Link Channels", "Kanäle koppeln"),
    ("Linked", "Gekoppelt"),
    ("Unlinked", "Unabhängig"),
    ("SETUP", "EINRICHTUNG"),
    ("CHANNELS", "KANÄLE"),
    ("GLOBAL", "GLOBAL"),
    ("DYNAMICS", "DYNAMIK"),
    ("TIMING", "ZEITVERHALTEN"),
    ("OUTPUT", "AUSGANG"),
    ("Primary", "Primär"),
    ("Spatial", "Räumlich"),
    ("Bass & Output", "Bass und Ausgang"),
    ("Output", "Ausgang"),
    ("LFE & Bass", "LFE und Bass"),
    ("SubHarmonic", "Subharmonisch"),
    ("Low Latency", "Niedrige Latenz"),
    ("Bypass All", "Alles umgehen"),
    ("Bypass Decorr", "Dekorrelation umgehen"),
    ("Bypass Trans", "Transienten umgehen"),
    ("ML Detect", "ML-Erkennung"),
    ("Multi Source", "Mehrquellen"),
    ("Binaural", "Binaural"),
    ("Auto Gain", "Auto-Gain"),
    ("Dialogue", "Dialog"),
    ("Ambient", "Ambiente"),
    ("Height", "Höhe"),
    ("HR Direct", "HR direkt"),
    ("Decorrelation", "Dekorrelation"),
    ("Analysis", "Analyse"),
    ("Diagnostic", "Diagnose"),
    ("Source Extraction", "Quellenextraktion"),
    ("Bands", "Bänder"),
    ("Response", "Antwort"),
    ("Band", "Band"),
    ("live GR", "Live-GR"),
    ("Impulse response selected", "Impulsantwort ausgewählt"),
    (
        "Choose or drop an impulse-response WAV file",
        "Wählen Sie eine WAV-Impulsantwort oder ziehen Sie sie hierher",
    ),
    (
        "Use the file picker below to load an IR",
        "Laden Sie eine Impulsantwort mit dem Dateiauswahldialog unten",
    ),
    ("Distance", "Abstand"),
    ("Angle", "Winkel"),
    ("Head offset", "Kopfoffset"),
    ("Yaw", "Gierwinkel"),
    ("Thresh", "Schwelle"),
    ("Ratio", "Verhältnis"),
    ("Attack", "Attack"),
    ("Release", "Release"),
    ("Mix", "Mischung"),
    ("Freq", "Freq."),
    ("Gain", "Pegel"),
    ("Active", "Aktiv"),
    ("Solo", "Solo"),
    ("Q", "Q"),
    ("Mono", "Mono"),
    ("Left", "Links"),
    ("Right", "Rechts"),
    ("Ch", "Kan."),
    ("Enabled", "Aktiviert"),
    ("Bypassed", "Umgangen"),
    ("SOFA loaded", "SOFA geladen"),
    ("Select a SOFA file", "SOFA-Datei auswählen"),
    ("Dim Gain", "Absenkungspegel"),
    ("Fade Time", "Überblendzeit"),
    ("Knee", "Knie"),
    ("Link", "Koppeln"),
    ("Bins", "Bins"),
    ("Min Hz", "Min. Hz"),
    ("Max Hz", "Max. Hz"),
    ("Smooth", "Glättung"),
    ("AutoGain", "Auto-Gain"),
    ("Bypass", "Bypass"),
    ("Link Amt", "Kopplungsanteil"),
    ("Link Ch", "Kanäle koppeln"),
    ("Lookahead", "Vorausschau"),
    ("M/S Mode", "M/S-Modus"),
    ("Preset", "Preset"),
    ("SC Tilt", "Sidechain-Neigung"),
    ("XOver 1", "Trennfrequenz 1"),
    ("XOver 2", "Trennfrequenz 2"),
    ("XOver 3", "Trennfrequenz 3"),
    ("XOver 4", "Trennfrequenz 4"),
    ("AG Max", "Auto-Gain max."),
    ("AG Smooth", "Auto-Gain-Glättung"),
    ("Amb Boost", "Ambiente-Anhebung"),
    ("Bandpass", "Bandpass"),
    ("Bleed", "Übersprechen"),
    ("Boost", "Anhebung"),
    ("Centroid", "Zentroid"),
    ("Coherence", "Kohärenz"),
    ("Density", "Dichte"),
    ("Dir Leak", "Richtungsleck"),
    ("Duration", "Dauer"),
    ("Top Gain", "Höhenkanal-Pegel"),
    ("HF Cap", "Höhenbegrenzung"),
    ("LFE Cut", "LFE-Trennung"),
    ("LFE Gain", "LFE-Pegel"),
    ("LFO Rate", "LFO-Rate"),
    ("Rear Boost", "Rückkanal-Anhebung"),
    ("Reflection", "Reflexion"),
    ("Safety", "Sicherheit"),
    ("Sharpen", "Schärfung"),
    ("Threshold", "Schwelle"),
    ("Range", "Bereich"),
    ("Hyst", "Hysterese"),
    ("Hold", "Haltezeit"),
    ("Makeup", "Aufholverstärkung"),
    ("Trans Red", "Transientenreduktion"),
    ("Variance", "Varianz"),
    ("Voice Hi", "Stimme hoch"),
    ("Voice Lo", "Stimme tief"),
    ("Weight", "Gewichtung"),
    ("Advanced", "Erweitert"),
    ("Cancel Learn", "Lernen abbrechen"),
    ("Clear Profile", "Profil löschen"),
    ("Custom", "Benutzerdefiniert"),
    ("Frequency (Hz)", "Frequenz (Hz)"),
    ("Learn Noise", "Rauschen lernen"),
    ("Matrix preset", "Matrix-Preset"),
    ("Polarity", "Polarität"),
    ("Ref channel", "Referenzkanal"),
    ("Route", "Route"),
    ("Target response", "Zielantwort"),
    ("Value unavailable", "Wert nicht verfügbar"),
    (
        "Off silences the route; On starts at 0 dB. Alt+wheel adjusts gain; double-click a cell to clear it.",
        "Aus schaltet die Route stumm; Ein startet bei 0 dB. Alt+Mausrad stellt den Gain ein; Doppelklick auf eine Zelle löscht sie.",
    ),
];

const SPANISH_PLUGIN_LABELS: &[(&str, &str)] = &[
    ("Surround Input & Bass", "Entrada surround y graves"),
    (
        "Derived bass retains full-range mains. Managed bass uses LFE as the subwoofer feed; disable downstream bass management for these channels. Summed bass can exceed digital headroom.",
        "Los graves derivados mantienen los canales principales de rango completo. Los graves gestionados usan el LFE como señal del subwoofer; desactive la gestión de graves posterior para estos canales. Los graves sumados pueden superar el margen digital.",
    ),
    (
        "Change-only tracking: no fixed reference pitch.",
        "Seguimiento de cambios: sin tono de referencia fijo.",
    ),
    (
        "Fixed-reference pitch correction.",
        "Corrección de tono con referencia fija.",
    ),
    ("FORMANTS", "FORMANTES"),
    ("Modulation & diffusion", "Modulación y difusión"),
    ("Knee & response", "Codo y respuesta"),
    ("Knee & detection", "Codo y detección"),
    ("Soft Knee", "Codo suave"),
    ("ISP Limit", "Limitación entre muestras"),
    ("Feed Forward", "Detección anticipada"),
    ("Timing detail", "Detalles temporales"),
    ("Output leveling", "Ajuste del nivel de salida"),
    ("Auto Makeup", "Compensación automática"),
    ("Measured Auto Makeup", "Compensación automática medida"),
    ("Hold & lookahead", "Retención y anticipación"),
    ("Timing & lookahead", "Temporización y anticipación"),
    ("Dual Release", "Relajación de dos etapas"),
    ("Detector & linking", "Detector y enlace"),
    ("Knee & hysteresis", "Codo e histéresis"),
    ("CONFIG", "CONFIGURACIÓN"),
    ("PRIMARY", "PRINCIPAL"),
    ("On", "Activado"),
    ("Off", "Desactivado"),
    ("Makeup Gain", "Ganancia de compensación"),
    ("Link Channels", "Vincular canales"),
    ("Linked", "Vinculados"),
    ("Unlinked", "Independientes"),
    ("SETUP", "CONFIGURACIÓN"),
    ("CHANNELS", "CANALES"),
    ("GLOBAL", "GLOBAL"),
    ("DYNAMICS", "DINÁMICA"),
    ("TIMING", "TIEMPOS"),
    ("OUTPUT", "SALIDA"),
    ("Primary", "Principal"),
    ("Spatial", "Espacial"),
    ("Bass & Output", "Graves y salida"),
    ("Output", "Salida"),
    ("LFE & Bass", "LFE y graves"),
    ("SubHarmonic", "Subarmónico"),
    ("Low Latency", "Baja latencia"),
    ("Bypass All", "Omitir todo"),
    ("Bypass Decorr", "Omitir descorrelación"),
    ("Bypass Trans", "Omitir transitorios"),
    ("ML Detect", "Detección ML"),
    ("Multi Source", "Multifuente"),
    ("Binaural", "Binaural"),
    ("Auto Gain", "Ganancia automática"),
    ("Dialogue", "Diálogo"),
    ("Ambient", "Ambiente"),
    ("Height", "Altura"),
    ("HR Direct", "HR directo"),
    ("Decorrelation", "Descorrelación"),
    ("Analysis", "Análisis"),
    ("Diagnostic", "Diagnóstico"),
    ("Source Extraction", "Extracción de fuentes"),
    ("Bands", "Bandas"),
    ("Response", "Respuesta"),
    ("Band", "Banda"),
    ("live GR", "GR en directo"),
    (
        "Impulse response selected",
        "Respuesta al impulso seleccionada",
    ),
    (
        "Choose or drop an impulse-response WAV file",
        "Elija o suelte un archivo WAV de respuesta al impulso",
    ),
    (
        "Use the file picker below to load an IR",
        "Use el selector de archivos para cargar una RI",
    ),
    ("Distance", "Distancia"),
    ("Angle", "Ángulo"),
    ("Head offset", "Desplazamiento de cabeza"),
    ("Yaw", "Guiñada"),
    ("Thresh", "Umbral"),
    ("Ratio", "Relación"),
    ("Attack", "Ataque"),
    ("Release", "Liberación"),
    ("Mix", "Mezcla"),
    ("Freq", "Frec."),
    ("Gain", "Ganancia"),
    ("Active", "Activo"),
    ("Solo", "Solo"),
    ("Q", "Q"),
    ("Mono", "Mono"),
    ("Left", "Izquierda"),
    ("Right", "Derecha"),
    ("Ch", "Can."),
    ("Enabled", "Activado"),
    ("Bypassed", "Omitido"),
    ("SOFA loaded", "SOFA cargado"),
    ("Select a SOFA file", "Seleccionar un archivo SOFA"),
    ("Dim Gain", "Ganancia de atenuación"),
    ("Fade Time", "Duración del fundido"),
    ("Knee", "Codo"),
    ("Link", "Vincular"),
    ("Bins", "Bins"),
    ("Min Hz", "Hz mín."),
    ("Max Hz", "Hz máx."),
    ("Smooth", "Suavizado"),
    ("AutoGain", "Ganancia automática"),
    ("Bypass", "Omitir"),
    ("Link Amt", "Cantidad de vínculo"),
    ("Link Ch", "Vincular canales"),
    ("Lookahead", "Anticipación"),
    ("M/S Mode", "Modo M/S"),
    ("Preset", "Preajuste"),
    ("SC Tilt", "Inclinación del sidechain"),
    ("XOver 1", "Cruce 1"),
    ("XOver 2", "Cruce 2"),
    ("XOver 3", "Cruce 3"),
    ("XOver 4", "Cruce 4"),
    ("AG Max", "Ganancia aut. máx."),
    ("AG Smooth", "Suavizado de ganancia aut."),
    ("Amb Boost", "Refuerzo de ambiente"),
    ("Bandpass", "Paso de banda"),
    ("Bleed", "Fuga"),
    ("Boost", "Refuerzo"),
    ("Centroid", "Centroide"),
    ("Coherence", "Coherencia"),
    ("Density", "Densidad"),
    ("Dir Leak", "Fuga direccional"),
    ("Duration", "Duración"),
    ("Top Gain", "Ganancia de altura"),
    ("HF Cap", "Límite de agudos"),
    ("LFE Cut", "Corte LFE"),
    ("LFE Gain", "Ganancia LFE"),
    ("LFO Rate", "Velocidad LFO"),
    ("Rear Boost", "Refuerzo trasero"),
    ("Reflection", "Reflexión"),
    ("Safety", "Seguridad"),
    ("Sharpen", "Realce"),
    ("Threshold", "Umbral"),
    ("Range", "Rango"),
    ("Hyst", "Histéresis"),
    ("Hold", "Retención"),
    ("Makeup", "Compensación"),
    ("Trans Red", "Reducción de transitorios"),
    ("Variance", "Varianza"),
    ("Voice Hi", "Voz alta"),
    ("Voice Lo", "Voz baja"),
    ("Weight", "Peso"),
    ("Advanced", "Avanzado"),
    ("Cancel Learn", "Cancelar aprendizaje"),
    ("Clear Profile", "Borrar perfil"),
    ("Custom", "Personalizado"),
    ("Frequency (Hz)", "Frecuencia (Hz)"),
    ("Learn Noise", "Aprender ruido"),
    ("Matrix preset", "Preajuste de matriz"),
    ("Polarity", "Polaridad"),
    ("Ref channel", "Canal de referencia"),
    ("Route", "Ruta"),
    ("Target response", "Respuesta objetivo"),
    ("Value unavailable", "Valor no disponible"),
    (
        "Off silences the route; On starts at 0 dB. Alt+wheel adjusts gain; double-click a cell to clear it.",
        "Off silencia la ruta; On empieza en 0 dB. Alt+rueda ajusta la ganancia; doble clic en una celda para borrarla.",
    ),
];

#[derive(Debug, Clone, Copy)]
pub struct ExternalPluginWorkerTranslations {
    pub status: &'static str,
    pub running: &'static str,
    pub stopped: &'static str,
    pub exited: &'static str,
    pub unknown: &'static str,
    pub starts: &'static str,
    pub exits: &'static str,
    pub launch_failures: &'static str,
    pub timeouts: &'static str,
    pub process_failures: &'static str,
    pub sequence_errors: &'static str,
    pub history: &'static str,
    pub sandbox: &'static str,
    pub sandbox_enforced: &'static str,
    pub sandbox_disabled: &'static str,
    pub sandbox_unsupported: &'static str,
    pub sandbox_backend_unknown: &'static str,
    pub sandbox_linux_landlock: &'static str,
    pub sandbox_macos_app_sandbox: &'static str,
    pub sandbox_macos_process: &'static str,
    pub sandbox_windows_process: &'static str,
    pub sandbox_windows_appcontainer: &'static str,
}

impl ExternalPluginWorkerTranslations {
    #[must_use]
    pub fn event_label(
        self,
        event: Option<&sotf_audio::engine::IsolatedExternalPluginWorkerEvent>,
    ) -> String {
        use sotf_audio::engine::IsolatedExternalPluginWorkerEvent;
        match event {
            Some(IsolatedExternalPluginWorkerEvent::AlreadyRunning) => self.running.to_string(),
            Some(IsolatedExternalPluginWorkerEvent::Started { pid }) => {
                format!("{} (PID {pid})", self.running)
            }
            Some(IsolatedExternalPluginWorkerEvent::Exited { exit_code }) => exit_code.map_or_else(
                || self.exited.to_string(),
                |code| format!("{} ({code})", self.exited),
            ),
            Some(IsolatedExternalPluginWorkerEvent::NotRunning) => self.stopped.to_string(),
            None => self.unknown.to_string(),
        }
    }

    #[must_use]
    pub fn counters(
        self,
        status: &sotf_audio::engine::IsolatedExternalPluginWorkerStatus,
    ) -> String {
        format!(
            "{} · {}: {} · {}: {} · {}: {} · {}: {} · {}: {} · {}: {}",
            self.history,
            self.starts,
            status.worker_start_count,
            self.exits,
            status.worker_exit_count,
            self.launch_failures,
            status.worker_launch_failure_count,
            self.timeouts,
            status.block_timeout_count,
            self.process_failures,
            status.block_worker_failure_count,
            self.sequence_errors,
            status.block_wrong_sequence_count,
        )
    }

    #[must_use]
    pub fn sandbox_label(
        self,
        status: &sotf_audio::engine::IsolatedExternalPluginWorkerStatus,
    ) -> String {
        use sotf_audio::engine::{
            IsolatedExternalPluginSandboxBackend, IsolatedExternalPluginSandboxStatus,
        };
        let sandbox_status = match status.sandbox_status {
            IsolatedExternalPluginSandboxStatus::Unknown => self.unknown,
            IsolatedExternalPluginSandboxStatus::Disabled => self.sandbox_disabled,
            IsolatedExternalPluginSandboxStatus::Enforced => self.sandbox_enforced,
            IsolatedExternalPluginSandboxStatus::Unsupported => self.sandbox_unsupported,
        };
        let backend = match status.sandbox_backend {
            IsolatedExternalPluginSandboxBackend::Unknown => self.sandbox_backend_unknown,
            IsolatedExternalPluginSandboxBackend::LinuxLandlock => self.sandbox_linux_landlock,
            IsolatedExternalPluginSandboxBackend::MacosAppSandboxHelper => {
                self.sandbox_macos_app_sandbox
            }
            IsolatedExternalPluginSandboxBackend::MacosProcessIsolation => {
                self.sandbox_macos_process
            }
            IsolatedExternalPluginSandboxBackend::WindowsProcessIsolation => {
                self.sandbox_windows_process
            }
            IsolatedExternalPluginSandboxBackend::WindowsAppContainerWorker => {
                self.sandbox_windows_appcontainer
            }
        };
        format!("{}: {} ({backend})", self.sandbox, sandbox_status)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ExternalPluginSettingsTranslations {
    pub title: &'static str,
    pub activate: &'static str,
    pub scan: &'static str,
    pub activating: &'static str,
    pub scanning: &'static str,
    pub runtime_access: &'static str,
    pub enabled: &'static str,
    pub disabled: &'static str,
    pub import_grants: &'static str,
    pub media_roots: &'static str,
    pub protected_import_roots: &'static str,
    pub runtime_error: &'static str,
    pub scan_error: &'static str,
    pub results: &'static str,
    pub loadable: &'static str,
    pub discovered: &'static str,
    pub unsupported: &'static str,
    pub none_found: &'static str,
    pub more_results: &'static str,
    pub path: &'static str,
    pub channels: &'static str,
    pub isolated: &'static str,
    pub add_to_rack: &'static str,
    pub added_to_rack: &'static str,
    pub add_error: &'static str,
    pub instruments_unsupported: &'static str,
    pub parameters_unavailable: &'static str,
    pub saved_state: &'static str,
    pub host_diagnostic: &'static str,
    pub worker: ExternalPluginWorkerTranslations,
}

impl ExternalPluginSettingsTranslations {
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                title: "External Plugins",
                activate: "Activate External Plugins",
                scan: "Scan External Plugins",
                activating: "Activating…",
                scanning: "Scanning…",
                runtime_access: "Runtime external access",
                enabled: "Enabled",
                disabled: "Disabled",
                import_grants: "Import grants",
                media_roots: "Media roots",
                protected_import_roots: "Protected import roots",
                runtime_error: "Runtime policy error",
                scan_error: "Plugin scan error",
                results: "Scan results",
                loadable: "Loadable",
                discovered: "Discovered",
                unsupported: "Unsupported by this build",
                none_found: "No external plugins found in standard locations.",
                more_results: "Additional results",
                path: "Path",
                channels: "Channels",
                isolated: "Isolated worker",
                add_to_rack: "Add to rack",
                added_to_rack: "Added to rack",
                add_error: "Could not add plugin",
                instruments_unsupported: "Instruments are not supported in the audio rack",
                parameters_unavailable: "This hosting backend does not expose editable parameters yet.",
                saved_state: "Saved state bytes",
                host_diagnostic: "Plugin host diagnostic",
                worker: ExternalPluginWorkerTranslations {
                    status: "Worker status",
                    running: "Running",
                    stopped: "Not running",
                    exited: "Exited",
                    unknown: "Awaiting status",
                    starts: "Starts",
                    exits: "Exits",
                    launch_failures: "Launch failures",
                    timeouts: "Block timeouts",
                    process_failures: "Processing failures",
                    sequence_errors: "Sequence errors",
                    history: "History",
                    sandbox: "Sandbox",
                    sandbox_enforced: "Enforced",
                    sandbox_disabled: "Disabled",
                    sandbox_unsupported: "Unsupported",
                    sandbox_backend_unknown: "Unknown backend",
                    sandbox_linux_landlock: "Linux Landlock isolation",
                    sandbox_macos_app_sandbox: "macOS App Sandbox helper",
                    sandbox_macos_process: "macOS process isolation",
                    sandbox_windows_process: "Windows process isolation",
                    sandbox_windows_appcontainer: "Windows AppContainer worker",
                },
            },
            Language::French => Self {
                title: "Modules externes",
                activate: "Activer les modules externes",
                scan: "Analyser les modules externes",
                activating: "Activation…",
                scanning: "Analyse…",
                runtime_access: "Accès externe à l’exécution",
                enabled: "Activé",
                disabled: "Désactivé",
                import_grants: "Autorisations d’importation",
                media_roots: "Racines multimédias",
                protected_import_roots: "Racines d’importation protégées",
                runtime_error: "Erreur de politique d’exécution",
                scan_error: "Erreur d’analyse des modules",
                results: "Résultats de l’analyse",
                loadable: "Chargeable",
                discovered: "Détecté",
                unsupported: "Non pris en charge par cette version",
                none_found: "Aucun module externe trouvé dans les emplacements standard.",
                more_results: "Résultats supplémentaires",
                path: "Chemin",
                channels: "Canaux",
                isolated: "Processus isolé",
                add_to_rack: "Ajouter au rack",
                added_to_rack: "Ajouté au rack",
                add_error: "Impossible d’ajouter le module",
                instruments_unsupported: "Les instruments ne sont pas pris en charge dans le rack audio",
                parameters_unavailable: "Ce moteur d’hébergement n’expose pas encore de paramètres modifiables.",
                saved_state: "Octets d’état enregistrés",
                host_diagnostic: "Diagnostic de l’hôte de modules",
                worker: ExternalPluginWorkerTranslations {
                    status: "État du processus",
                    running: "En cours d’exécution",
                    stopped: "À l’arrêt",
                    exited: "Terminé",
                    unknown: "État en attente",
                    starts: "Démarrages",
                    exits: "Arrêts",
                    launch_failures: "Échecs de lancement",
                    timeouts: "Délais de bloc dépassés",
                    process_failures: "Échecs de traitement",
                    sequence_errors: "Erreurs de séquence",
                    history: "Historique",
                    sandbox: "Bac à sable",
                    sandbox_enforced: "Appliqué",
                    sandbox_disabled: "Désactivé",
                    sandbox_unsupported: "Non pris en charge",
                    sandbox_backend_unknown: "Moteur d’isolation inconnu",
                    sandbox_linux_landlock: "Isolement Linux Landlock",
                    sandbox_macos_app_sandbox: "Assistant App Sandbox macOS",
                    sandbox_macos_process: "Isolement de processus macOS",
                    sandbox_windows_process: "Isolement de processus Windows",
                    sandbox_windows_appcontainer: "Worker en conteneur d’applications Windows",
                },
            },
            Language::German => Self {
                title: "Externe Plugins",
                activate: "Externe Plugins aktivieren",
                scan: "Externe Plugins suchen",
                activating: "Aktivierung…",
                scanning: "Suche…",
                runtime_access: "Externer Laufzeitzugriff",
                enabled: "Aktiviert",
                disabled: "Deaktiviert",
                import_grants: "Importfreigaben",
                media_roots: "Medienverzeichnisse",
                protected_import_roots: "Geschützte Importverzeichnisse",
                runtime_error: "Laufzeitrichtlinienfehler",
                scan_error: "Plugin-Suchfehler",
                results: "Suchergebnisse",
                loadable: "Ladbar",
                discovered: "Gefunden",
                unsupported: "Von diesem Build nicht unterstützt",
                none_found: "Keine externen Plugins an den Standardorten gefunden.",
                more_results: "Weitere Ergebnisse",
                path: "Pfad",
                channels: "Kanäle",
                isolated: "Isolierter Prozess",
                add_to_rack: "Zum Rack hinzufügen",
                added_to_rack: "Zum Rack hinzugefügt",
                add_error: "Plugin konnte nicht hinzugefügt werden",
                instruments_unsupported: "Instrumente werden im Audio-Rack nicht unterstützt",
                parameters_unavailable: "Dieses Hosting-Backend stellt noch keine bearbeitbaren Parameter bereit.",
                saved_state: "Gespeicherte Zustandsbytes",
                host_diagnostic: "Plugin-Host-Diagnose",
                worker: ExternalPluginWorkerTranslations {
                    status: "Worker-Status",
                    running: "Wird ausgeführt",
                    stopped: "Nicht aktiv",
                    exited: "Beendet",
                    unknown: "Status ausstehend",
                    starts: "Starts",
                    exits: "Beendigungen",
                    launch_failures: "Startfehler",
                    timeouts: "Block-Zeitüberschreitungen",
                    process_failures: "Verarbeitungsfehler",
                    sequence_errors: "Sequenzfehler",
                    history: "Verlauf",
                    sandbox: "Sandbox",
                    sandbox_enforced: "Erzwungen",
                    sandbox_disabled: "Deaktiviert",
                    sandbox_unsupported: "Nicht unterstützt",
                    sandbox_backend_unknown: "Unbekanntes Backend",
                    sandbox_linux_landlock: "Linux-Landlock-Isolierung",
                    sandbox_macos_app_sandbox: "macOS-App-Sandbox-Helfer",
                    sandbox_macos_process: "macOS-Prozessisolierung",
                    sandbox_windows_process: "Windows-Prozessisolierung",
                    sandbox_windows_appcontainer: "Windows-AppContainer-Worker",
                },
            },
            Language::Spanish => Self {
                title: "Complementos externos",
                activate: "Activar complementos externos",
                scan: "Buscar complementos externos",
                activating: "Activando…",
                scanning: "Buscando…",
                runtime_access: "Acceso externo en tiempo de ejecución",
                enabled: "Activado",
                disabled: "Desactivado",
                import_grants: "Permisos de importación",
                media_roots: "Raíces multimedia",
                protected_import_roots: "Raíces de importación protegidas",
                runtime_error: "Error de política de ejecución",
                scan_error: "Error al buscar complementos",
                results: "Resultados de la búsqueda",
                loadable: "Cargable",
                discovered: "Encontrado",
                unsupported: "No compatible con esta compilación",
                none_found: "No se encontraron complementos externos en las ubicaciones estándar.",
                more_results: "Resultados adicionales",
                path: "Ruta",
                channels: "Canales",
                isolated: "Proceso aislado",
                add_to_rack: "Añadir al rack",
                added_to_rack: "Añadido al rack",
                add_error: "No se pudo añadir el complemento",
                instruments_unsupported: "Los instrumentos no son compatibles con el rack de audio",
                parameters_unavailable: "Este motor de alojamiento aún no expone parámetros editables.",
                saved_state: "Bytes de estado guardados",
                host_diagnostic: "Diagnóstico del host de complementos",
                worker: ExternalPluginWorkerTranslations {
                    status: "Estado del proceso",
                    running: "En ejecución",
                    stopped: "Detenido",
                    exited: "Finalizado",
                    unknown: "Estado pendiente",
                    starts: "Inicios",
                    exits: "Finalizaciones",
                    launch_failures: "Fallos de inicio",
                    timeouts: "Tiempos de espera de bloque",
                    process_failures: "Fallos de procesamiento",
                    sequence_errors: "Errores de secuencia",
                    history: "Historial",
                    sandbox: "Entorno aislado",
                    sandbox_enforced: "Aplicado",
                    sandbox_disabled: "Desactivado",
                    sandbox_unsupported: "No compatible",
                    sandbox_backend_unknown: "Motor de aislamiento desconocido",
                    sandbox_linux_landlock: "Aislamiento Linux Landlock",
                    sandbox_macos_app_sandbox: "Ayudante de App Sandbox de macOS",
                    sandbox_macos_process: "Aislamiento de procesos de macOS",
                    sandbox_windows_process: "Aislamiento de procesos de Windows",
                    sandbox_windows_appcontainer: "Worker de Windows AppContainer",
                },
            },
        }
    }

    #[must_use]
    pub fn added_to_rack_message(self, plugin_name: &str) -> String {
        format!("{}: {plugin_name}", self.added_to_rack)
    }

    #[must_use]
    pub fn add_error_message(self, error: &str) -> String {
        format!("{}: {error}", self.add_error)
    }

    #[must_use]
    pub fn scan_results_message(self, count: usize) -> String {
        format!("{}: {count}", self.results)
    }

    #[must_use]
    pub fn runtime_enabled_message(self) -> String {
        format!("{}: {}", self.runtime_access, self.enabled)
    }

    #[must_use]
    pub fn runtime_error_message(self, error: &str) -> String {
        format!("{}: {error}", self.runtime_error)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LibraryFolderTranslations {
    pub access_problem: &'static str,
    pub retry: &'static str,
    pub remove_question: &'static str,
    pub remove_warning: &'static str,
    pub cancel: &'static str,
    pub confirm_remove: &'static str,
    pub not_found: &'static str,
    pub not_directory: &'static str,
    pub permission_denied: &'static str,
    pub unreadable: &'static str,
    pub scan_failed: &'static str,
    pub retry_scan: &'static str,
}

impl LibraryFolderTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                access_problem: "SOTF could not use that folder",
                retry: "Choose another folder",
                remove_question: "Remove this library folder?",
                remove_warning: "Tracks from this folder will be removed from the local library. The files on disk are not changed.",
                cancel: "Cancel",
                confirm_remove: "Remove folder",
                not_found: "The folder does not exist",
                not_directory: "The selected path is not a folder",
                permission_denied: "SOTF does not have permission to read this folder",
                unreadable: "SOTF could not read this folder",
                scan_failed: "Library scan failed",
                retry_scan: "Retry scan",
            },
            Language::French => Self {
                access_problem: "SOTF n’a pas pu utiliser ce dossier",
                retry: "Choisir un autre dossier",
                remove_question: "Retirer ce dossier de la bibliothèque ?",
                remove_warning: "Les pistes de ce dossier seront retirées de la bibliothèque locale. Les fichiers sur le disque ne seront pas modifiés.",
                cancel: "Annuler",
                confirm_remove: "Retirer le dossier",
                not_found: "Le dossier n’existe pas",
                not_directory: "Le chemin sélectionné n’est pas un dossier",
                permission_denied: "SOTF n’a pas l’autorisation de lire ce dossier",
                unreadable: "SOTF n’a pas pu lire ce dossier",
                scan_failed: "L’analyse de la bibliothèque a échoué",
                retry_scan: "Relancer l’analyse",
            },
            Language::German => Self {
                access_problem: "SOTF konnte diesen Ordner nicht verwenden",
                retry: "Anderen Ordner wählen",
                remove_question: "Diesen Bibliotheksordner entfernen?",
                remove_warning: "Titel aus diesem Ordner werden aus der lokalen Bibliothek entfernt. Dateien auf dem Datenträger bleiben unverändert.",
                cancel: "Abbrechen",
                confirm_remove: "Ordner entfernen",
                not_found: "Der Ordner ist nicht vorhanden",
                not_directory: "Der ausgewählte Pfad ist kein Ordner",
                permission_denied: "SOTF hat keine Berechtigung, diesen Ordner zu lesen",
                unreadable: "SOTF konnte diesen Ordner nicht lesen",
                scan_failed: "Bibliotheksscan fehlgeschlagen",
                retry_scan: "Scan wiederholen",
            },
            Language::Spanish => Self {
                access_problem: "SOTF no pudo usar esta carpeta",
                retry: "Elegir otra carpeta",
                remove_question: "¿Quitar esta carpeta de la biblioteca?",
                remove_warning: "Las pistas de esta carpeta se quitarán de la biblioteca local. Los archivos del disco no se modificarán.",
                cancel: "Cancelar",
                confirm_remove: "Quitar carpeta",
                not_found: "La carpeta no existe",
                not_directory: "La ruta seleccionada no es una carpeta",
                permission_denied: "SOTF no tiene permiso para leer esta carpeta",
                unreadable: "SOTF no pudo leer esta carpeta",
                scan_failed: "Falló el análisis de la biblioteca",
                retry_scan: "Reintentar el análisis",
            },
        }
    }

    #[must_use]
    pub fn access_error_message(
        self,
        error: &sotf_audio_player::LibraryDirectoryAccessError,
    ) -> String {
        let summary = match error {
            sotf_audio_player::LibraryDirectoryAccessError::NotFound(_) => self.not_found,
            sotf_audio_player::LibraryDirectoryAccessError::NotDirectory(_) => self.not_directory,
            sotf_audio_player::LibraryDirectoryAccessError::PermissionDenied(_) => {
                self.permission_denied
            }
            sotf_audio_player::LibraryDirectoryAccessError::Unreadable { .. } => self.unreadable,
        };
        format!("{summary}: {}", error.path().display())
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SettingsSurfaceTranslations {
    pub scanner_threads: &'static str,
    pub thread_count: &'static str,
    pub thread_count_description: &'static str,
    pub metadata_services: &'static str,
    pub musicbrainz_description: &'static str,
    pub musicbrainz: &'static str,
    pub metadata_search_enabled: &'static str,
    pub metadata_search_disabled: &'static str,
    pub enable_metadata_search: &'static str,
    pub disable_metadata_search: &'static str,
    pub metadata_save_failed: &'static str,
    pub anonymous: &'static str,
    pub credentials_saved: &'static str,
    pub anonymous_search_enabled: &'static str,
    pub miscellaneous: &'static str,
    pub max_cpu_cores: &'static str,
    pub max_cpu_cores_description: &'static str,
    pub cpu_cores_unit: &'static str,
    pub stable: &'static str,
    pub beta: &'static str,
    pub alpha: &'static str,
    pub external: ExternalPluginSettingsTranslations,
}

impl SettingsSurfaceTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                scanner_threads: "Scanner Threads",
                thread_count: "Thread Count",
                thread_count_description: "Number of threads for background scanning (waveform, Bliss, ReplayGain). Lower values reduce memory usage.",
                metadata_services: "Metadata Services",
                musicbrainz_description: "MusicBrainz search works without an account. Optional credentials are reserved for user-data features.",
                musicbrainz: "MusicBrainz",
                metadata_search_enabled: "Metadata search is enabled.",
                metadata_search_disabled: "Metadata search is disabled.",
                enable_metadata_search: "Enable metadata search",
                disable_metadata_search: "Disable metadata search",
                metadata_save_failed: "Could not save metadata preferences",
                anonymous: "Anonymous",
                credentials_saved: "Credentials saved",
                anonymous_search_enabled: "Metadata search does not require an account",
                miscellaneous: "Miscellaneous",
                max_cpu_cores: "Maximum CPU Cores",
                max_cpu_cores_description: "Limit how many CPU cores SOTF can use. Lower values leave more capacity for other applications.",
                cpu_cores_unit: "cores",
                stable: "Stable",
                beta: "Beta",
                alpha: "Alpha",
                external: ExternalPluginSettingsTranslations::for_language(Language::English),
            },
            Language::French => Self {
                scanner_threads: "Threads d’analyse",
                thread_count: "Nombre de threads",
                thread_count_description: "Nombre de threads pour l’analyse en arrière-plan (forme d’onde, Bliss, ReplayGain). Une valeur basse réduit la mémoire utilisée.",
                metadata_services: "Services de métadonnées",
                musicbrainz_description: "La recherche MusicBrainz fonctionne sans compte. Les identifiants facultatifs sont réservés aux fonctions de données utilisateur.",
                musicbrainz: "MusicBrainz",
                metadata_search_enabled: "La recherche de métadonnées est activée.",
                metadata_search_disabled: "La recherche de métadonnées est désactivée.",
                enable_metadata_search: "Activer la recherche de métadonnées",
                disable_metadata_search: "Désactiver la recherche de métadonnées",
                metadata_save_failed: "Impossible d’enregistrer les préférences de métadonnées",
                anonymous: "Anonyme",
                credentials_saved: "Identifiants enregistrés",
                anonymous_search_enabled: "La recherche de métadonnées ne nécessite pas de compte",
                miscellaneous: "Divers",
                max_cpu_cores: "Nombre maximal de cœurs CPU",
                max_cpu_cores_description: "Limitez le nombre de cœurs CPU utilisables par SOTF. Une valeur basse laisse plus de ressources aux autres applications.",
                cpu_cores_unit: "cœurs",
                stable: "Stable",
                beta: "Bêta",
                alpha: "Alpha",
                external: ExternalPluginSettingsTranslations::for_language(Language::French),
            },
            Language::German => Self {
                scanner_threads: "Scan-Threads",
                thread_count: "Thread-Anzahl",
                thread_count_description: "Anzahl der Threads für Hintergrundanalysen (Wellenform, Bliss, ReplayGain). Niedrigere Werte benötigen weniger Speicher.",
                metadata_services: "Metadatendienste",
                musicbrainz_description: "Die MusicBrainz-Suche funktioniert ohne Konto. Optionale Zugangsdaten sind für Benutzerdatenfunktionen reserviert.",
                musicbrainz: "MusicBrainz",
                metadata_search_enabled: "Die Metadatensuche ist aktiviert.",
                metadata_search_disabled: "Die Metadatensuche ist deaktiviert.",
                enable_metadata_search: "Metadatensuche aktivieren",
                disable_metadata_search: "Metadatensuche deaktivieren",
                metadata_save_failed: "Metadaten-Einstellungen konnten nicht gespeichert werden",
                anonymous: "Anonym",
                credentials_saved: "Zugangsdaten gespeichert",
                anonymous_search_enabled: "Die Metadatensuche erfordert kein Konto",
                miscellaneous: "Verschiedenes",
                max_cpu_cores: "Maximale CPU-Kerne",
                max_cpu_cores_description: "Begrenzt die von SOTF nutzbaren CPU-Kerne. Niedrigere Werte lassen anderen Anwendungen mehr Leistung.",
                cpu_cores_unit: "Kerne",
                stable: "Stabil",
                beta: "Beta",
                alpha: "Alpha",
                external: ExternalPluginSettingsTranslations::for_language(Language::German),
            },
            Language::Spanish => Self {
                scanner_threads: "Hilos de análisis",
                thread_count: "Número de hilos",
                thread_count_description: "Número de hilos para el análisis en segundo plano (forma de onda, Bliss, ReplayGain). Los valores bajos reducen el uso de memoria.",
                metadata_services: "Servicios de metadatos",
                musicbrainz_description: "La búsqueda en MusicBrainz funciona sin cuenta. Las credenciales opcionales se reservan para funciones de datos de usuario.",
                musicbrainz: "MusicBrainz",
                metadata_search_enabled: "La búsqueda de metadatos está activada.",
                metadata_search_disabled: "La búsqueda de metadatos está desactivada.",
                enable_metadata_search: "Activar la búsqueda de metadatos",
                disable_metadata_search: "Desactivar la búsqueda de metadatos",
                metadata_save_failed: "No se pudieron guardar las preferencias de metadatos",
                anonymous: "Anónimo",
                credentials_saved: "Credenciales guardadas",
                anonymous_search_enabled: "La búsqueda de metadatos no requiere una cuenta",
                miscellaneous: "Varios",
                max_cpu_cores: "Máximo de núcleos de CPU",
                max_cpu_cores_description: "Limita los núcleos de CPU que puede usar SOTF. Los valores bajos dejan más capacidad para otras aplicaciones.",
                cpu_cores_unit: "núcleos",
                stable: "Estable",
                beta: "Beta",
                alpha: "Alfa",
                external: ExternalPluginSettingsTranslations::for_language(Language::Spanish),
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PluginGraphTranslations {
    pub nodes: PluginGraphNodeTranslations,
    pub keyboard_editor: &'static str,
    pub selected: &'static str,
    pub none_selected: &'static str,
    pub add_plugin: &'static str,
    pub connect_source: &'static str,
    pub no_connect_source: &'static str,
    pub keyboard_hint: &'static str,
    pub special_node_read_only: &'static str,
    pub select_node_first: &'static str,
    pub connection_created: &'static str,
    pub connection_failed: &'static str,
    pub disconnected: &'static str,
    pub plugin_added: &'static str,
    pub node_removed: &'static str,
    pub input_sources: &'static str,
    pub player_audio_files: &'static str,
    pub output_devices: &'static str,
    pub no_output_devices: &'static str,
    pub dynamics: &'static str,
    pub spatial: &'static str,
    pub monitor: &'static str,
    pub denoising: &'static str,
    pub utility: &'static str,
    pub color: &'static str,
    pub edit_parameters: &'static str,
    pub bypass_activate: &'static str,
    pub solo: &'static str,
    pub remove: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct PluginGraphNodeTranslations {
    pub signal: &'static str,
    pub source: &'static str,
    pub reset_view: &'static str,
    pub input: &'static str,
    pub plugins: &'static str,
    pub load: &'static str,
    pub save: &'static str,
    pub close: &'static str,
    pub keep_changes: &'static str,
    pub discard_changes: &'static str,
    pub continue_editing: &'static str,
    pub parametric_eq: &'static str,
    pub no_plugin_data: &'static str,
    pub gain: &'static str,
    pub audio_player: &'static str,
    pub audio_player_description: &'static str,
    pub output_device: &'static str,
    pub output_device_description: &'static str,
    pub input_device: &'static str,
    pub input_device_description: &'static str,
    pub unknown_node_type: &'static str,
}

impl PluginGraphNodeTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                signal: "Signal",
                source: "Source",
                reset_view: "Reset View",
                input: "Input",
                plugins: "Plugins",
                load: "Load",
                save: "Save",
                close: "Close",
                keep_changes: "Keep changes",
                discard_changes: "Discard changes",
                continue_editing: "Continue editing",
                parametric_eq: "Parametric EQ",
                no_plugin_data: "No plugin data available",
                gain: "Gain",
                audio_player: "Audio Player",
                audio_player_description: "This node represents the audio-file playback source.",
                output_device: "Output Device",
                output_device_description: "This node represents the audio-output destination.",
                input_device: "Input Device",
                input_device_description: "This node represents the audio-input source.",
                unknown_node_type: "Unknown node type",
            },
            Language::French => Self {
                signal: "Signal",
                source: "Source",
                reset_view: "Réinitialiser la vue",
                input: "Entrée",
                plugins: "Plugins",
                load: "Charger",
                save: "Enregistrer",
                close: "Fermer",
                keep_changes: "Conserver les modifications",
                discard_changes: "Annuler les modifications",
                continue_editing: "Continuer la modification",
                parametric_eq: "Égaliseur paramétrique",
                no_plugin_data: "Aucune donnée de plugin disponible",
                gain: "Gain",
                audio_player: "Lecteur audio",
                audio_player_description: "Ce nœud représente la source de lecture du fichier audio.",
                output_device: "Périphérique de sortie",
                output_device_description: "Ce nœud représente la destination de sortie audio.",
                input_device: "Périphérique d’entrée",
                input_device_description: "Ce nœud représente la source d’entrée audio.",
                unknown_node_type: "Type de nœud inconnu",
            },
            Language::German => Self {
                signal: "Signal",
                source: "Quelle",
                reset_view: "Ansicht zurücksetzen",
                input: "Eingang",
                plugins: "Plugins",
                load: "Laden",
                save: "Speichern",
                close: "Schließen",
                keep_changes: "Änderungen behalten",
                discard_changes: "Änderungen verwerfen",
                continue_editing: "Weiter bearbeiten",
                parametric_eq: "Parametrischer EQ",
                no_plugin_data: "Keine Plugin-Daten verfügbar",
                gain: "Verstärkung",
                audio_player: "Audio-Player",
                audio_player_description: "Dieser Knoten stellt die Wiedergabequelle der Audiodatei dar.",
                output_device: "Ausgabegerät",
                output_device_description: "Dieser Knoten stellt das Ziel der Audioausgabe dar.",
                input_device: "Eingabegerät",
                input_device_description: "Dieser Knoten stellt die Quelle der Audioeingabe dar.",
                unknown_node_type: "Unbekannter Knotentyp",
            },
            Language::Spanish => Self {
                signal: "Señal",
                source: "Origen",
                reset_view: "Restablecer vista",
                input: "Entrada",
                plugins: "Plugins",
                load: "Cargar",
                save: "Guardar",
                close: "Cerrar",
                keep_changes: "Conservar cambios",
                discard_changes: "Descartar cambios",
                continue_editing: "Seguir editando",
                parametric_eq: "EQ paramétrico",
                no_plugin_data: "No hay datos del plugin disponibles",
                gain: "Ganancia",
                audio_player: "Reproductor de audio",
                audio_player_description: "Este nodo representa el origen de reproducción del archivo de audio.",
                output_device: "Dispositivo de salida",
                output_device_description: "Este nodo representa el destino de la salida de audio.",
                input_device: "Dispositivo de entrada",
                input_device_description: "Este nodo representa el origen de la entrada de audio.",
                unknown_node_type: "Tipo de nodo desconocido",
            },
        }
    }
}

impl PluginGraphTranslations {
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                nodes: PluginGraphNodeTranslations::for_language(Language::English),
                keyboard_editor: "Keyboard graph editor",
                selected: "Selected",
                none_selected: "None",
                add_plugin: "Plugin to add",
                connect_source: "Connection source",
                no_connect_source: "Not armed",
                keyboard_hint: "Tab select · [/] choose plugin · A add · Enter edit · B bypass · C connect · X disconnect · arrows move · Delete remove",
                special_node_read_only: "Input and output nodes cannot be removed or bypassed.",
                select_node_first: "Select a graph node first.",
                connection_created: "Connection created.",
                connection_failed: "The selected nodes cannot be connected.",
                disconnected: "Connections removed.",
                plugin_added: "Plugin added.",
                node_removed: "Plugin removed.",
                input_sources: "Input Sources",
                player_audio_files: "Player (Audio Files)",
                output_devices: "Output Devices",
                no_output_devices: "(no output devices)",
                dynamics: "Dynamics",
                spatial: "Spatial",
                monitor: "Monitor",
                denoising: "Denoising",
                utility: "Utility",
                color: "Color",
                edit_parameters: "Edit Parameters",
                bypass_activate: "Bypass / Activate",
                solo: "Solo",
                remove: "Remove",
            },
            Language::French => Self {
                nodes: PluginGraphNodeTranslations::for_language(Language::French),
                keyboard_editor: "Éditeur de graphe au clavier",
                selected: "Sélection",
                none_selected: "Aucune",
                add_plugin: "Plugin à ajouter",
                connect_source: "Source de connexion",
                no_connect_source: "Non armée",
                keyboard_hint: "Tab sélectionner · [/] choisir · A ajouter · Entrée modifier · B contourner · C connecter · X déconnecter · flèches déplacer · Suppr retirer",
                special_node_read_only: "Les nœuds d’entrée et de sortie ne peuvent pas être retirés ni contournés.",
                select_node_first: "Sélectionnez d’abord un nœud du graphe.",
                connection_created: "Connexion créée.",
                connection_failed: "Les nœuds sélectionnés ne peuvent pas être connectés.",
                disconnected: "Connexions supprimées.",
                plugin_added: "Plugin ajouté.",
                node_removed: "Plugin supprimé.",
                input_sources: "Sources d’entrée",
                player_audio_files: "Lecteur (fichiers audio)",
                output_devices: "Périphériques de sortie",
                no_output_devices: "(aucun périphérique de sortie)",
                dynamics: "Dynamique",
                spatial: "Spatial",
                monitor: "Contrôle",
                denoising: "Réduction du bruit",
                utility: "Utilitaires",
                color: "Couleur",
                edit_parameters: "Modifier les paramètres",
                bypass_activate: "Contourner / Activer",
                solo: "Solo",
                remove: "Supprimer",
            },
            Language::German => Self {
                nodes: PluginGraphNodeTranslations::for_language(Language::German),
                keyboard_editor: "Tastatur-Grapheneditor",
                selected: "Ausgewählt",
                none_selected: "Keine Auswahl",
                add_plugin: "Hinzuzufügendes Plugin",
                connect_source: "Verbindungsquelle",
                no_connect_source: "Nicht aktiviert",
                keyboard_hint: "Tab auswählen · [/] Plugin wählen · A hinzufügen · Eingabe bearbeiten · B Bypass · C verbinden · X trennen · Pfeile verschieben · Entf entfernen",
                special_node_read_only: "Ein- und Ausgangsknoten können nicht entfernt oder umgangen werden.",
                select_node_first: "Wählen Sie zuerst einen Graphenknoten aus.",
                connection_created: "Verbindung erstellt.",
                connection_failed: "Die ausgewählten Knoten können nicht verbunden werden.",
                disconnected: "Verbindungen entfernt.",
                plugin_added: "Plugin hinzugefügt.",
                node_removed: "Plugin entfernt.",
                input_sources: "Eingangsquellen",
                player_audio_files: "Player (Audiodateien)",
                output_devices: "Ausgabegeräte",
                no_output_devices: "(keine Ausgabegeräte)",
                dynamics: "Dynamik",
                spatial: "Räumlich",
                monitor: "Monitoring",
                denoising: "Rauschminderung",
                utility: "Werkzeuge",
                color: "Klangfarbe",
                edit_parameters: "Parameter bearbeiten",
                bypass_activate: "Umgehen / Aktivieren",
                solo: "Solo",
                remove: "Entfernen",
            },
            Language::Spanish => Self {
                nodes: PluginGraphNodeTranslations::for_language(Language::Spanish),
                keyboard_editor: "Editor de grafo con teclado",
                selected: "Seleccionado",
                none_selected: "Ninguno",
                add_plugin: "Plugin que añadir",
                connect_source: "Origen de conexión",
                no_connect_source: "Sin preparar",
                keyboard_hint: "Tab seleccionar · [/] elegir plugin · A añadir · Intro editar · B omitir · C conectar · X desconectar · flechas mover · Supr quitar",
                special_node_read_only: "Los nodos de entrada y salida no se pueden quitar ni omitir.",
                select_node_first: "Selecciona primero un nodo del grafo.",
                connection_created: "Conexión creada.",
                connection_failed: "Los nodos seleccionados no se pueden conectar.",
                disconnected: "Conexiones eliminadas.",
                plugin_added: "Plugin añadido.",
                node_removed: "Plugin eliminado.",
                input_sources: "Fuentes de entrada",
                player_audio_files: "Reproductor (archivos de audio)",
                output_devices: "Dispositivos de salida",
                no_output_devices: "(no hay dispositivos de salida)",
                dynamics: "Dinámica",
                spatial: "Espacial",
                monitor: "Monitorización",
                denoising: "Reducción de ruido",
                utility: "Utilidades",
                color: "Color",
                edit_parameters: "Editar parámetros",
                bypass_activate: "Omitir / Activar",
                solo: "Solo",
                remove: "Eliminar",
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct ListeningTestTranslations {
    language: Language,
    pub eq: EqTrainingTranslations,
    pub setup: ListeningTestSetupTranslations,
    pub trial: ListeningTestTrialTranslations,
    pub status: ListeningTestStatusTranslations,
}

impl ListeningTestTranslations {
    #[must_use]
    pub fn preparing_label(&self) -> &'static str {
        match self.eq.language {
            Language::English => "Measuring…",
            Language::French => "Mesure…",
            Language::German => "Messung…",
            Language::Spanish => "Midiendo…",
            Language::Pseudo => pseudo_static("Measuring…"),
        }
    }

    pub fn disclosures(&self) -> [&'static str; 2] {
        match self.language {
            Language::English => ["Confidence and notes · optional", "Trial details"],
            Language::French => ["Confiance et notes · facultatif", "Détails des essais"],
            Language::German => ["Sicherheit und Notizen · optional", "Versuchsdetails"],
            Language::Spanish => ["Confianza y notas · opcional", "Detalles de las pruebas"],
            Language::Pseudo => Self::english().disclosures().map(pseudo_static),
        }
    }

    pub fn practice_lifecycle(&self) -> [&'static str; 7] {
        match self.language {
            Language::English => [
                "End practice?",
                "Keep practicing",
                "End practice",
                "Practice ended early",
                "Submitted answers kept in practice history",
                "Practice paused",
                "New practice",
            ],
            Language::French => [
                "Terminer l’exercice ?",
                "Continuer l’exercice",
                "Terminer l’exercice",
                "Exercice terminé avant la fin",
                "Réponses soumises conservées dans l’historique",
                "Exercice en pause",
                "Nouvel exercice",
            ],
            Language::German => [
                "Übung beenden?",
                "Weiterüben",
                "Übung beenden",
                "Übung vorzeitig beendet",
                "Abgegebene Antworten im Übungsverlauf gespeichert",
                "Übung pausiert",
                "Neue Übung",
            ],
            Language::Spanish => [
                "¿Finalizar la práctica?",
                "Seguir practicando",
                "Finalizar práctica",
                "Práctica finalizada antes de tiempo",
                "Respuestas enviadas conservadas en el historial",
                "Práctica pausada",
                "Nueva práctica",
            ],
            Language::Pseudo => Self::english().practice_lifecycle().map(pseudo_static),
        }
    }

    pub fn end_confirmation(&self) -> [&'static str; 4] {
        match self.language {
            Language::English => [
                "End this session?",
                "Submitted answers will be retained. The unfinished trial will be excluded.",
                "Keep listening",
                "End and reveal results",
            ],
            Language::French => [
                "Terminer cette session ?",
                "Les réponses soumises seront conservées. L’essai inachevé sera exclu.",
                "Continuer l’écoute",
                "Terminer et afficher les résultats",
            ],
            Language::German => [
                "Diese Sitzung beenden?",
                "Abgegebene Antworten bleiben erhalten. Der unvollständige Versuch wird ausgeschlossen.",
                "Weiterhören",
                "Beenden und Ergebnisse anzeigen",
            ],
            Language::Spanish => [
                "¿Finalizar esta sesión?",
                "Se conservarán las respuestas enviadas. Se excluirá la prueba sin terminar.",
                "Seguir escuchando",
                "Finalizar y mostrar resultados",
            ],
            Language::Pseudo => Self::english().end_confirmation().map(pseudo_static),
        }
    }

    #[must_use]
    pub fn no_answers_submitted(&self) -> &'static str {
        match self.language {
            Language::English => "No answers submitted.",
            Language::French => "Aucune réponse soumise.",
            Language::German => "Keine Antworten abgegeben.",
            Language::Spanish => "No se han enviado respuestas.",
            Language::Pseudo => pseudo_static(Self::english().no_answers_submitted()),
        }
    }

    #[must_use]
    pub fn session_ended_early(&self) -> &'static str {
        match self.language {
            Language::English => "Session ended early.",
            Language::French => "Session terminée avant la fin.",
            Language::German => "Sitzung vorzeitig beendet.",
            Language::Spanish => "Sesión finalizada antes de tiempo.",
            Language::Pseudo => pseudo_static(Self::english().session_ended_early()),
        }
    }

    #[must_use]
    pub fn result_explanation(&self, preference: bool) -> &'static str {
        match (self.language, preference) {
            (Language::English, true) => {
                "Preference records your choices; it has no correct answer."
            }
            (Language::English, false) => {
                "This score alone does not establish an audible difference."
            }
            (Language::French, true) => {
                "La préférence consigne vos choix ; il n’y a pas de bonne réponse."
            }
            (Language::French, false) => "Ce score seul ne démontre pas une différence audible.",
            (Language::German, true) => {
                "Die Präferenz erfasst Ihre Wahl; es gibt keine richtige Antwort."
            }
            (Language::German, false) => "Dieser Wert allein belegt keinen hörbaren Unterschied.",
            (Language::Spanish, true) => {
                "La preferencia registra sus elecciones; no hay una respuesta correcta."
            }
            (Language::Spanish, false) => {
                "Esta puntuación por sí sola no demuestra una diferencia audible."
            }
            (Language::Pseudo, preference) => {
                pseudo_static(Self::english().result_explanation(preference))
            }
        }
    }

    #[must_use]
    pub fn pause_resume(&self, paused: bool) -> &'static str {
        match (self.language, paused) {
            (Language::English, true) => "Resume listening",
            (Language::French, true) => "Reprendre l’écoute",
            (Language::English | Language::French | Language::German, false) => "Pause",
            (Language::German, true) => "Weiterhören",
            (Language::Spanish, false) => "Pausar",
            (Language::Spanish, true) => "Reanudar la escucha",
            (Language::Pseudo, paused) => pseudo_static(Self::english().pause_resume(paused)),
        }
    }

    #[must_use]
    pub fn end_session(&self) -> &'static str {
        match self.language {
            Language::English => "End session",
            Language::French => "Terminer la session",
            Language::German => "Sitzung beenden",
            Language::Spanish => "Finalizar la sesión",
            Language::Pseudo => pseudo_static(Self::english().end_session()),
        }
    }
    pub fn workspace(&self) -> ListeningWorkspaceTranslations {
        let labels = match self.language {
            Language::English => [
                "Set up",
                "Listen",
                "Results",
                "View results",
                "Next trial",
                "New comparison",
                "Planned trials",
                "Setup locked · levels checked",
                "Answers stay hidden until results.",
                "Submit answer",
            ],
            Language::French => [
                "Préparer",
                "Écouter",
                "Résultats",
                "Voir les résultats",
                "Essai suivant",
                "Nouvelle comparaison",
                "Essais prévus",
                "Configuration verrouillée · niveaux vérifiés",
                "Les réponses restent masquées jusqu’aux résultats.",
                "Valider la réponse",
            ],
            Language::German => [
                "Vorbereiten",
                "Hören",
                "Ergebnisse",
                "Ergebnisse anzeigen",
                "Nächster Versuch",
                "Neuer Vergleich",
                "Geplante Versuche",
                "Einrichtung gesperrt · Pegel geprüft",
                "Antworten bleiben bis zur Auswertung verborgen.",
                "Antwort abgeben",
            ],
            Language::Spanish => [
                "Preparar",
                "Escuchar",
                "Resultados",
                "Ver resultados",
                "Siguiente prueba",
                "Nueva comparación",
                "Pruebas previstas",
                "Configuración bloqueada · niveles comprobados",
                "Las respuestas se ocultan hasta los resultados.",
                "Enviar respuesta",
            ],
            Language::Pseudo => Self::english().workspace().labels().map(pseudo_static),
        };
        let [
            setup,
            listen,
            results,
            view_results,
            next_trial,
            new_comparison,
            planned_trials,
            locked,
            answers_hidden,
            submit,
        ] = labels;
        ListeningWorkspaceTranslations {
            setup,
            listen,
            results,
            view_results,
            next_trial,
            new_comparison,
            planned_trials,
            locked,
            answers_hidden,
            submit,
        }
    }
    fn english() -> Self {
        Translations::for_language(Language::English).listening_test
    }

    #[must_use]
    pub fn parameter_reset(&self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_static(Self::english().parameter_reset()),
            Language::English => "Reset",
            Language::French => "Réinitialiser",
            Language::German => "Zurücksetzen",
            Language::Spanish => "Restablecer",
        }
    }

    #[must_use]
    pub fn parameter_editor(&self, expert: bool) -> &'static str {
        match (self.language, expert) {
            (Language::Pseudo, expert) => pseudo_static(Self::english().parameter_editor(expert)),
            (Language::English, false) => "Edit parameters",
            (Language::English, true) => "Expert JSON",
            (Language::French, false) => "Modifier les paramètres",
            (Language::French, true) => "JSON expert",
            (Language::German, false) => "Parameter bearbeiten",
            (Language::German, true) => "Experten-JSON",
            (Language::Spanish, false) => "Editar parámetros",
            (Language::Spanish, true) => "JSON experto",
        }
    }

    #[must_use]
    pub fn how_to_listen_title(&self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_static(Self::english().how_to_listen_title()),
            Language::English => "How to listen",
            Language::French => "Comment écouter",
            Language::German => "So hören Sie richtig",
            Language::Spanish => "Cómo escuchar",
        }
    }

    #[must_use]
    pub fn how_to_listen_reopen(&self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_static(Self::english().how_to_listen_reopen()),
            Language::English => "Listening guide",
            Language::French => "Guide d’écoute",
            Language::German => "Hörleitfaden",
            Language::Spanish => "Guía de escucha",
        }
    }

    #[must_use]
    pub fn how_to_listen_acknowledge(&self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_static(Self::english().how_to_listen_acknowledge()),
            Language::English => "I’m ready to listen",
            Language::French => "Je suis prêt à écouter",
            Language::German => "Ich bin bereit zuzuhören",
            Language::Spanish => "Estoy listo para escuchar",
        }
    }

    pub fn how_to_listen_items(&self) -> [&'static str; 7] {
        match self.language {
            Language::Pseudo => Self::english().how_to_listen_items().map(pseudo_static),
            Language::English => [
                "Verify the intended output device.",
                "State whether you use headphones or speakers; with speakers, keep one listening position.",
                "Use a quiet room and disable unrelated normalization, crossfade, and effects.",
                "Begin at a safe level and acknowledge that the paths must be level-matched.",
                "Choose a short representative loop and check both paths for artifacts.",
                "Cue controls are safe to use; blind modes keep path identities hidden.",
                "Take a break when listening becomes tiring.",
            ],
            Language::French => [
                "Vérifiez le périphérique de sortie choisi.",
                "Indiquez casque ou enceintes ; avec des enceintes, gardez une seule position d’écoute.",
                "Utilisez une pièce calme et désactivez normalisation, fondu et effets sans rapport.",
                "Commencez à un niveau sûr et vérifiez l’égalisation de niveau des chemins.",
                "Choisissez une boucle courte représentative et vérifiez les deux chemins.",
                "Les commandes de repère sont sûres ; les modes aveugles cachent les identités.",
                "Faites une pause dès que l’écoute devient fatigante.",
            ],
            Language::German => [
                "Prüfen Sie das gewünschte Ausgabegerät.",
                "Legen Sie Kopfhörer oder Lautsprecher fest; bei Lautsprechern bleiben Sie an einer Hörposition.",
                "Nutzen Sie einen ruhigen Raum und deaktivieren Sie fremde Normalisierung, Überblendung und Effekte.",
                "Beginnen Sie mit sicherem Pegel und prüfen Sie den Pegelabgleich der Wege.",
                "Wählen Sie eine kurze repräsentative Schleife und prüfen Sie beide Wege auf Artefakte.",
                "Hinweissteuerungen sind sicher; Blindmodi verbergen die Identitäten.",
                "Machen Sie eine Pause, wenn das Hören ermüdend wird.",
            ],
            Language::Spanish => [
                "Verifique el dispositivo de salida previsto.",
                "Indique auriculares o altavoces; con altavoces mantenga una posición de escucha.",
                "Use una sala silenciosa y desactive normalización, fundido y efectos ajenos.",
                "Empiece a un nivel seguro y compruebe que las rutas estén igualadas en nivel.",
                "Elija un bucle corto representativo y compruebe artefactos en ambas rutas.",
                "Los controles de señal son seguros; los modos ciegos ocultan las identidades.",
                "Tome un descanso cuando la escucha resulte fatigante.",
            ],
        }
    }

    #[must_use]
    pub fn fatigue_interval(&self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_static(Self::english().fatigue_interval()),
            Language::English => "Break reminder interval",
            Language::French => "Intervalle de rappel de pause",
            Language::German => "Intervall für Pausenerinnerung",
            Language::Spanish => "Intervalo de recordatorio de pausa",
        }
    }

    #[must_use]
    pub fn fatigue_prompt(&self, completed_trials: usize) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::english().fatigue_prompt(completed_trials),
            ),
            Language::English => format!(
                "You have completed {completed_trials} blind trials. Take a short listening break before continuing."
            ),
            Language::French => format!(
                "Vous avez terminé {completed_trials} essais à l’aveugle. Faites une courte pause avant de continuer."
            ),
            Language::German => format!(
                "Sie haben {completed_trials} Blindversuche abgeschlossen. Machen Sie vor dem Fortsetzen eine kurze Hörpause."
            ),
            Language::Spanish => format!(
                "Ha completado {completed_trials} ensayos ciegos. Tome una breve pausa antes de continuar."
            ),
        }
    }

    #[must_use]
    pub fn fatigue_continue(&self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_static(Self::english().fatigue_continue()),
            Language::English => "Continue when ready",
            Language::French => "Continuer lorsque vous êtes prêt",
            Language::German => "Fortsetzen, wenn Sie bereit sind",
            Language::Spanish => "Continuar cuando esté listo",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ListeningWorkspaceTranslations {
    pub setup: &'static str,
    pub listen: &'static str,
    pub results: &'static str,
    pub view_results: &'static str,
    pub next_trial: &'static str,
    pub new_comparison: &'static str,
    pub planned_trials: &'static str,
    pub locked: &'static str,
    pub answers_hidden: &'static str,
    pub submit: &'static str,
}

impl ListeningWorkspaceTranslations {
    fn labels(self) -> [&'static str; 10] {
        [
            self.setup,
            self.listen,
            self.results,
            self.view_results,
            self.next_trial,
            self.new_comparison,
            self.planned_trials,
            self.locked,
            self.answers_hidden,
            self.submit,
        ]
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EqTrainingComparisonTranslations {
    pub requires_ab: &'static str,
    pub add_ab_plugin: &'static str,
    pub filtered_active: &'static str,
    pub original_active: &'static str,
}

#[derive(Debug, Clone)]
pub struct EqTrainingTranslations {
    pub comparison: EqTrainingComparisonTranslations,
    language: Language,
    pub mode_eq: &'static str,
    pub mode_blind: &'static str,
    pub suite_subtitle: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub session_setup: &'static str,
    pub source: &'static str,
    pub no_track: &'static str,
    pub bands: &'static str,
    pub change: &'static str,
    pub gain: &'static str,
    pub trials: &'static str,
    pub start: &'static str,
    pub restart: &'static str,
    pub question: &'static str,
    pub complete: &'static str,
    pub start_prompt: &'static str,
    pub original: &'static str,
    pub filtered: &'static str,
    pub submit: &'static str,
    pub next: &'static str,
    pub shortcuts: &'static str,
    pub configure_start: &'static str,
    pub session_started: &'static str,
    pub correct: &'static str,
    pub learning: EqTrainingLearningTranslations,
}

impl EqTrainingTranslations {
    #[must_use]
    pub fn choose_source(&self) -> &'static str {
        match self.language {
            Language::English => "Choose and play audio…",
            Language::French => "Choisir et lire un fichier audio…",
            Language::German => "Audiodatei wählen und abspielen…",
            Language::Spanish => "Elegir y reproducir audio…",
            Language::Pseudo => pseudo_static("Choose and play audio…"),
        }
    }

    #[must_use]
    pub fn source_position(&self, index: usize, count: usize) -> String {
        match self.language {
            Language::English | Language::French => format!("Source {index}/{count}"),
            Language::German => format!("Quelle {index}/{count}"),
            Language::Spanish => format!("Fuente {index}/{count}"),
            Language::Pseudo => pseudo_owned(self.language, format!("Source {index}/{count}")),
        }
    }

    #[must_use]
    pub fn source_error(&self, detail: &str) -> String {
        let label = match self.language {
            Language::English => "Could not open audio",
            Language::French => "Impossible d’ouvrir le fichier audio",
            Language::German => "Audiodatei konnte nicht geöffnet werden",
            Language::Spanish => "No se pudo abrir el audio",
            Language::Pseudo => pseudo_static("Could not open audio"),
        };
        format!("{label}: {detail}")
    }

    #[must_use]
    pub fn frequency_details(&self) -> &'static str {
        match self.language {
            Language::English => "Frequency range and filter width",
            Language::French => "Plage de fréquences et largeur du filtre",
            Language::German => "Frequenzbereich und Filterbreite",
            Language::Spanish => "Rango de frecuencias y ancho del filtro",
            Language::Pseudo => pseudo_static("Frequency range and filter width"),
        }
    }

    #[must_use]
    pub fn gain_choices(&self) -> &'static str {
        match self.language {
            Language::English => "Gain choices",
            Language::French => "Choix de gain",
            Language::German => "Verstärkungsstufen",
            Language::Spanish => "Opciones de ganancia",
            Language::Pseudo => pseudo_static("Gain choices"),
        }
    }

    #[must_use]
    pub fn minimum_frequency(&self) -> &'static str {
        match self.language {
            Language::English => "Minimum frequency",
            Language::French => "Fréquence minimale",
            Language::German => "Minimale Frequenz",
            Language::Spanish => "Frecuencia mínima",
            Language::Pseudo => pseudo_static("Minimum frequency"),
        }
    }

    #[must_use]
    pub fn maximum_frequency(&self) -> &'static str {
        match self.language {
            Language::English => "Maximum frequency",
            Language::French => "Fréquence maximale",
            Language::German => "Maximale Frequenz",
            Language::Spanish => "Frecuencia máxima",
            Language::Pseudo => pseudo_static("Maximum frequency"),
        }
    }

    fn english() -> Self {
        Translations::for_language(Language::English)
            .listening_test
            .eq
    }

    #[must_use]
    pub fn chart_series(&self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_static(Self::english().chart_series()),
            Language::English => "Training EQ",
            Language::French => "EQ d’entraînement",
            Language::German => "Trainings-EQ",
            Language::Spanish => "EQ de entrenamiento",
        }
    }

    #[must_use]
    pub fn frequency_axis(&self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_static(Self::english().frequency_axis()),
            Language::English => "Frequency (Hz)",
            Language::French => "Fréquence (Hz)",
            Language::German => "Frequenz (Hz)",
            Language::Spanish => "Frecuencia (Hz)",
        }
    }

    #[must_use]
    pub fn gain_axis(&self) -> &'static str {
        match self.language {
            Language::Pseudo => pseudo_static(Self::english().gain_axis()),
            Language::English | Language::French => "Gain (dB)",
            Language::German => "Verstärkung (dB)",
            Language::Spanish => "Ganancia (dB)",
        }
    }

    #[must_use]
    pub fn adaptive_status(&self, enabled: bool) -> &'static str {
        match (self.language, enabled) {
            (Language::Pseudo, enabled) => pseudo_static(Self::english().adaptive_status(enabled)),
            (Language::English, true) => "Adaptive difficulty: on",
            (Language::English, false) => "Adaptive difficulty: off",
            (Language::French, true) => "Difficulté adaptative : activée",
            (Language::French, false) => "Difficulté adaptative : désactivée",
            (Language::German, true) => "Adaptive Schwierigkeit: an",
            (Language::German, false) => "Adaptive Schwierigkeit: aus",
            (Language::Spanish, true) => "Dificultad adaptativa: activada",
            (Language::Spanish, false) => "Dificultad adaptativa: desactivada",
        }
    }

    #[must_use]
    pub fn clip_loop_status(&self, enabled: bool) -> &'static str {
        match (self.language, enabled) {
            (Language::Pseudo, enabled) => pseudo_static(Self::english().clip_loop_status(enabled)),
            (Language::English, true) => "Clip loop enabled",
            (Language::English, false) => "Clip loop disabled",
            (Language::French, true) => "Boucle de l’extrait activée",
            (Language::French, false) => "Boucle de l’extrait désactivée",
            (Language::German, true) => "Clip-Schleife aktiviert",
            (Language::German, false) => "Clip-Schleife deaktiviert",
            (Language::Spanish, true) => "Bucle del clip activado",
            (Language::Spanish, false) => "Bucle del clip desactivado",
        }
    }

    #[must_use]
    pub fn clip_loop_range(&self, start: f64, end: f64) -> String {
        match self.language {
            Language::Pseudo => {
                pseudo_owned(self.language, Self::english().clip_loop_range(start, end))
            }
            Language::English => format!("Loop {start:.1}–{end:.1} s"),
            Language::French => format!("Boucle {start:.1}–{end:.1} s"),
            Language::German => format!("Schleife {start:.1}–{end:.1} s"),
            Language::Spanish => format!("Bucle {start:.1}–{end:.1} s"),
        }
    }

    #[must_use]
    pub fn accuracy(&self, value: f64) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(self.language, Self::english().accuracy(value)),
            Language::English => format!("Accuracy {value:.0}%"),
            Language::French => format!("Précision {value:.0} %"),
            Language::German => format!("Genauigkeit {value:.0} %"),
            Language::Spanish => format!("Precisión {value:.0} %"),
        }
    }

    #[must_use]
    pub fn trial_progress(&self, current: usize, total: usize, accuracy: f64) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::english().trial_progress(current, total, accuracy),
            ),
            Language::English => format!("Trial {current}/{total} · Accuracy {accuracy:.0}%"),
            Language::French => format!("Essai {current}/{total} · Précision {accuracy:.0} %"),
            Language::German => format!("Versuch {current}/{total} · Genauigkeit {accuracy:.0} %"),
            Language::Spanish => format!("Ensayo {current}/{total} · Precisión {accuracy:.0} %"),
        }
    }

    #[must_use]
    pub fn completion_status(&self, correct: usize, total: usize, accuracy: f64) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(
                self.language,
                Self::english().completion_status(correct, total, accuracy),
            ),
            Language::English => {
                format!("Session complete: {correct}/{total} correct ({accuracy:.0}%).")
            }
            Language::French => format!(
                "Session terminée : {correct}/{total} réponses correctes ({accuracy:.0} %)."
            ),
            Language::German => {
                format!("Sitzung abgeschlossen: {correct}/{total} richtig ({accuracy:.0} %).")
            }
            Language::Spanish => format!(
                "Sesión completada: {correct}/{total} respuestas correctas ({accuracy:.0} %)."
            ),
        }
    }
    #[must_use]
    pub fn streak(&self, count: usize) -> String {
        match self.language {
            Language::Pseudo => pseudo_owned(self.language, Self::english().streak(count)),
            Language::English => format!("70% streak {count}"),
            Language::French => format!("Série à 70 % : {count}"),
            Language::German => format!("70-%-Serie: {count}"),
            Language::Spanish => format!("Racha del 70 %: {count}"),
        }
    }

    #[must_use]
    pub fn exercise_display(
        &self,
        exercise: sotf_audio_player::ear_training::EqTrainingExercise,
    ) -> &'static str {
        use sotf_audio_player::ear_training::EqTrainingExercise;

        match (self.language, exercise) {
            (Language::Pseudo, exercise) => {
                pseudo_static(Self::english().exercise_display(exercise))
            }
            (Language::English, EqTrainingExercise::BandIdentification) => {
                "Exercise: band identification"
            }
            (Language::English, EqTrainingExercise::BoostCutIdentification) => {
                "Exercise: boost or cut"
            }
            (Language::English, EqTrainingExercise::GainIdentification) => {
                "Exercise: gain identification"
            }
            (Language::French, EqTrainingExercise::BandIdentification) => {
                "Exercice : identification de bande"
            }
            (Language::French, EqTrainingExercise::BoostCutIdentification) => {
                "Exercice : gain ou coupe"
            }
            (Language::French, EqTrainingExercise::GainIdentification) => {
                "Exercice : identification du gain"
            }
            (Language::German, EqTrainingExercise::BandIdentification) => "Übung: Band erkennen",
            (Language::German, EqTrainingExercise::BoostCutIdentification) => {
                "Übung: Anhebung oder Absenkung"
            }
            (Language::German, EqTrainingExercise::GainIdentification) => {
                "Übung: Verstärkung erkennen"
            }
            (Language::Spanish, EqTrainingExercise::BandIdentification) => {
                "Ejercicio: identificar la banda"
            }
            (Language::Spanish, EqTrainingExercise::BoostCutIdentification) => {
                "Ejercicio: realce o corte"
            }
            (Language::Spanish, EqTrainingExercise::GainIdentification) => {
                "Ejercicio: identificar la ganancia"
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct EqTrainingLearningTranslations {
    pub answer: &'static str,
    pub courses: &'static str,
    pub progress: &'static str,
    pub guided_courses: &'static str,
    pub guided_courses_subtitle: &'static str,
    pub start_course: &'static str,
    pub training_progress: &'static str,
    pub coach_recommendation: &'static str,
    pub recent_sessions: &'static str,
    pub audition_path_hint: &'static str,
    pub add_current: &'static str,
    pub previous: &'static str,
    pub set_loop_start: &'static str,
    pub set_loop_end: &'static str,
    pub toggle_loop: &'static str,
}

#[derive(Debug, Clone)]
pub struct ListeningTestSetupTranslations {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub load_session: &'static str,
    pub save_session: &'static str,
    pub use_current: &'static str,
    pub load_path: &'static str,
    pub simple_rack: &'static str,
    pub add_processor: &'static str,
    pub edit_graph: &'static str,
    pub edit_json: &'static str,
    pub editing: &'static str,
    pub remove: &'static str,
    pub graph_hint: &'static str,
    pub done: &'static str,
    pub cancel: &'static str,
    pub level_title: &'static str,
    pub level_description: &'static str,
    pub level: ListeningTestLevelTranslations,
    pub measure_prepare: &'static str,
    pub plugin: &'static str,
    pub plugins: &'static str,
    pub nodes: &'static str,
    pub routes: &'static str,
    pub current_chain: &'static str,
    pub path_json_filter: &'static str,
    pub session_filter: &'static str,
}

#[derive(Debug, Clone)]
pub struct ListeningTestLevelTranslations {
    pub target_metric: &'static str,
    pub momentary_lufs: &'static str,
    pub short_term_lufs: &'static str,
    pub rms_dbfs: &'static str,
    pub segment_start: &'static str,
    pub use_current_position: &'static str,
    pub window: &'static str,
    pub tolerance: &'static str,
    pub max_correction: &'static str,
    pub media_segment: &'static str,
    pub media_identity: &'static str,
    pub correction: &'static str,
    pub residual: &'static str,
    pub within_tolerance: &'static str,
    pub outside_tolerance: &'static str,
    pub load_saved_media: &'static str,
    pub media_loaded: &'static str,
    pub media_unavailable: &'static str,
    pub media_identity_mismatch: &'static str,
    pub seconds_unit: &'static str,
}

impl ListeningTestLevelTranslations {
    #[must_use]
    pub fn metric_label(
        &self,
        metric: sotf_audio_player::controllers::ab_test_session::LevelMatchMetric,
    ) -> &'static str {
        use sotf_audio_player::controllers::ab_test_session::LevelMatchMetric;
        match metric {
            LevelMatchMetric::MomentaryLufs => self.momentary_lufs,
            LevelMatchMetric::ShortTermLufs => self.short_term_lufs,
            LevelMatchMetric::Rms => self.rms_dbfs,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ListeningTestTrialTranslations {
    pub title: &'static str,
    pub start_blind_ab: &'static str,
    pub start_abx: &'static str,
    pub no_session: &'static str,
    pub play_first: &'static str,
    pub play_second: &'static str,
    pub reference_a: &'static str,
    pub reference_b: &'static str,
    pub unknown_x: &'static str,
    pub prefer_first: &'static str,
    pub prefer_second: &'static str,
    pub x_is_a: &'static str,
    pub x_is_b: &'static str,
    pub confidence: &'static str,
    pub notes_placeholder: &'static str,
    pub trials: &'static str,
}

#[derive(Debug, Clone)]
pub struct ListeningTestStatusTranslations {
    pub select_paths: &'static str,
    pub captured: &'static str,
    pub load_or_prepare: &'static str,
    pub select_paths_and_track: &'static str,
    pub measuring: &'static str,
    pub no_session: &'static str,
    pub add_ab_plugin: &'static str,
    pub cue_active: &'static str,
    pub answer_committed: &'static str,
    pub path_loaded: &'static str,
    pub session_loaded: &'static str,
    pub session_saved: &'static str,
    pub graph_updated: &'static str,
    pub params_object: &'static str,
    pub params_invalid: &'static str,
    pub params_updated: &'static str,
    pub rack_updated: &'static str,
    pub processor_added: &'static str,
    pub processor_removed: &'static str,
    pub rack_reordered: &'static str,
    pub graph_converted: &'static str,
    pub prepared: &'static str,
    pub trial_started: &'static str,
    pub select_path: &'static str,
    pub select_graph_path: &'static str,
    pub not_selected: &'static str,
    pub pass_through: &'static str,
    pub linear_rack: &'static str,
    pub routed_graph: &'static str,
}

#[derive(Debug, Clone)]
pub struct AutoEqFormTranslations {
    pub preset: &'static str,
    pub filter_design: &'static str,
    pub optimization_quality: &'static str,
    pub home_cinema: &'static str,
    pub delay_correction: &'static str,
    pub target: &'static str,
    pub optimization_goal: &'static str,
    pub capability: &'static str,
    pub strategy: &'static str,
    pub per_measurement_weights: &'static str,
    pub reference_channel: &'static str,
    pub min_frequency_hz: &'static str,
    pub max_frequency_hz: &'static str,
    pub max_delay_ms: &'static str,
    pub primary_seat: &'static str,
    pub max_deviation_db: &'static str,
    pub slope_db_oct: &'static str,
    pub reference_frequency_hz: &'static str,
    pub bass_boost_db: &'static str,
    pub shelf_frequency_hz: &'static str,
    pub system_type: &'static str,
    pub optimization_mode: &'static str,
    pub mixed: &'static str,
    pub mixed_phase: &'static str,
    pub target_curve: &'static str,
    pub room_configuration: &'static str,
    pub optimizer_configuration: &'static str,
    pub parameters: AutoEqParameterTranslations,
    pub blocks: AutoEqBlockTranslations,
    pub sections: AutoEqSectionTranslations,
}

#[derive(Debug, Clone)]
pub struct AutoEqSectionTranslations {
    pub recommended: &'static str,
    pub processing: &'static str,
    pub simple: &'static str,
    pub customize: &'static str,
    pub all_parameters: &'static str,
    pub edit_custom_target_curve: &'static str,
    pub flat_loss_description: &'static str,
    pub epa_loss_description: &'static str,
}

impl AutoEqSectionTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                recommended: "Recommended",
                processing: "Processing",
                simple: "Simple",
                customize: "Customize",
                all_parameters: "All Parameters",
                edit_custom_target_curve: "Edit Custom Target Curve",
                flat_loss_description: "Flat: minimize frequency response deviation",
                epa_loss_description: "EPA: optimize perceived quality (psychoacoustic)",
            },
            Language::French => Self {
                recommended: "Recommandé",
                processing: "Traitement",
                simple: "Simple",
                customize: "Personnaliser",
                all_parameters: "Tous les paramètres",
                edit_custom_target_curve: "Modifier la courbe cible personnalisée",
                flat_loss_description: "Plat : minimiser l’écart de réponse en fréquence",
                epa_loss_description: "EPA : optimiser la qualité perçue (psychoacoustique)",
            },
            Language::German => Self {
                recommended: "Empfohlen",
                processing: "Verarbeitung",
                simple: "Einfach",
                customize: "Anpassen",
                all_parameters: "Alle Parameter",
                edit_custom_target_curve: "Benutzerdefinierte Zielkurve bearbeiten",
                flat_loss_description: "Linear: Frequenzgangabweichung minimieren",
                epa_loss_description: "EPA: wahrgenommene Qualität optimieren (psychoakustisch)",
            },
            Language::Spanish => Self {
                recommended: "Recomendado",
                processing: "Procesamiento",
                simple: "Simple",
                customize: "Personalizar",
                all_parameters: "Todos los parámetros",
                edit_custom_target_curve: "Editar curva objetivo personalizada",
                flat_loss_description: "Plano: minimizar la desviación de la respuesta en frecuencia",
                epa_loss_description: "EPA: optimizar la calidad percibida (psicoacústica)",
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct AutoEqParameterTranslations {
    pub loss_function: &'static str,
    pub number_filters: &'static str,
    pub filter_type: &'static str,
    pub variance_lambda: &'static str,
    pub iir_parameters: &'static str,
    pub sample_rate_hz: &'static str,
    pub min_q: &'static str,
    pub max_q: &'static str,
    pub min_db: &'static str,
    pub max_db: &'static str,
    pub spacing_weight: &'static str,
    pub min_spacing_oct: &'static str,
    pub fir_parameters: &'static str,
    pub regularization: &'static str,
    pub crossover_configuration: &'static str,
    pub crossover_frequency_hz: &'static str,
    pub crossover_type: &'static str,
    pub fir_band: &'static str,
    pub bass_management: &'static str,
    pub manual_f3_hz: &'static str,
    pub order: &'static str,
    pub safety_margin_oct: &'static str,
    pub split_frequency_hz: &'static str,
    pub lf_max_q: &'static str,
    pub hf_max_q: &'static str,
    pub smoothing: &'static str,
    pub weights: &'static str,
    pub smoothing_resolution: &'static str,
    pub smooth_window_oct: &'static str,
    pub seed: &'static str,
}

#[derive(Debug, Clone)]
pub struct AutoEqBlockTranslations {
    pub fir_taps: &'static str,
    pub phase: &'static str,
    pub peq_model: &'static str,
    pub algorithm: &'static str,
    pub population: &'static str,
    pub max_evaluations: &'static str,
    pub tolerance: &'static str,
    pub absolute_tolerance: &'static str,
    pub bo_initial: &'static str,
    pub bo_batch: &'static str,
    pub bo_std_stop: &'static str,
    pub bo_acquisition: &'static str,
    pub de_strategy: &'static str,
    pub mutation: &'static str,
    pub recombination: &'static str,
    pub adaptive_weight_f: &'static str,
    pub adaptive_weight_cr: &'static str,
    pub local_refinement: &'static str,
    pub local_algorithm: &'static str,
}

impl AutoEqBlockTranslations {
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                fir_taps: "FIR Taps",
                phase: "Phase",
                peq_model: "PEQ Model",
                algorithm: "Algorithm",
                population: "Population",
                max_evaluations: "Max Evaluations",
                tolerance: "Tolerance",
                absolute_tolerance: "Absolute Tolerance",
                bo_initial: "BO Initial Samples",
                bo_batch: "BO Batch Size",
                bo_std_stop: "BO Std. Stop",
                bo_acquisition: "BO Acquisition",
                de_strategy: "DE Strategy",
                mutation: "Mutation (F)",
                recombination: "Recombination (CR)",
                adaptive_weight_f: "Adaptive Weight F",
                adaptive_weight_cr: "Adaptive Weight CR",
                local_refinement: "Local Refinement",
                local_algorithm: "Local Algorithm",
            },
            Language::French => Self {
                fir_taps: "Coefficients FIR",
                phase: "Phase",
                peq_model: "Modèle PEQ",
                algorithm: "Algorithme",
                population: "Population",
                max_evaluations: "Évaluations maximales",
                tolerance: "Tolérance",
                absolute_tolerance: "Tolérance absolue",
                bo_initial: "Échantillons initiaux BO",
                bo_batch: "Taille de lot BO",
                bo_std_stop: "Arrêt écart-type BO",
                bo_acquisition: "Acquisition BO",
                de_strategy: "Stratégie DE",
                mutation: "Mutation (F)",
                recombination: "Recombinaison (CR)",
                adaptive_weight_f: "Poids adaptatif F",
                adaptive_weight_cr: "Poids adaptatif CR",
                local_refinement: "Affinement local",
                local_algorithm: "Algorithme local",
            },
            Language::German => Self {
                fir_taps: "FIR-Koeffizienten",
                phase: "Phase",
                peq_model: "PEQ-Modell",
                algorithm: "Algorithmus",
                population: "Population",
                max_evaluations: "Maximale Auswertungen",
                tolerance: "Toleranz",
                absolute_tolerance: "Absolute Toleranz",
                bo_initial: "BO-Startstichproben",
                bo_batch: "BO-Stapelgröße",
                bo_std_stop: "BO-Std.-Stopp",
                bo_acquisition: "BO-Akquisition",
                de_strategy: "DE-Strategie",
                mutation: "Mutation (F)",
                recombination: "Rekombination (CR)",
                adaptive_weight_f: "Adaptives Gewicht F",
                adaptive_weight_cr: "Adaptives Gewicht CR",
                local_refinement: "Lokale Verfeinerung",
                local_algorithm: "Lokaler Algorithmus",
            },
            Language::Spanish => Self {
                fir_taps: "Coeficientes FIR",
                phase: "Fase",
                peq_model: "Modelo PEQ",
                algorithm: "Algoritmo",
                population: "Población",
                max_evaluations: "Evaluaciones máximas",
                tolerance: "Tolerancia",
                absolute_tolerance: "Tolerancia absoluta",
                bo_initial: "Muestras iniciales BO",
                bo_batch: "Tamaño de lote BO",
                bo_std_stop: "Parada por desv. BO",
                bo_acquisition: "Adquisición BO",
                de_strategy: "Estrategia DE",
                mutation: "Mutación (F)",
                recombination: "Recombinación (CR)",
                adaptive_weight_f: "Peso adaptativo F",
                adaptive_weight_cr: "Peso adaptativo CR",
                local_refinement: "Refinamiento local",
                local_algorithm: "Algoritmo local",
            },
        }
    }
}

impl AutoEqParameterTranslations {
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                loss_function: "Loss Function",
                number_filters: "Number of Filters",
                filter_type: "Filter Type",
                variance_lambda: "Variance Lambda",
                iir_parameters: "IIR Parameters",
                sample_rate_hz: "Sample Rate (Hz)",
                min_q: "Min Q",
                max_q: "Max Q",
                min_db: "Min dB",
                max_db: "Max dB",
                spacing_weight: "Spacing Weight",
                min_spacing_oct: "Min Spacing (oct)",
                fir_parameters: "FIR Parameters",
                regularization: "Regularization",
                crossover_configuration: "Crossover Configuration",
                crossover_frequency_hz: "Crossover Frequency (Hz)",
                crossover_type: "Crossover Type",
                fir_band: "FIR Band",
                bass_management: "Bass Management",
                manual_f3_hz: "Manual F3 (Hz)",
                order: "Order",
                safety_margin_oct: "Safety Margin (oct)",
                split_frequency_hz: "Split Frequency (Hz)",
                lf_max_q: "LF Max Q",
                hf_max_q: "HF Max Q",
                smoothing: "Smoothing",
                weights: "Weights",
                smoothing_resolution: "1/48 oct bass, 1/6 oct treble",
                smooth_window_oct: "Smooth Window (1/N oct)",
                seed: "Seed",
            },
            Language::French => Self {
                loss_function: "Fonction de perte",
                number_filters: "Nombre de filtres",
                filter_type: "Type de filtre",
                variance_lambda: "Lambda de variance",
                iir_parameters: "Paramètres IIR",
                sample_rate_hz: "Fréquence d’échantillonnage (Hz)",
                min_q: "Q min.",
                max_q: "Q max.",
                min_db: "dB min.",
                max_db: "dB max.",
                spacing_weight: "Poids d’espacement",
                min_spacing_oct: "Espacement min. (oct)",
                fir_parameters: "Paramètres FIR",
                regularization: "Régularisation",
                crossover_configuration: "Configuration du crossover",
                crossover_frequency_hz: "Fréquence de crossover (Hz)",
                crossover_type: "Type de crossover",
                fir_band: "Bande FIR",
                bass_management: "Gestion des basses",
                manual_f3_hz: "F3 manuel (Hz)",
                order: "Ordre",
                safety_margin_oct: "Marge de sécurité (oct)",
                split_frequency_hz: "Fréquence de séparation (Hz)",
                lf_max_q: "Q max. BF",
                hf_max_q: "Q max. HF",
                smoothing: "Lissage",
                weights: "Pondérations",
                smoothing_resolution: "1/48 oct. graves, 1/6 oct. aigus",
                smooth_window_oct: "Fenêtre de lissage (1/N oct)",
                seed: "Graine",
            },
            Language::German => Self {
                loss_function: "Verlustfunktion",
                number_filters: "Anzahl der Filter",
                filter_type: "Filtertyp",
                variance_lambda: "Varianz-Lambda",
                iir_parameters: "IIR-Parameter",
                sample_rate_hz: "Abtastrate (Hz)",
                min_q: "Min. Q",
                max_q: "Max. Q",
                min_db: "Min. dB",
                max_db: "Max. dB",
                spacing_weight: "Abstandsgewichtung",
                min_spacing_oct: "Min. Abstand (Okt.)",
                fir_parameters: "FIR-Parameter",
                regularization: "Regularisierung",
                crossover_configuration: "Frequenzweichen-Konfiguration",
                crossover_frequency_hz: "Trennfrequenz (Hz)",
                crossover_type: "Frequenzweichentyp",
                fir_band: "FIR-Band",
                bass_management: "Bassmanagement",
                manual_f3_hz: "Manuelle F3 (Hz)",
                order: "Ordnung",
                safety_margin_oct: "Sicherheitsabstand (Okt.)",
                split_frequency_hz: "Trennfrequenz (Hz)",
                lf_max_q: "LF Max. Q",
                hf_max_q: "HF Max. Q",
                smoothing: "Glättung",
                weights: "Gewichtungen",
                smoothing_resolution: "1/48 Okt. Bass, 1/6 Okt. Höhen",
                smooth_window_oct: "Glättungsfenster (1/N Okt.)",
                seed: "Startwert",
            },
            Language::Spanish => Self {
                loss_function: "Función de pérdida",
                number_filters: "Número de filtros",
                filter_type: "Tipo de filtro",
                variance_lambda: "Lambda de varianza",
                iir_parameters: "Parámetros IIR",
                sample_rate_hz: "Frecuencia de muestreo (Hz)",
                min_q: "Q mín.",
                max_q: "Q máx.",
                min_db: "dB mín.",
                max_db: "dB máx.",
                spacing_weight: "Peso de separación",
                min_spacing_oct: "Separación mín. (oct)",
                fir_parameters: "Parámetros FIR",
                regularization: "Regularización",
                crossover_configuration: "Configuración de crossover",
                crossover_frequency_hz: "Frecuencia de crossover (Hz)",
                crossover_type: "Tipo de crossover",
                fir_band: "Banda FIR",
                bass_management: "Gestión de graves",
                manual_f3_hz: "F3 manual (Hz)",
                order: "Orden",
                safety_margin_oct: "Margen de seguridad (oct)",
                split_frequency_hz: "Frecuencia de separación (Hz)",
                lf_max_q: "Q máx. BF",
                hf_max_q: "Q máx. AF",
                smoothing: "Suavizado",
                weights: "Pesos",
                smoothing_resolution: "1/48 oct graves, 1/6 oct agudos",
                smooth_window_oct: "Ventana de suavizado (1/N oct)",
                seed: "Semilla",
            },
        }
    }
}

impl AutoEqFormTranslations {
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self {
                preset: "Preset",
                filter_design: "Filter Design",
                optimization_quality: "Optimization Quality",
                home_cinema: "Home Cinema",
                delay_correction: "Delay Correction",
                target: "Target",
                optimization_goal: "Optimization Goal",
                capability: "Capability",
                strategy: "Strategy",
                per_measurement_weights: "Per-Measurement Weights",
                reference_channel: "Reference Channel",
                min_frequency_hz: "Min Frequency (Hz)",
                max_frequency_hz: "Max Frequency (Hz)",
                max_delay_ms: "Max Delay (ms)",
                primary_seat: "Primary Seat",
                max_deviation_db: "Max Deviation (dB)",
                slope_db_oct: "Slope (dB/oct)",
                reference_frequency_hz: "Reference Frequency (Hz)",
                bass_boost_db: "Bass Boost (dB)",
                shelf_frequency_hz: "Shelf Frequency (Hz)",
                system_type: "System Type",
                optimization_mode: "Optimization Mode",
                mixed: "Mixed",
                mixed_phase: "Mixed Phase",
                target_curve: "Target Curve",
                room_configuration: "Room Configuration",
                optimizer_configuration: "Optimizer Configuration",
                parameters: AutoEqParameterTranslations::for_language(Language::English),
                blocks: AutoEqBlockTranslations::for_language(Language::English),
                sections: AutoEqSectionTranslations::for_language(Language::English),
            },
            Language::French => Self {
                preset: "Préréglage",
                filter_design: "Conception des filtres",
                optimization_quality: "Qualité d’optimisation",
                home_cinema: "Home cinéma",
                delay_correction: "Correction du délai",
                target: "Cible",
                optimization_goal: "Objectif d’optimisation",
                capability: "Capacité",
                strategy: "Stratégie",
                per_measurement_weights: "Pondérations par mesure",
                reference_channel: "Canal de référence",
                min_frequency_hz: "Fréquence min. (Hz)",
                max_frequency_hz: "Fréquence max. (Hz)",
                max_delay_ms: "Délai max. (ms)",
                primary_seat: "Siège principal",
                max_deviation_db: "Écart max. (dB)",
                slope_db_oct: "Pente (dB/oct)",
                reference_frequency_hz: "Fréquence de référence (Hz)",
                bass_boost_db: "Renforcement des basses (dB)",
                shelf_frequency_hz: "Fréquence du plateau (Hz)",
                system_type: "Type de système",
                optimization_mode: "Mode d’optimisation",
                mixed: "Mixte",
                mixed_phase: "Phase mixte",
                target_curve: "Courbe cible",
                room_configuration: "Configuration de la pièce",
                optimizer_configuration: "Configuration de l’optimiseur",
                parameters: AutoEqParameterTranslations::for_language(Language::French),
                blocks: AutoEqBlockTranslations::for_language(Language::French),
                sections: AutoEqSectionTranslations::for_language(Language::French),
            },
            Language::German => Self {
                preset: "Voreinstellung",
                filter_design: "Filterentwurf",
                optimization_quality: "Optimierungsqualität",
                home_cinema: "Heimkino",
                delay_correction: "Verzögerungskorrektur",
                target: "Ziel",
                optimization_goal: "Optimierungsziel",
                capability: "Verfahren",
                strategy: "Strategie",
                per_measurement_weights: "Gewichtungen pro Messung",
                reference_channel: "Referenzkanal",
                min_frequency_hz: "Min. Frequenz (Hz)",
                max_frequency_hz: "Max. Frequenz (Hz)",
                max_delay_ms: "Max. Verzögerung (ms)",
                primary_seat: "Primärsitz",
                max_deviation_db: "Max. Abweichung (dB)",
                slope_db_oct: "Steigung (dB/Okt.)",
                reference_frequency_hz: "Referenzfrequenz (Hz)",
                bass_boost_db: "Bassanhebung (dB)",
                shelf_frequency_hz: "Shelving-Frequenz (Hz)",
                system_type: "Systemtyp",
                optimization_mode: "Optimierungsmodus",
                mixed: "Gemischt",
                mixed_phase: "Mischphase",
                target_curve: "Zielkurve",
                room_configuration: "Raumkonfiguration",
                optimizer_configuration: "Optimiererkonfiguration",
                parameters: AutoEqParameterTranslations::for_language(Language::German),
                blocks: AutoEqBlockTranslations::for_language(Language::German),
                sections: AutoEqSectionTranslations::for_language(Language::German),
            },
            Language::Spanish => Self {
                preset: "Preajuste",
                filter_design: "Diseño de filtros",
                optimization_quality: "Calidad de optimización",
                home_cinema: "Cine en casa",
                delay_correction: "Corrección de retardo",
                target: "Objetivo",
                optimization_goal: "Objetivo de optimización",
                capability: "Capacidad",
                strategy: "Estrategia",
                per_measurement_weights: "Pesos por medición",
                reference_channel: "Canal de referencia",
                min_frequency_hz: "Frecuencia mín. (Hz)",
                max_frequency_hz: "Frecuencia máx. (Hz)",
                max_delay_ms: "Retardo máx. (ms)",
                primary_seat: "Asiento principal",
                max_deviation_db: "Desviación máx. (dB)",
                slope_db_oct: "Pendiente (dB/oct)",
                reference_frequency_hz: "Frecuencia de referencia (Hz)",
                bass_boost_db: "Refuerzo de graves (dB)",
                shelf_frequency_hz: "Frecuencia de estante (Hz)",
                system_type: "Tipo de sistema",
                optimization_mode: "Modo de optimización",
                mixed: "Mixto",
                mixed_phase: "Fase mixta",
                target_curve: "Curva objetivo",
                room_configuration: "Configuración de sala",
                optimizer_configuration: "Configuración del optimizador",
                parameters: AutoEqParameterTranslations::for_language(Language::Spanish),
                blocks: AutoEqBlockTranslations::for_language(Language::Spanish),
                sections: AutoEqSectionTranslations::for_language(Language::Spanish),
            },
        }
    }
}

/// All translatable strings in the application
#[derive(Debug, Clone)]
pub struct Translations {
    // App title

    // Menu bar
    pub menu_file: &'static str,
    pub menu_show: &'static str,
    pub menu_view: &'static str,
    pub menu_open_config: &'static str,
    pub menu_help: &'static str,
    pub menu_quit: &'static str,
    pub menu_about: &'static str,
    pub menu_keyboard_shortcuts: &'static str,

    // Screen names
    pub screen_home: &'static str,
    pub screen_player: &'static str,
    pub screen_library: &'static str,
    pub screen_queue: &'static str,
    pub screen_studio: &'static str,
    pub screen_studio_rack: &'static str,
    pub screen_studio_full: &'static str,
    pub screen_tools: &'static str,
    pub screen_recording: &'static str,
    pub screen_room_eq: &'static str,
    pub screen_listening_test: &'static str,
    pub screen_headphone_eq: &'static str,
    pub screen_spinorama: &'static str,
    pub screen_settings: &'static str,
    pub screen_now_playing: &'static str,
    pub screen_playlists: &'static str,
    pub screen_streams: &'static str,
    pub listening_test: ListeningTestTranslations,
    pub autoeq_form: AutoEqFormTranslations,

    // Library screen
    pub library_albums: &'static str,
    pub library_tracks: &'static str,
    pub library_artists: &'static str,
    pub library_genres: &'static str,
    pub library_composers: &'static str,
    pub library_years: &'static str,
    pub library_search: &'static str,
    pub library_scan: &'static str,
    pub library_scanning: &'static str,
    pub library_stereo_multi: &'static str,

    // Sort options

    // Filter options

    // Queue screen
    pub queue_title: &'static str,
    pub queue_empty: &'static str,
    pub queue_now_playing: &'static str,
    pub queue_no_track_playing: &'static str,
    pub queue_select_album: &'static str,
    pub queue_replay_gain: &'static str,
    pub queue_channels: &'static str,
    pub queue_disc: &'static str,
    pub queue_albums: &'static str,
    pub queue_clear: &'static str,
    pub queue_undo_clear: &'static str,
    pub queue_undo_remove: &'static str,
    pub queue_save_as_playlist: &'static str,
    pub queue_move_up: &'static str,
    pub queue_move_down: &'static str,

    // Level meters

    // Devices screen
    pub devices_title: &'static str,

    // Spectrum screen

    // Directory screen
    pub directories_add: &'static str,

    // Plugins screen

    // Settings screen
    pub settings_theme: &'static str,
    pub settings_language: &'static str,
    pub settings_active: &'static str,

    // Settings - Library tab
    pub settings_total_albums: &'static str,
    pub settings_total_tracks: &'static str,
    pub settings_directories: &'static str,
    pub settings_managed_directories: &'static str,
    pub settings_remove: &'static str,
    pub settings_library_actions: &'static str,
    pub settings_rescan_all: &'static str,

    // Settings - ReplayGain
    pub settings_replaygain: &'static str,
    pub settings_enable_replaygain: &'static str,
    pub settings_replaygain_desc: &'static str,
    pub settings_on: &'static str,
    pub settings_off: &'static str,
    pub settings_mode: &'static str,
    pub settings_mode_desc: &'static str,
    pub settings_track: &'static str,
    pub settings_album: &'static str,
    pub settings_compute_replaygain: &'static str,
    pub settings_compute_replaygain_desc: &'static str,
    pub settings_compute: &'static str,

    // Settings - Audio Analysis
    pub settings_audio_analysis: &'static str,
    pub settings_compute_bliss: &'static str,
    pub settings_compute_bliss_desc: &'static str,
    pub settings_compute_waveform: &'static str,
    pub settings_compute_waveform_desc: &'static str,

    // Settings - Database
    pub settings_database_maintenance: &'static str,
    pub settings_clean_database: &'static str,
    pub settings_clean_database_desc: &'static str,
    pub settings_clean: &'static str,

    // Settings - Audio Device
    pub settings_default_badge: &'static str,

    // Settings tabs
    pub settings_tab_library: &'static str,
    pub settings_tab_theme: &'static str,
    pub settings_tab_language: &'static str,
    pub settings_tab_keybindings: &'static str,
    pub settings_tab_audio_device: &'static str,
    pub settings_tab_misc: &'static str,
    pub settings_tab_federation: &'static str,
    pub settings_tab_servers: &'static str,
    pub settings_tab_metadata: &'static str,
    pub settings_tab_release_channel: &'static str,
    pub settings_release_channel_title: &'static str,
    pub settings_release_channel_description: &'static str,

    // Playback controls
    pub playback_no_track: &'static str,
    pub playback_default_device: &'static str,

    // Dialog titles

    // Dialog content

    // Button labels

    // Keyboard hints

    // Status messages

    // Global keybindings

    // Mute/Solo/Dim

    // Spinorama and AutoEQ surfaces
    pub autoeq_allow_delay: &'static str,
    pub autoeq_allow_lf_boost: &'static str,
    pub autoeq_asymmetric_loss: &'static str,
    pub autoeq_auto_detect_f3: &'static str,
    pub autoeq_broadband_target: &'static str,
    pub autoeq_curve_smoothing: &'static str,
    pub autoeq_enable_delay: &'static str,
    pub autoeq_enable_multi_measurement: &'static str,
    pub autoeq_enable_time_alignment: &'static str,
    pub autoeq_eq_design_desc: &'static str,
    pub autoeq_excursion_protection: &'static str,
    pub autoeq_filter_config_desc: &'static str,
    pub autoeq_fine_tune_optimizer: &'static str,
    pub autoeq_fixed_octave_smoothing: &'static str,
    pub autoeq_hf_shelving: &'static str,
    pub autoeq_higher_quality: &'static str,
    pub autoeq_how_many_filters: &'static str,
    pub autoeq_how_optimizer_evaluates: &'static str,
    pub autoeq_listening_distance: &'static str,
    pub autoeq_multi_measurement: &'static str,
    pub autoeq_multi_seat: &'static str,
    pub autoeq_multi_seat_desc: &'static str,
    pub autoeq_optimization_goals: &'static str,
    pub autoeq_optimize_polarity: &'static str,
    pub autoeq_penalize_peaks: &'static str,
    pub autoeq_phase_alignment: &'static str,
    pub autoeq_psychoacoustic_smoothing: &'static str,
    pub autoeq_reproducible_seed: &'static str,
    pub autoeq_requires_delay_support: &'static str,
    pub autoeq_schroeder_split: &'static str,
    pub autoeq_select_filter_engine: &'static str,
    pub autoeq_shelf_filters: &'static str,
    pub autoeq_strategy_multiple: &'static str,
    pub autoeq_target_options: &'static str,
    pub autoeq_target_tilt: &'static str,
    pub autoeq_timbre_matching: &'static str,
    pub autoeq_voice_of_god: &'static str,
    pub autoeq_voice_of_god_correction: &'static str,
    pub autoeq_what_optimize: &'static str,
    pub spinorama_apply_desc: &'static str,
    pub spinorama_apply_export: &'static str,
    pub spinorama_available_speakers: &'static str,
    pub spinorama_cea2034: &'static str,
    pub spinorama_choose_optimize: &'static str,
    pub spinorama_configure_optimization: &'static str,
    pub spinorama_eq_filters: &'static str,
    pub spinorama_error_loading_data: &'static str,
    pub spinorama_export: &'static str,
    pub spinorama_failed_load: &'static str,
    pub spinorama_frequency_response: &'static str,
    pub spinorama_generate_speaker_eq: &'static str,
    pub spinorama_go_back_optimize: &'static str,
    pub spinorama_horizontal: &'static str,
    pub spinorama_loading: &'static str,
    pub spinorama_loading_curves: &'static str,
    pub spinorama_no_results: &'static str,
    pub spinorama_optimization_mode: &'static str,
    pub spinorama_optimization_process: &'static str,
    pub spinorama_optimization_results: &'static str,
    pub spinorama_pir: &'static str,
    pub spinorama_review_desc: &'static str,
    pub spinorama_review_results: &'static str,
    pub spinorama_search_desc: &'static str,
    pub spinorama_select_curve: &'static str,
    pub spinorama_select_export: &'static str,
    pub spinorama_select_speaker: &'static str,
    pub spinorama_selected_speaker: &'static str,
    pub spinorama_set_parameters: &'static str,
    pub spinorama_speaker_search: &'static str,
    pub spinorama_target_curve: &'static str,
    pub spinorama_title: &'static str,
    pub spinorama_vertical: &'static str,

    // Room EQ surface
    pub roomeq_apply_as_graph: &'static str,
    pub roomeq_apply_graph_help: &'static str,
    pub roomeq_apply_to_rack: &'static str,
    pub roomeq_arrival_ms: &'static str,
    pub roomeq_backup_current_rack: &'static str,
    pub roomeq_backup_rack_help: &'static str,
    pub roomeq_channel: &'static str,
    pub roomeq_channel_configuration: &'static str,
    pub roomeq_channel_result: &'static str,
    pub roomeq_choose_workflow: &'static str,
    pub roomeq_click_next_to_review: &'static str,
    pub roomeq_configuration_check: &'static str,
    pub roomeq_configuration_summary: &'static str,
    pub roomeq_custom_target_editor: &'static str,
    pub roomeq_customize_target: &'static str,
    pub roomeq_delay_detection_incomplete: &'static str,
    pub roomeq_delay_ms: &'static str,
    pub roomeq_done_button: &'static str,
    pub roomeq_eq_exists_in_rack: &'static str,
    pub roomeq_error: &'static str,
    pub roomeq_export_and_apply: &'static str,
    pub roomeq_export_button: &'static str,
    pub roomeq_export_desc: &'static str,
    pub roomeq_export_options: &'static str,
    pub roomeq_far_field_desc: &'static str,
    pub roomeq_format_label: &'static str,
    pub roomeq_playback_target: &'static str,
    pub roomeq_open_saved_field: &'static str,
    pub roomeq_select_saved_graph: &'static str,
    pub roomeq_select_field_report: &'static str,
    pub roomeq_target_routed: &'static str,
    pub roomeq_target_routing_unsupported: &'static str,
    pub roomeq_target_limiter: &'static str,
    pub roomeq_target_normalized_profile: &'static str,
    pub roomeq_target_final_check: &'static str,
    pub roomeq_from_json_file: &'static str,
    pub roomeq_from_recording_session: &'static str,
    pub roomeq_full_configuration: &'static str,
    pub roomeq_full_parameters: &'static str,
    pub roomeq_full_wizard: &'static str,
    pub roomeq_gain_db: &'static str,
    pub roomeq_graph_help: &'static str,
    pub roomeq_iir_desc: &'static str,
    pub roomeq_import_button: &'static str,
    pub roomeq_import_from_json_desc: &'static str,
    pub roomeq_load_measurement_data: &'static str,
    pub roomeq_mid_field_desc: &'static str,
    pub roomeq_mixed_phase_desc: &'static str,
    pub roomeq_multi_position: &'static str,
    pub roomeq_near_field_desc: &'static str,
    pub roomeq_no_delay_data: &'static str,
    pub roomeq_no_eq_in_rack: &'static str,
    pub roomeq_optimization_completed: &'static str,
    pub roomeq_optimization_process: &'static str,
    pub roomeq_optimization_progress: &'static str,
    pub roomeq_per_channel_alignment_delays: &'static str,
    pub roomeq_presets_button: &'static str,
    pub roomeq_review_desc: &'static str,
    pub roomeq_review_results: &'static str,
    pub roomeq_run_optimization: &'static str,
    pub roomeq_run_optimization_desc: &'static str,
    pub roomeq_save_rack_backup: &'static str,
    pub roomeq_select_channel: &'static str,
    pub roomeq_simple_wizard: &'static str,
    pub roomeq_snr_db: &'static str,
    pub roomeq_start_optimization: &'static str,

    // Recording surface
    pub recording_actions: &'static str,
    pub recording_all_channels_recorded: &'static str,
    pub recording_avg_spl: &'static str,
    pub recording_base_directory: &'static str,
    pub recording_bass_anchor: &'static str,
    pub recording_bass_precision: &'static str,
    pub recording_browse: &'static str,
    pub recording_calibration_help: &'static str,
    pub recording_capture_desc: &'static str,
    pub recording_ch_short: &'static str,
    pub recording_channel_column: &'static str,
    pub recording_channel_frequency_range: &'static str,
    pub recording_channel_label: &'static str,
    pub recording_channel_metrics: &'static str,
    pub recording_channel_status: &'static str,
    pub recording_channels_label: &'static str,
    pub recording_channels_recorded: &'static str,
    pub recording_clarity: &'static str,
    pub recording_clear: &'static str,
    pub recording_config_desc: &'static str,
    pub recording_convert_button: &'static str,
    pub recording_convert_format_title: &'static str,
    pub recording_distortion: &'static str,
    pub recording_duration_label: &'static str,
    pub recording_end_label: &'static str,
    pub recording_enter_name_placeholder: &'static str,
    pub recording_evaluating_desc: &'static str,
    pub recording_file_label: &'static str,
    pub recording_files_config_data: &'static str,
    pub recording_files_to_save: &'static str,
    pub recording_full_path: &'static str,
    pub recording_group_delay: &'static str,
    pub recording_impulse_response: &'static str,
    pub recording_input_device: &'static str,
    pub recording_interface: &'static str,
    pub recording_level_label: &'static str,
    pub recording_load_from_file: &'static str,
    pub recording_load_previous: &'static str,
    pub recording_magnitude: &'static str,
    pub recording_mic_in: &'static str,
    pub recording_name_eyebrow: &'static str,
    pub recording_name_label: &'static str,
    pub recording_name_placeholder: &'static str,
    pub recording_no_calibration_placeholder: &'static str,
    pub recording_no_directory: &'static str,
    pub recording_no_dir_warning: &'static str,
    pub recording_no_output_dir: &'static str,
    pub recording_no_recordings_warning: &'static str,
    pub recording_noise_floor: &'static str,
    pub recording_not_set: &'static str,
    pub recording_num_channels: &'static str,
    pub recording_older_format: &'static str,
    pub recording_output_device: &'static str,
    pub recording_phase: &'static str,
    pub recording_post_silence: &'static str,
    pub recording_pre_silence: &'static str,
    pub recording_probe_delay: &'static str,
    pub recording_re_record: &'static str,
    pub recording_record: &'static str,
    pub recording_record_all_channels: &'static str,
    pub recording_redo_all: &'static str,
    pub recording_room_dimensions: &'static str,
    pub recording_room_dimensions_help: &'static str,
    pub recording_rt60: &'static str,
    pub recording_run_probe: &'static str,
    pub recording_sample_rate: &'static str,
    pub recording_save_all: &'static str,
    pub recording_save_location: &'static str,
    pub recording_save_location_eyebrow: &'static str,
    pub recording_save_name_help: &'static str,
    pub recording_save_recordings: &'static str,
    pub recording_saving_desc: &'static str,
    pub recording_select_config_placeholder: &'static str,
    pub recording_select_playback_placeholder: &'static str,
    pub recording_select_rate_placeholder: &'static str,
    pub recording_select_recording_placeholder: &'static str,
    pub recording_setup_description_help: &'static str,
    pub recording_setup_description_label: &'static str,
    pub recording_setup_placeholder: &'static str,
    pub recording_signal_type_label: &'static str,
    pub recording_size_label: &'static str,
    pub recording_smoothing_label: &'static str,
    pub recording_some_channels_missing: &'static str,
    pub recording_speaker_config: &'static str,
    pub recording_speakers_catalog_unavailable: &'static str,
    pub recording_speakers_filter_help: &'static str,
    pub recording_speakers_loading_catalog: &'static str,
    pub recording_speakers_per_channel: &'static str,
    pub recording_speakers_placeholder: &'static str,
    pub recording_spectrogram: &'static str,
    pub recording_spl_calibration: &'static str,
    pub recording_start_label: &'static str,
    pub recording_state_complete: &'static str,
    pub recording_state_error: &'static str,
    pub recording_state_not_recorded: &'static str,
    pub recording_state_recording: &'static str,
    pub recording_status_label: &'static str,
    pub recording_stop_recording: &'static str,
    pub recording_summary_title: &'static str,

    // General/shared
    pub general_cancel: &'static str,
}

impl Translations {
    /// Get translations for a specific language
    #[must_use]
    pub fn for_language(language: Language) -> Self {
        match language {
            Language::Pseudo => Self::pseudo(),
            Language::English => Self::english(),
            Language::French => Self::french(),
            Language::German => Self::german(),
            Language::Spanish => Self::spanish(),
        }
    }

    /// English translations (default)
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn english() -> Self {
        Self {
            autoeq_form: AutoEqFormTranslations::for_language(Language::English),

            // Menu bar
            menu_file: "File",
            menu_show: "Show",
            menu_view: "View",
            menu_open_config: "Open Config",
            menu_help: "Help",
            menu_quit: "Quit",
            menu_about: "About",
            menu_keyboard_shortcuts: "Keyboard Shortcuts",

            screen_home: "Home",
            screen_player: "Player",
            screen_library: "Library",
            screen_queue: "Queue",
            screen_studio: "Studio",
            screen_studio_rack: "Studio Rack",
            screen_studio_full: "Plugin Graph",
            screen_tools: "Studio & Measurement",
            screen_recording: "Recording",
            screen_room_eq: "Room EQ",
            screen_listening_test: "Ear Training",
            screen_headphone_eq: "Headphone EQ",
            screen_spinorama: "Spinorama EQ",
            screen_settings: "Settings",
            screen_now_playing: "Now Playing",
            screen_playlists: "Playlists",
            screen_streams: "Streams",
            listening_test: ListeningTestTranslations {
                language: Language::English,
                eq: EqTrainingTranslations {
                    language: Language::English,
                    mode_eq: "EQ Band Trainer",
                    mode_blind: "Blind A/B + ABX",
                    suite_subtitle: "Critical-listening practice",
                    title: "EQ Band Trainer",
                    subtitle: "Compare the original and filtered signal, then identify the changed band.",
                    session_setup: "Session setup",
                    source: "Source",
                    no_track: "No track selected",
                    bands: "Bands",
                    change: "Change",
                    gain: "Gain",
                    trials: "Trials",
                    start: "Start session",
                    restart: "Restart session",
                    comparison: EqTrainingComparisonTranslations {
                        requires_ab: "Playback comparison uses an A/B Compare plugin in the active rack.",
                        add_ab_plugin: "Add an A/B Compare plugin to the active rack before training.",
                        filtered_active: "Filtered cue active.",
                        original_active: "Original cue active.",
                    },
                    question: "Which band was changed?",
                    complete: "Session complete",
                    start_prompt: "Start a session to begin",
                    original: "Original",
                    filtered: "Filtered",
                    submit: "Submit",
                    next: "Next",
                    shortcuts: "Space Play/Pause · 1/2 Compare · ←/→ Select · Enter Submit · N Next",
                    configure_start: "Configure a session, then press Start.",
                    session_started: "Session started. Compare the two cues.",
                    correct: "Correct",
                    learning: EqTrainingLearningTranslations {
                        answer: "Answer",
                        courses: "Courses",
                        progress: "Progress",
                        guided_courses: "Guided courses",
                        guided_courses_subtitle: "Build from broad, obvious EQ changes toward fine-band mastery.",
                        start_course: "Start course",
                        training_progress: "Training progress",
                        coach_recommendation: "Coach recommendation",
                        recent_sessions: "Recent sessions",
                        audition_path_hint: "A temporary isolated audition path is created automatically and removed when you leave.",
                        add_current: "Add current",
                        previous: "Previous",
                        set_loop_start: "Set loop start",
                        set_loop_end: "Set loop end",
                        toggle_loop: "Toggle loop",
                    },
                },
                setup: ListeningTestSetupTranslations {
                    title: "Level-matched Listening Test",
                    subtitle: "Compare two racks or routed graphs with concealed, repeatable assignments.",
                    load_session: "Load session",
                    save_session: "Save session",
                    use_current: "Use current rack/graph",
                    load_path: "Load path JSON",
                    simple_rack: "Simple linear rack",
                    add_processor: "Add processor",
                    edit_graph: "Edit as routed graph",
                    edit_json: "Expert JSON…",
                    editing: "Editing",
                    remove: "Remove",
                    graph_hint: "Double-click a node to edit its parameter JSON.",
                    done: "Done",
                    cancel: "Cancel",
                    level_title: "Repeatable level match",
                    level_description: "Renders both paths offline from the same synchronized media segment using the selected programme-level metric.",
                    level: ListeningTestLevelTranslations {
                        target_metric: "Programme-level metric",
                        momentary_lufs: "Momentary LUFS (EBU R128)",
                        short_term_lufs: "Short-term LUFS (EBU R128)",
                        rms_dbfs: "RMS level (dBFS)",
                        segment_start: "Segment start",
                        use_current_position: "Use current position",
                        window: "Measurement window",
                        tolerance: "Match tolerance",
                        max_correction: "Correction safety clamp",
                        media_segment: "Media segment",
                        media_identity: "Content identity",
                        correction: "Path B correction",
                        residual: "Residual error",
                        within_tolerance: "Within tolerance",
                        outside_tolerance: "Outside tolerance",
                        load_saved_media: "Load saved media segment",
                        media_loaded: "Loaded saved media at the recorded segment start",
                        media_unavailable: "Saved media file is unavailable",
                        media_identity_mismatch: "Saved media content no longer matches this session",
                        seconds_unit: "s",
                    },
                    measure_prepare: "Measure and prepare",
                    plugin: "plugin",
                    plugins: "plugins",
                    nodes: "nodes",
                    routes: "routes",
                    current_chain: "Current chain",
                    path_json_filter: "A/B path JSON",
                    session_filter: "Listening session",
                },
                trial: ListeningTestTrialTranslations {
                    title: "Blind trial",
                    start_blind_ab: "Start blind A/B",
                    start_abx: "Start ABX",
                    no_session: "Load a validated session after level matching, or prepare one from the selected paths and synchronized media segment.",
                    play_first: "Play first",
                    play_second: "Play second",
                    reference_a: "Reference A",
                    reference_b: "Reference B",
                    unknown_x: "Unknown X",
                    prefer_first: "Prefer first",
                    prefer_second: "Prefer second",
                    x_is_a: "X is A",
                    x_is_b: "X is B",
                    confidence: "% confidence",
                    notes_placeholder: "Optional notes (revealed only with the committed record)",
                    trials: "trials",
                },
                status: ListeningTestStatusTranslations {
                    select_paths: "Select two DSP chains to begin.",
                    captured: "Captured the current DSP topology without flattening routes.",
                    load_or_prepare: "Load or prepare a level-matched session first.",
                    select_paths_and_track: "Select both paths and play or queue a local track first.",
                    measuring: "Rendering synchronized paths and measuring the configured level metric…",
                    no_session: "No listening-test session is loaded.",
                    add_ab_plugin: "Add one A/B Compare plugin to the active rack before playing cues.",
                    cue_active: "Cue active with fixed saved level correction and synchronized transport.",
                    answer_committed: "Answer committed; the assignment is now available in the saved record.",
                    path_loaded: "Loaded and validated path configuration.",
                    session_loaded: "Loaded validated reproducible session.",
                    session_saved: "Saved validated session without pending assignment disclosure.",
                    graph_updated: "Updated routed graph topology; level matching must be prepared again.",
                    params_object: "Plugin parameters must be a JSON object.",
                    params_invalid: "Parameter JSON is not valid yet",
                    params_updated: "Updated node parameters; prepare the level match again before testing.",
                    rack_updated: "Updated rack parameters; prepare the level match again before testing.",
                    processor_added: "Added a processor; prepare the level match again.",
                    processor_removed: "Removed a processor; prepare the level match again.",
                    rack_reordered: "Reordered the rack; prepare the level match again.",
                    graph_converted: "Converted the linear path to an editable routed graph without changing order.",
                    prepared: "Prepared fixed short-term LUFS correction for path B",
                    trial_started: "Trial started; assignments are concealed",
                    select_path: "Select or load a path first.",
                    select_graph_path: "Select a graph path first.",
                    not_selected: "Not selected",
                    pass_through: "Pass-through",
                    linear_rack: "Linear rack",
                    routed_graph: "Routed graph",
                },
            },
            library_albums: "Albums",
            library_tracks: "Tracks",
            library_artists: "Artists",
            library_genres: "Genres",
            library_composers: "Composers",
            library_years: "Years",
            library_search: "Search",
            library_scan: "Scan",
            library_scanning: "Scanning...",
            library_stereo_multi: "Stereo / Multi",

            queue_title: "Queue",
            queue_empty: "Queue is empty",
            queue_now_playing: "Now Playing",
            queue_no_track_playing: "No track playing",
            queue_select_album: "Select an album from the queue",
            queue_replay_gain: "ReplayGain:",
            queue_channels: "Channels:",
            queue_disc: "Disc",
            queue_albums: "albums",
            queue_clear: "Clear queue",
            queue_undo_clear: "Undo clear",
            queue_undo_remove: "Undo remove",
            queue_save_as_playlist: "Save as playlist",
            queue_move_up: "Move up",
            queue_move_down: "Move down",

            devices_title: "Audio Output Devices",
            directories_add: "Add Directory",
            settings_theme: "Theme",
            settings_language: "Language",
            settings_active: "Active",

            settings_total_albums: "TOTAL ALBUMS",
            settings_total_tracks: "TOTAL TRACKS",
            settings_directories: "DIRECTORIES",
            settings_managed_directories: "Managed Directories",
            settings_remove: "Remove",
            settings_library_actions: "Library Actions",
            settings_rescan_all: "Rescan All",

            settings_replaygain: "ReplayGain",
            settings_enable_replaygain: "Enable ReplayGain",
            settings_replaygain_desc: "Automatically adjust volume to a standard level",
            settings_on: "On",
            settings_off: "Off",
            settings_mode: "Mode",
            settings_mode_desc: "Track (per-song) or Album (per-work) normalization",
            settings_track: "Track",
            settings_album: "Album",
            settings_compute_replaygain: "Compute ReplayGain",
            settings_compute_replaygain_desc: "Analyze and tag tracks lacking ReplayGain data",
            settings_compute: "Compute",

            settings_audio_analysis: "Audio Analysis",
            settings_compute_bliss: "Compute Bliss Analysis",
            settings_compute_bliss_desc: "Extract tempo, spectral features for music similarity",
            settings_compute_waveform: "Compute Waveform",
            settings_compute_waveform_desc: "Generate visual waveforms for tracks",

            settings_database_maintenance: "Database Maintenance",
            settings_clean_database: "Clear Local Library",
            settings_clean_database_desc: "Remove local albums, tracks, scan history, and stale cache data. Saved server connections are kept.",
            settings_clean: "Clear",

            settings_default_badge: "Default",

            settings_tab_library: "Local Library",
            settings_tab_theme: "Appearance",
            settings_tab_language: "Language",
            settings_tab_keybindings: "Keybindings",
            settings_tab_audio_device: "Audio Device",
            settings_tab_misc: "Resources",
            settings_tab_federation: "Streaming",
            settings_tab_servers: "Server",
            settings_tab_metadata: "Metadata",
            settings_tab_release_channel: "Features",
            settings_release_channel_title: "Feature availability",
            settings_release_channel_description: "Choose which maturity level is visible. Beta includes Stable features; Alpha includes all levels. This does not install an update.",
            playback_no_track: "No track playing",
            playback_default_device: "Default",

            // Spinorama and AutoEQ surfaces
            autoeq_allow_delay: "Allow Delay",
            autoeq_allow_lf_boost: "Allow LF Boost",
            autoeq_asymmetric_loss: "Asymmetric Loss",
            autoeq_auto_detect_f3: "Auto-detect F3",
            autoeq_broadband_target: "Broadband Target Matching",
            autoeq_curve_smoothing: "Curve Smoothing",
            autoeq_enable_delay: "Enable Delay Correction",
            autoeq_enable_multi_measurement: "Enable Multi-Measurement",
            autoeq_enable_time_alignment: "Enable inter-speaker time alignment",
            autoeq_eq_design_desc: "EQ design and optimisation algorithm settings",
            autoeq_excursion_protection: "Excursion Protection",
            autoeq_filter_config_desc: "Configure filter characteristics and frequency ranges",
            autoeq_fine_tune_optimizer: "Fine-tune the optimization engine",
            autoeq_fixed_octave_smoothing: "Fixed-width octave smoothing",
            autoeq_hf_shelving: "HF Shelving Only",
            autoeq_higher_quality: "Higher quality takes longer but finds better corrections",
            autoeq_how_many_filters: "How many filters and what kind?",
            autoeq_how_optimizer_evaluates: "How the optimizer evaluates correction quality",
            autoeq_listening_distance: "Listening distance and target slope",
            autoeq_multi_measurement: "Multi-Measurement Optimization",
            autoeq_multi_seat: "Multi-Seat Optimization",
            autoeq_multi_seat_desc: "Multi-speaker alignment, timbre matching, and seat optimization",
            autoeq_optimization_goals: "Optimization goals and target curve",
            autoeq_optimize_polarity: "Optimize Polarity",
            autoeq_penalize_peaks: "Penalize peaks more than dips",
            autoeq_phase_alignment: "Phase Alignment",
            autoeq_psychoacoustic_smoothing: "Psychoacoustic Smoothing",
            autoeq_reproducible_seed: "Reproducible Seed",
            autoeq_requires_delay_support: "Requires a computer or HW interface that supports delay",
            autoeq_schroeder_split: "Schroeder Split",
            autoeq_select_filter_engine: "Select the filter engine for your correction",
            autoeq_shelf_filters: "Shelf filters for broad tonal balance",
            autoeq_strategy_multiple: "Strategy for combining multiple measurement positions",
            autoeq_target_options: "Target curve and room correction options",
            autoeq_target_tilt: "Target Tilt",
            autoeq_timbre_matching: "Timbre matching across channels",
            autoeq_voice_of_god: "Voice of God",
            autoeq_voice_of_god_correction: "Voice of God Correction",
            autoeq_what_optimize: "What should the EQ optimize for?",
            spinorama_apply_desc: "Apply the EQ to playback or export to various formats.",
            spinorama_apply_export: "Apply & Export",
            spinorama_available_speakers: "Available Speakers",
            spinorama_cea2034: "CEA2034 Spinorama",
            spinorama_choose_optimize: "Choose what the optimizer should optimize for.",
            spinorama_configure_optimization: "Configure Optimization",
            spinorama_eq_filters: "EQ Filters",
            spinorama_error_loading_data: "Error Loading Data",
            spinorama_export: "Export",
            spinorama_failed_load: "Failed to load spinorama data",
            spinorama_frequency_response: "Frequency Response",
            spinorama_generate_speaker_eq: "Generate Speaker EQ",
            spinorama_go_back_optimize: "Go back and run optimization to generate an EQ curve.",
            spinorama_horizontal: "Horizontal",
            spinorama_loading: "Loading Spinorama Data...",
            spinorama_loading_curves: "Loading spinorama curves...",
            spinorama_no_results: "No Results",
            spinorama_optimization_mode: "Optimization Mode",
            spinorama_optimization_process: "Optimization Process",
            spinorama_optimization_results: "Optimization Results",
            spinorama_pir: "PIR (In-Room)",
            spinorama_review_desc: "Review the optimized EQ results and frequency response.",
            spinorama_review_results: "Review Results",
            spinorama_search_desc: "Search for your speaker model from spinorama.org measurements.",
            spinorama_select_curve: "Select which measurement curve to flatten.",
            spinorama_select_export: "Select export format and save your EQ.",
            spinorama_select_speaker: "Select Speaker",
            spinorama_selected_speaker: "Selected Speaker",
            spinorama_set_parameters: "Set the optimization parameters for your speaker EQ.",
            spinorama_speaker_search: "Speaker Search",
            spinorama_target_curve: "Target Curve",
            spinorama_title: "Spinorama",
            spinorama_vertical: "Vertical",

            // Room EQ surface
            roomeq_apply_as_graph: "Apply as Graph",
            roomeq_apply_graph_help: "This optimization includes crossovers and per-driver processing that requires the full graph view.",
            roomeq_apply_to_rack: "Apply to Rack",
            roomeq_arrival_ms: "Arrival (ms)",
            roomeq_backup_current_rack: "Backup Current Rack",
            roomeq_backup_rack_help: "Save a copy of your current plugin rack before applying changes.",
            roomeq_channel: "Channel",
            roomeq_channel_configuration: "Channel Configuration",
            roomeq_channel_result: "Channel Result",
            roomeq_choose_workflow: "Choose Your Workflow",
            roomeq_click_next_to_review: "Click Next to review the results.",
            roomeq_configuration_check: "Configuration Check",
            roomeq_configuration_summary: "Configuration Summary",
            roomeq_custom_target_editor: "Custom Target Curve Editor",
            roomeq_customize_target: "Customize target curve...",
            roomeq_delay_detection_incomplete: "Delay Detection did not complete",
            roomeq_delay_ms: "Delay (ms)",
            roomeq_done_button: "Done",
            roomeq_eq_exists_in_rack: "An EQ plugin exists in your rack. It will be updated with the new filters.",
            roomeq_error: "Error",
            roomeq_export_and_apply: "Export & Apply",
            roomeq_export_button: "Export...",
            roomeq_export_desc: "Export the DSP chain or apply directly to the player.",
            roomeq_export_options: "Export Options",
            roomeq_far_field_desc: "Far-field:  >3m (theater)",
            roomeq_format_label: "Format:",
            roomeq_playback_target: "Playback target",
            roomeq_open_saved_field: "Open saved commissioning report",
            roomeq_select_saved_graph: "Select saved DSP graph",
            roomeq_select_field_report: "Select commissioning report",
            roomeq_target_routed: "This target supports standard bass routing.",
            roomeq_target_routing_unsupported: "This target cannot represent routed bass management.",
            roomeq_target_limiter: "The configured protection may require a limiter this target cannot preserve. Native playback can retain protection.",
            roomeq_target_normalized_profile: "Wavelet normalizes imported profiles. Use the profile for relative EQ and set playback level on the device.",
            roomeq_target_final_check: "Check the final graph, sample rate, and resources before export.",
            roomeq_from_json_file: "From JSON File",
            roomeq_from_recording_session: "From Recording Session",
            roomeq_full_configuration: "Full Configuration",
            roomeq_full_parameters: "Full Parameters (Optimizer)",
            roomeq_full_wizard: "Full Wizard",
            roomeq_gain_db: "Gain (dB)",
            roomeq_graph_help: "Click on the graph to add control points. Drag points to adjust. Double-click a point to remove it.",
            roomeq_iir_desc: "IIR: low latency (<5ms)",
            roomeq_import_button: "Import...",
            roomeq_import_from_json_desc: "Import measurements from a previously saved JSON file.",
            roomeq_load_measurement_data: "Load Measurement Data",
            roomeq_mid_field_desc: "Mid-field:  1.5–3m (couch)",
            roomeq_mixed_phase_desc: "Mixed Phase: best quality",
            roomeq_multi_position: "MULTI-POSITION",
            roomeq_near_field_desc: "Near-field: <1.5m (desktop)",
            roomeq_no_delay_data: "No delay data available",
            roomeq_no_eq_in_rack: "No EQ plugin in rack. A new EQ will be added at the end of the processing chain.",
            roomeq_optimization_completed: "Optimization Completed",
            roomeq_optimization_process: "Optimization Process",
            roomeq_optimization_progress: "Optimization Progress",
            roomeq_per_channel_alignment_delays: "Per-Channel Alignment Delays",
            roomeq_presets_button: "Presets ▾",
            roomeq_review_desc: "Review the optimization results before applying.",
            roomeq_review_results: "Review Results",
            roomeq_run_optimization: "Run Optimization",
            roomeq_run_optimization_desc: "Run the optimization process for each channel.",
            roomeq_save_rack_backup: "Save Rack Backup...",
            roomeq_select_channel: "Select Channel",
            roomeq_simple_wizard: "Simple Wizard",
            roomeq_snr_db: "SNR (dB)",
            roomeq_start_optimization: "Start Optimization",

            // Recording surface
            recording_actions: "ACTIONS",
            recording_all_channels_recorded: "All channels recorded",
            recording_avg_spl: "Avg SPL",
            recording_base_directory: "Base Directory:",
            recording_bass_anchor: "Bass Anchor",
            recording_bass_precision: "Bass precision:",
            recording_browse: "Browse...",
            recording_calibration_help: "Load a microphone calibration file (CSV) to compensate for microphone frequency response",
            recording_capture_desc: "Test each channel individually. Signals will play sequentially with a 1-second pause between channels.",
            recording_ch_short: "Ch",
            recording_channel_column: "Channel",
            recording_channel_frequency_range: "CHANNEL FREQUENCY RANGE",
            recording_channel_label: "Channel:",
            recording_channel_metrics: "CHANNEL METRICS",
            recording_channel_status: "CHANNEL STATUS",
            recording_channels_label: "Channels:",
            recording_channels_recorded: "Channels Recorded",
            recording_clarity: "CLARITY (C50/C80 dB)",
            recording_clear: "Clear",
            recording_config_desc: "Configure your playback and recording devices, set up channel routing, and load microphone calibration.",
            recording_convert_button: "Convert",
            recording_convert_format_title: "Convert Recording Format",
            recording_distortion: "DISTORTION (THD+N %)",
            recording_duration_label: "Duration:",
            recording_end_label: "End:",
            recording_enter_name_placeholder: "Enter recording name",
            recording_evaluating_desc: "Review frequency response, phase, group delay, and impulse response measurements.",
            recording_file_label: "File:",
            recording_files_config_data: "- Configuration and measurement data",
            recording_files_to_save: "FILES TO SAVE",
            recording_full_path: "Full Path:",
            recording_group_delay: "GROUP DELAY (ms)",
            recording_impulse_response: "IMPULSE RESPONSE",
            recording_input_device: "Input Device",
            recording_interface: "Interface",
            recording_level_label: "Level:",
            recording_load_from_file: "Load from File",
            recording_load_previous: "Load Previous",
            recording_magnitude: "MAGNITUDE (dB)",
            recording_mic_in: "Mic In",
            recording_name_eyebrow: "RECORDING NAME",
            recording_name_label: "Name:",
            recording_name_placeholder: "Name",
            recording_no_calibration_placeholder: "No calibration file loaded",
            recording_no_directory: "No directory selected",
            recording_no_dir_warning: "No save directory selected. Go back to setup to select a directory.",
            recording_no_output_dir: "You must select an output directory before recording.",
            recording_no_recordings_warning: "No recordings to save. Go back to capture some channels.",
            recording_noise_floor: "Noise Floor",
            recording_not_set: "Not set",
            recording_num_channels: "Number of channels:",
            recording_older_format: "This recording file uses an older format.",
            recording_output_device: "Output Device",
            recording_phase: "PHASE (degrees)",
            recording_post_silence: "Post-silence (s):",
            recording_pre_silence: "Pre-silence (s):",
            recording_probe_delay: "Tone-Burst Delay Probe",
            recording_re_record: "Re-record",
            recording_record: "Record",
            recording_record_all_channels: "Record All Channels",
            recording_redo_all: "Redo All",
            recording_room_dimensions: "ROOM DIMENSIONS",
            recording_room_dimensions_help: "Width × Depth × Height. Optional, but lets the optimizer auto-tune the Schroeder frequency from room volume.",
            recording_rt60: "RT60 DECAY (ms)",
            recording_run_probe: "Run Probe",
            recording_sample_rate: "Sample Rate:",
            recording_save_all: "Save All",
            recording_save_location: "Recording files will be saved to:",
            recording_save_location_eyebrow: "SAVE LOCATION",
            recording_save_name_help: "This name will be used for the subdirectory containing your recordings.",
            recording_save_recordings: "Save Recordings",
            recording_saving_desc: "Save your recordings and configuration to disk. Files will be saved to the directory you selected during setup.",
            recording_select_config_placeholder: "Select config...",
            recording_select_playback_placeholder: "Select playback device...",
            recording_select_rate_placeholder: "Select rate...",
            recording_select_recording_placeholder: "Select recording device...",
            recording_setup_description_help: "Notes about the listening position, acoustic treatment, equipment chain, anything worth remembering next session.",
            recording_setup_description_label: "SETUP DESCRIPTION",
            recording_setup_placeholder: "e.g. small bedroom, equilateral triangle, bass traps in corners, 2.2m sweet-spot to plane",
            recording_signal_type_label: "Signal Type:",
            recording_size_label: "Size:",
            recording_smoothing_label: "Smoothing:",
            recording_some_channels_missing: "Some channels missing",
            recording_speaker_config: "Speaker Configuration:",
            recording_speakers_catalog_unavailable: "Catalog unavailable. Type freely — any label is saved as-is.",
            recording_speakers_filter_help: "Type to filter the spinorama.org catalog; click a match to fill in.",
            recording_speakers_loading_catalog: "Loading catalog from spinorama.org…",
            recording_speakers_per_channel: "SPEAKERS PER CHANNEL",
            recording_speakers_placeholder: "Brand and model",
            recording_spectrogram: "SPECTROGRAM",
            recording_spl_calibration: "SPL Calibration",
            recording_start_label: "Start:",
            recording_state_complete: "Complete",
            recording_state_error: "Error",
            recording_state_not_recorded: "Not recorded",
            recording_state_recording: "Recording...",
            recording_status_label: "Status",
            recording_stop_recording: "Stop Recording",
            recording_summary_title: "RECORDING SUMMARY",

            // General/shared
            general_cancel: "Cancel",
        }
    }

    /// French translations
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn french() -> Self {
        Self {
            autoeq_form: AutoEqFormTranslations::for_language(Language::French),

            // Menu bar
            menu_file: "Fichier",
            menu_show: "Afficher",
            menu_view: "Vue",
            menu_open_config: "Ouvrir la configuration",
            menu_help: "Aide",
            menu_quit: "Quitter",
            menu_about: "À propos",
            menu_keyboard_shortcuts: "Raccourcis clavier",

            screen_home: "Accueil",
            screen_player: "Lecteur",
            screen_library: "Bibliothèque",
            screen_queue: "File d'attente",
            screen_studio: "Studio",
            screen_studio_rack: "Studio Rack",
            screen_studio_full: "Graphe des modules",
            screen_tools: "Studio et mesure",
            screen_recording: "Enregistrement",
            screen_room_eq: "EQ Pièce",
            screen_listening_test: "Entraînement auditif",
            screen_headphone_eq: "EQ Casque",
            screen_spinorama: "Spinorama EQ",
            screen_settings: "Paramètres",
            screen_now_playing: "Lecture en cours",
            screen_playlists: "Listes de lecture",
            screen_streams: "Flux",
            listening_test: ListeningTestTranslations {
                language: Language::French,
                eq: EqTrainingTranslations {
                    language: Language::French,
                    mode_eq: "Entraînement aux bandes EQ",
                    mode_blind: "A/B aveugle + ABX",
                    suite_subtitle: "Pratique de l’écoute critique",
                    title: "Entraînement aux bandes EQ",
                    subtitle: "Comparez le signal original et filtré, puis identifiez la bande modifiée.",
                    session_setup: "Configuration de la session",
                    source: "Source",
                    no_track: "Aucune piste sélectionnée",
                    bands: "Bandes",
                    change: "Modification",
                    gain: "Gain",
                    trials: "Essais",
                    start: "Démarrer la session",
                    restart: "Redémarrer la session",
                    comparison: EqTrainingComparisonTranslations {
                        requires_ab: "La comparaison utilise un plugin Comparaison A/B dans le rack actif.",
                        add_ab_plugin: "Ajoutez un plugin Comparaison A/B au rack actif avant l’entraînement.",
                        filtered_active: "Signal filtré actif.",
                        original_active: "Signal original actif.",
                    },
                    question: "Quelle bande a été modifiée ?",
                    complete: "Session terminée",
                    start_prompt: "Démarrez une session pour commencer",
                    original: "Original",
                    filtered: "Filtré",
                    submit: "Valider",
                    next: "Suivant",
                    shortcuts: "Espace Lecture/Pause · 1/2 Comparer · ←/→ Choisir · Entrée Valider · N Suivant",
                    configure_start: "Configurez une session, puis appuyez sur Démarrer.",
                    session_started: "Session démarrée. Comparez les deux signaux.",
                    correct: "Correct",
                    learning: EqTrainingLearningTranslations {
                        answer: "Réponse",
                        courses: "Cours",
                        progress: "Progression",
                        guided_courses: "Cours guidés",
                        guided_courses_subtitle: "Progressez des modifications d’égalisation évidentes vers la maîtrise des bandes fines.",
                        start_course: "Démarrer le cours",
                        training_progress: "Progression de l’entraînement",
                        coach_recommendation: "Recommandation du coach",
                        recent_sessions: "Sessions récentes",
                        audition_path_hint: "Un chemin d’écoute isolé temporaire est créé automatiquement puis supprimé lorsque vous quittez l’écran.",
                        add_current: "Ajouter l’actuel",
                        previous: "Précédent",
                        set_loop_start: "Définir le début de boucle",
                        set_loop_end: "Définir la fin de boucle",
                        toggle_loop: "Activer la boucle",
                    },
                },
                setup: ListeningTestSetupTranslations {
                    title: "Test d’écoute avec niveaux égalisés",
                    subtitle: "Comparez deux racks ou graphes routés avec des affectations masquées et reproductibles.",
                    load_session: "Charger une session",
                    save_session: "Enregistrer la session",
                    use_current: "Utiliser le rack/graphe actuel",
                    load_path: "Charger un chemin JSON",
                    simple_rack: "Rack linéaire simple",
                    add_processor: "Ajouter un processeur",
                    edit_graph: "Modifier comme graphe routé",
                    edit_json: "JSON expert…",
                    editing: "Modification",
                    remove: "Supprimer",
                    graph_hint: "Double-cliquez sur un nœud pour modifier ses paramètres JSON.",
                    done: "Terminé",
                    cancel: "Annuler",
                    level_title: "Égalisation de niveau reproductible",
                    level_description: "Rend les deux chemins hors ligne à partir du même segment multimédia synchronisé avec la métrique de niveau choisie.",
                    level: ListeningTestLevelTranslations {
                        target_metric: "Métrique de niveau du programme",
                        momentary_lufs: "LUFS momentané (EBU R128)",
                        short_term_lufs: "LUFS court terme (EBU R128)",
                        rms_dbfs: "Niveau RMS (dBFS)",
                        segment_start: "Début du segment",
                        use_current_position: "Utiliser la position actuelle",
                        window: "Fenêtre de mesure",
                        tolerance: "Tolérance d’égalisation",
                        max_correction: "Limite de sécurité de correction",
                        media_segment: "Segment multimédia",
                        media_identity: "Identité du contenu",
                        correction: "Correction du chemin B",
                        residual: "Erreur résiduelle",
                        within_tolerance: "Dans la tolérance",
                        outside_tolerance: "Hors tolérance",
                        load_saved_media: "Charger le segment multimédia enregistré",
                        media_loaded: "Segment multimédia enregistré chargé au début indiqué",
                        media_unavailable: "Le fichier multimédia enregistré est indisponible",
                        media_identity_mismatch: "Le contenu multimédia ne correspond plus à cette session",
                        seconds_unit: "s",
                    },
                    measure_prepare: "Mesurer et préparer",
                    plugin: "plugin",
                    plugins: "plugins",
                    nodes: "nœuds",
                    routes: "routages",
                    current_chain: "Chaîne actuelle",
                    path_json_filter: "Chemin A/B JSON",
                    session_filter: "Session de test d’écoute",
                },
                trial: ListeningTestTrialTranslations {
                    title: "Essai à l’aveugle",
                    start_blind_ab: "Démarrer A/B à l’aveugle",
                    start_abx: "Démarrer ABX",
                    no_session: "Chargez une session validée après égalisation, ou préparez-en une depuis les chemins et le segment synchronisé.",
                    play_first: "Écouter le premier",
                    play_second: "Écouter le second",
                    reference_a: "Référence A",
                    reference_b: "Référence B",
                    unknown_x: "X inconnu",
                    prefer_first: "Préférer le premier",
                    prefer_second: "Préférer le second",
                    x_is_a: "X est A",
                    x_is_b: "X est B",
                    confidence: "% de confiance",
                    notes_placeholder: "Notes facultatives (révélées avec le résultat validé)",
                    trials: "essais",
                },
                status: ListeningTestStatusTranslations {
                    select_paths: "Sélectionnez deux chaînes DSP pour commencer.",
                    captured: "Topologie DSP actuelle capturée sans aplatir les routages.",
                    load_or_prepare: "Chargez ou préparez d’abord une session avec niveaux égalisés.",
                    select_paths_and_track: "Sélectionnez les deux chemins et lisez ou mettez en file une piste locale.",
                    measuring: "Rendu synchronisé et mesure avec la métrique configurée…",
                    no_session: "Aucune session de test d’écoute n’est chargée.",
                    add_ab_plugin: "Ajoutez un plugin Comparaison A/B au rack actif avant d’écouter les signaux.",
                    cue_active: "Signal actif avec correction fixe enregistrée et transport synchronisé.",
                    answer_committed: "Réponse validée ; l’affectation est maintenant disponible dans le résultat.",
                    path_loaded: "Configuration de chemin chargée et validée.",
                    session_loaded: "Session reproductible validée chargée.",
                    session_saved: "Session validée enregistrée sans révéler l’affectation en cours.",
                    graph_updated: "Topologie du graphe mise à jour ; l’égalisation doit être recalculée.",
                    params_object: "Les paramètres du plugin doivent être un objet JSON.",
                    params_invalid: "Le JSON des paramètres n’est pas encore valide",
                    params_updated: "Paramètres du nœud modifiés ; recalculez l’égalisation avant le test.",
                    rack_updated: "Paramètres du rack modifiés ; recalculez l’égalisation avant le test.",
                    processor_added: "Processeur ajouté ; recalculez l’égalisation.",
                    processor_removed: "Processeur supprimé ; recalculez l’égalisation.",
                    rack_reordered: "Rack réordonné ; recalculez l’égalisation.",
                    graph_converted: "Chemin linéaire converti en graphe routé modifiable sans changer l’ordre.",
                    prepared: "Correction LUFS court terme fixe préparée pour le chemin B",
                    trial_started: "Essai démarré ; les affectations sont masquées",
                    select_path: "Sélectionnez ou chargez d’abord un chemin.",
                    select_graph_path: "Sélectionnez d’abord un chemin de graphe.",
                    not_selected: "Non sélectionné",
                    pass_through: "Transparent",
                    linear_rack: "Rack linéaire",
                    routed_graph: "Graphe routé",
                },
            },
            library_albums: "Albums",
            library_tracks: "Pistes",
            library_artists: "Artistes",
            library_genres: "Genres",
            library_composers: "Compositeurs",
            library_years: "Années",
            library_search: "Rechercher",
            library_scan: "Scanner",
            library_scanning: "Scan en cours...",
            library_stereo_multi: "Stéréo / Multi",

            queue_title: "File d'attente",
            queue_empty: "File d'attente vide",
            queue_now_playing: "En lecture",
            queue_no_track_playing: "Aucune piste en lecture",
            queue_select_album: "Sélectionnez un album dans la file",
            queue_replay_gain: "ReplayGain :",
            queue_channels: "Canaux :",
            queue_disc: "Disque",
            queue_albums: "albums",
            queue_clear: "Vider la file",
            queue_undo_clear: "Annuler l’effacement",
            queue_undo_remove: "Annuler le retrait",
            queue_save_as_playlist: "Enregistrer comme liste",
            queue_move_up: "Déplacer vers le haut",
            queue_move_down: "Déplacer vers le bas",

            devices_title: "Périphériques de sortie audio",
            directories_add: "Ajouter un répertoire",
            settings_theme: "Thème",
            settings_language: "Langue",
            settings_active: "Actif",

            settings_total_albums: "ALBUMS TOTAL",
            settings_total_tracks: "PISTES TOTAL",
            settings_directories: "RÉPERTOIRES",
            settings_managed_directories: "Répertoires gérés",
            settings_remove: "Supprimer",
            settings_library_actions: "Actions de la bibliothèque",
            settings_rescan_all: "Rescanner tout",

            settings_replaygain: "ReplayGain",
            settings_enable_replaygain: "Activer ReplayGain",
            settings_replaygain_desc: "Ajuster automatiquement le volume à un niveau standard",
            settings_on: "Activé",
            settings_off: "Désactivé",
            settings_mode: "Mode",
            settings_mode_desc: "Normalisation par piste ou par album",
            settings_track: "Piste",
            settings_album: "Album",
            settings_compute_replaygain: "Calculer ReplayGain",
            settings_compute_replaygain_desc: "Analyser et tagger les pistes sans données ReplayGain",
            settings_compute: "Calculer",

            settings_audio_analysis: "Analyse audio",
            settings_compute_bliss: "Calculer l'analyse Bliss",
            settings_compute_bliss_desc: "Extraire le tempo et les caractéristiques spectrales pour la similarité musicale",
            settings_compute_waveform: "Calculer la forme d'onde",
            settings_compute_waveform_desc: "Générer les formes d'onde visuelles pour les pistes",

            settings_database_maintenance: "Maintenance de la base de données",
            settings_clean_database: "Effacer la bibliothèque locale",
            settings_clean_database_desc: "Supprimer les albums, pistes, scans et données obsolètes locaux. Les connexions serveur sont conservées.",
            settings_clean: "Effacer",

            settings_default_badge: "Par défaut",

            settings_tab_library: "Bibliothèque locale",
            settings_tab_theme: "Apparence",
            settings_tab_language: "Langue",
            settings_tab_keybindings: "Raccourcis",
            settings_tab_audio_device: "Périphérique audio",
            settings_tab_misc: "Ressources",
            settings_tab_federation: "Streaming",
            settings_tab_servers: "Server",
            settings_tab_metadata: "Métadonnées",
            settings_tab_release_channel: "Fonctions",
            settings_release_channel_title: "Disponibilité des fonctionnalités",
            settings_release_channel_description: "Choisissez le niveau des fonctionnalités visibles. Bêta inclut les fonctions stables ; Alpha inclut tous les niveaux. Ce choix n’installe pas de mise à jour.",
            playback_no_track: "Aucune piste en lecture",
            playback_default_device: "Par défaut",

            // Spinorama and AutoEQ surfaces
            autoeq_allow_delay: "Autoriser le délai",
            autoeq_allow_lf_boost: "Autoriser le boost LF",
            autoeq_asymmetric_loss: "Perte asymétrique",
            autoeq_auto_detect_f3: "Détection automatique F3",
            autoeq_broadband_target: "Correspondance de cible en bande large",
            autoeq_curve_smoothing: "Lissage de courbe",
            autoeq_enable_delay: "Activer la correction de délai",
            autoeq_enable_multi_measurement: "Activer Multi-Mesure",
            autoeq_enable_time_alignment: "Activer l'alignement temporel inter-haut-parleurs",
            autoeq_eq_design_desc: "Paramètres d'algorithme de conception et d'optimisation EQ",
            autoeq_excursion_protection: "Protection contre l'excursion",
            autoeq_filter_config_desc: "Configurer les caractéristiques du filtre et les plages de fréquence",
            autoeq_fine_tune_optimizer: "Affiner le moteur d'optimisation",
            autoeq_fixed_octave_smoothing: "Lissage d'octave de largeur fixe",
            autoeq_hf_shelving: "Shelving HF uniquement",
            autoeq_higher_quality: "Une qualité supérieure prend plus de temps mais trouve de meilleures corrections",
            autoeq_how_many_filters: "Combien de filtres et de quel type?",
            autoeq_how_optimizer_evaluates: "Comment l'optimiseur évalue la qualité de la correction",
            autoeq_listening_distance: "Distance d'écoute et pente cible",
            autoeq_multi_measurement: "Optimisation multi-mesure",
            autoeq_multi_seat: "Optimisation multi-siège",
            autoeq_multi_seat_desc: "Alignement multi-haut-parleurs, adaptation de la couleur et optimisation des sièges",
            autoeq_optimization_goals: "Objectifs d'optimisation et courbe cible",
            autoeq_optimize_polarity: "Optimiser la polarité",
            autoeq_penalize_peaks: "Pénaliser plus les pics que les creux",
            autoeq_phase_alignment: "Alignement de phase",
            autoeq_psychoacoustic_smoothing: "Lissage psychoacoustique",
            autoeq_reproducible_seed: "Graine reproductible",
            autoeq_requires_delay_support: "Nécessite un ordinateur ou une interface matérielle prenant en charge le délai",
            autoeq_schroeder_split: "Schroeder Split",
            autoeq_select_filter_engine: "Sélectionnez le moteur de filtre pour votre correction",
            autoeq_shelf_filters: "Filtres shelf pour un équilibre tonal large",
            autoeq_strategy_multiple: "Stratégie pour combiner plusieurs positions de mesure",
            autoeq_target_options: "Options de courbe cible et de correction de pièce",
            autoeq_target_tilt: "Inclinaison cible",
            autoeq_timbre_matching: "Correspondance de timbre entre les canaux",
            autoeq_voice_of_god: "Voix de Dieu",
            autoeq_voice_of_god_correction: "Correction de la voix de Dieu",
            autoeq_what_optimize: "Pour quoi l'EQ doit-il s'optimiser?",
            spinorama_apply_desc: "Appliquez l'EQ à la lecture ou exportez vers différents formats.",
            spinorama_apply_export: "Appliquer et exporter",
            spinorama_available_speakers: "Haut-parleurs disponibles",
            spinorama_cea2034: "CEA2034 Spinorama",
            spinorama_choose_optimize: "Choisissez ce que l'optimiseur doit optimiser.",
            spinorama_configure_optimization: "Configurer l'optimisation",
            spinorama_eq_filters: "Filtres EQ",
            spinorama_error_loading_data: "Erreur lors du chargement des données",
            spinorama_export: "Exporter",
            spinorama_failed_load: "Impossible de charger les données spinorama",
            spinorama_frequency_response: "Réponse en fréquence",
            spinorama_generate_speaker_eq: "Générer l'EQ du haut-parleur",
            spinorama_go_back_optimize: "Revenez et lancez l'optimisation pour générer une courbe EQ.",
            spinorama_horizontal: "Horizontal",
            spinorama_loading: "Chargement des données Spinorama...",
            spinorama_loading_curves: "Chargement des courbes spinorama...",
            spinorama_no_results: "Aucun résultat",
            spinorama_optimization_mode: "Mode d'optimisation",
            spinorama_optimization_process: "Processus d'optimisation",
            spinorama_optimization_results: "Résultats d'optimisation",
            spinorama_pir: "PIR (in-room)",
            spinorama_review_desc: "Examinez les résultats EQ optimisés et la réponse en fréquence.",
            spinorama_review_results: "Examen des résultats",
            spinorama_search_desc: "Recherchez votre modèle de haut-parleur parmi les mesures de spinorama.org.",
            spinorama_select_curve: "Sélectionnez la courbe de mesure à aplatir.",
            spinorama_select_export: "Sélectionnez le format d'export et enregistrez votre EQ.",
            spinorama_select_speaker: "Sélectionner le haut-parleur",
            spinorama_selected_speaker: "Haut-parleur sélectionné",
            spinorama_set_parameters: "Définissez les paramètres d'optimisation pour votre EQ de haut-parleur.",
            spinorama_speaker_search: "Recherche de haut-parleur",
            spinorama_target_curve: "Courbe cible",
            spinorama_title: "Spinorama",
            spinorama_vertical: "Vertical",

            // Room EQ surface
            roomeq_apply_as_graph: "Appliquer en tant que graphique",
            roomeq_apply_graph_help: "Cette optimisation comprend des filtres de croisement et un traitement par haut-parleur qui nécessite la vue graphique complète.",
            roomeq_apply_to_rack: "Appliquer au rack",
            roomeq_arrival_ms: "Arrivée (ms)",
            roomeq_backup_current_rack: "Sauvegarder le rack actuel",
            roomeq_backup_rack_help: "Sauvegardez une copie de votre rack de plugins actuel avant d'appliquer les changements.",
            roomeq_channel: "Canal",
            roomeq_channel_configuration: "Configuration du canal",
            roomeq_channel_result: "Résultat du canal",
            roomeq_choose_workflow: "Choisissez votre flux de travail",
            roomeq_click_next_to_review: "Cliquez sur Suivant pour examiner les résultats.",
            roomeq_configuration_check: "Vérification de la configuration",
            roomeq_configuration_summary: "Résumé de la configuration",
            roomeq_custom_target_editor: "Éditeur de courbe cible personnalisée",
            roomeq_customize_target: "Personnaliser la courbe cible...",
            roomeq_delay_detection_incomplete: "La détection du délai n'a pas pu être réalisée",
            roomeq_delay_ms: "Délai (ms)",
            roomeq_done_button: "Terminé",
            roomeq_eq_exists_in_rack: "Un plugin EQ existe dans votre rack. Il sera mis à jour avec les nouveaux filtres.",
            roomeq_error: "Erreur",
            roomeq_export_and_apply: "Exporter et appliquer",
            roomeq_export_button: "Exporter...",
            roomeq_export_desc: "Exportez la chaîne DSP ou appliquez directement au lecteur.",
            roomeq_export_options: "Options d'export",
            roomeq_far_field_desc: "Champ lointain :  >3m (cinéma)",
            roomeq_format_label: "Format:",
            roomeq_playback_target: "Destination de lecture",
            roomeq_open_saved_field: "Ouvrir le rapport de mise en service",
            roomeq_select_saved_graph: "Sélectionner le graphe DSP enregistré",
            roomeq_select_field_report: "Sélectionner le rapport de mise en service",
            roomeq_target_routed: "Cette destination prend en charge le routage standard des graves.",
            roomeq_target_routing_unsupported: "Cette destination ne prend pas en charge le routage des graves.",
            roomeq_target_limiter: "La protection configurée peut nécessiter un limiteur incompatible avec cette destination. La lecture native peut conserver la protection.",
            roomeq_target_normalized_profile: "Wavelet normalise les profils importés. Utilisez le profil pour l’égalisation relative et réglez le niveau de lecture sur l’appareil.",
            roomeq_target_final_check: "Vérifiez le graphe final, la fréquence et les ressources avant export.",
            roomeq_from_json_file: "À partir du fichier JSON",
            roomeq_from_recording_session: "À partir de la session d'enregistrement",
            roomeq_full_configuration: "Configuration complète",
            roomeq_full_parameters: "Paramètres complets (Optimiseur)",
            roomeq_full_wizard: "Assistant complet",
            roomeq_gain_db: "Gain (dB)",
            roomeq_graph_help: "Cliquez sur le graphique pour ajouter des points de contrôle. Faites glisser les points pour les ajuster. Double-cliquez sur un point pour le supprimer.",
            roomeq_iir_desc: "IIR : faible latence (<5 ms)",
            roomeq_import_button: "Importer...",
            roomeq_import_from_json_desc: "Importez les mesures d'un fichier JSON précédemment enregistré.",
            roomeq_load_measurement_data: "Charger les données de mesure",
            roomeq_mid_field_desc: "Champ moyen :  1,5–3 m (canapé)",
            roomeq_mixed_phase_desc: "Phase mixte : meilleure qualité",
            roomeq_multi_position: "MULTI-POSITION",
            roomeq_near_field_desc: "Champ proche : <1,5 m (bureau)",
            roomeq_no_delay_data: "Aucune donnée de délai disponible",
            roomeq_no_eq_in_rack: "Aucun plugin EQ dans le rack. Un nouveau EQ sera ajouté à la fin de la chaîne de traitement.",
            roomeq_optimization_completed: "Optimisation terminée",
            roomeq_optimization_process: "Processus d'optimisation",
            roomeq_optimization_progress: "Progression de l'optimisation",
            roomeq_per_channel_alignment_delays: "Délais d'alignement par canal",
            roomeq_presets_button: "Préréglages ▾",
            roomeq_review_desc: "Examinez les résultats d'optimisation avant d'appliquer.",
            roomeq_review_results: "Examen des résultats",
            roomeq_run_optimization: "Lancer l'optimisation",
            roomeq_run_optimization_desc: "Exécutez le processus d'optimisation pour chaque canal.",
            roomeq_save_rack_backup: "Sauvegarder le rack...",
            roomeq_select_channel: "Sélectionner un canal",
            roomeq_simple_wizard: "Assistant simple",
            roomeq_snr_db: "SNR (dB)",
            roomeq_start_optimization: "Démarrer l'optimisation",

            // Recording surface
            recording_actions: "ACTIONS",
            recording_all_channels_recorded: "Tous les canaux enregistrés",
            recording_avg_spl: "SPL moyen",
            recording_base_directory: "Répertoire de base:",
            recording_bass_anchor: "Ancre des basses",
            recording_bass_precision: "Précision des basses:",
            recording_browse: "Parcourir...",
            recording_calibration_help: "Chargez un fichier d'étalonnage de microphone (CSV) pour compenser la réponse en fréquence du microphone",
            recording_capture_desc: "Testez chaque canal individuellement. Les signaux seront lus séquentiellement avec une pause de 1 seconde entre les canaux.",
            recording_ch_short: "Can",
            recording_channel_column: "Canal",
            recording_channel_frequency_range: "PLAGE DE FRÉQUENCE PAR CANAL",
            recording_channel_label: "Canal:",
            recording_channel_metrics: "MÉTRIQUES PAR CANAL",
            recording_channel_status: "STATUT DES CANAUX",
            recording_channels_label: "Canaux:",
            recording_channels_recorded: "Canaux enregistrés",
            recording_clarity: "CLARTÉ (C50/C80 dB)",
            recording_clear: "Effacer",
            recording_config_desc: "Configurez vos appareils de lecture et d'enregistrement, mettez en place le routage des canaux et chargez l'étalonnage du microphone.",
            recording_convert_button: "Convertir",
            recording_convert_format_title: "Convertir le format d'enregistrement",
            recording_distortion: "DISTORSION (THD+N %)",
            recording_duration_label: "Durée:",
            recording_end_label: "Fin:",
            recording_enter_name_placeholder: "Saisissez un nom d'enregistrement",
            recording_evaluating_desc: "Examinez la réponse en fréquence, la phase, le délai de groupe et la réponse impulsionnelle.",
            recording_file_label: "Fichier:",
            recording_files_config_data: "- Données de configuration et de mesure",
            recording_files_to_save: "FICHIERS À SAUVEGARDER",
            recording_full_path: "Chemin complet:",
            recording_group_delay: "DÉLAI DE GROUPE (ms)",
            recording_impulse_response: "RÉPONSE IMPULSIONNELLE",
            recording_input_device: "Périphérique d'entrée",
            recording_interface: "Interface",
            recording_level_label: "Niveau:",
            recording_load_from_file: "Charger depuis un fichier",
            recording_load_previous: "Charger précédent",
            recording_magnitude: "AMPLITUDE (dB)",
            recording_mic_in: "Entrée micro",
            recording_name_eyebrow: "NOM DE L'ENREGISTREMENT",
            recording_name_label: "Nom:",
            recording_name_placeholder: "Nom",
            recording_no_calibration_placeholder: "Aucun fichier d'étalonnage chargé",
            recording_no_directory: "Aucun répertoire sélectionné",
            recording_no_dir_warning: "Aucun répertoire de sauvegarde sélectionné. Retournez à la configuration pour en sélectionner un.",
            recording_no_output_dir: "Vous devez sélectionner un répertoire de sortie avant d'enregistrer.",
            recording_no_recordings_warning: "Aucun enregistrement à sauvegarder. Retournez à la capture pour enregistrer des canaux.",
            recording_noise_floor: "Bruit de fond",
            recording_not_set: "Non défini",
            recording_num_channels: "Nombre de canaux:",
            recording_older_format: "Ce fichier d'enregistrement utilise un format plus ancien.",
            recording_output_device: "Périphérique de sortie",
            recording_phase: "PHASE (degrés)",
            recording_post_silence: "Silence après (s):",
            recording_pre_silence: "Silence avant (s):",
            recording_probe_delay: "Sonde de délai en rafale tonale",
            recording_re_record: "Réenregistrer",
            recording_record: "Enregistrer",
            recording_record_all_channels: "Enregistrer tous les canaux",
            recording_redo_all: "Tout refaire",
            recording_room_dimensions: "DIMENSIONS DE LA PIÈCE",
            recording_room_dimensions_help: "Largeur × Profondeur × Hauteur. Optionnel, mais permet à l'optimiseur d'auto-régler la fréquence de Schroeder à partir du volume de la pièce.",
            recording_rt60: "DÉCROISSANCE RT60 (ms)",
            recording_run_probe: "Lancer la sonde",
            recording_sample_rate: "Fréquence d'échantillonnage:",
            recording_save_all: "Tout sauvegarder",
            recording_save_location: "Les fichiers d'enregistrement seront sauvegardés dans:",
            recording_save_location_eyebrow: "EMPLACEMENT DE SAUVEGARDE",
            recording_save_name_help: "Ce nom sera utilisé pour le sous-répertoire contenant vos enregistrements.",
            recording_save_recordings: "Sauvegarder les enregistrements",
            recording_saving_desc: "Sauvegardez vos enregistrements et votre configuration sur le disque. Les fichiers seront sauvegardés dans le répertoire que vous avez sélectionné pendant la configuration.",
            recording_select_config_placeholder: "Sélectionner une configuration...",
            recording_select_playback_placeholder: "Sélectionner un appareil de lecture...",
            recording_select_rate_placeholder: "Sélectionner une fréquence...",
            recording_select_recording_placeholder: "Sélectionner un appareil d'enregistrement...",
            recording_setup_description_help: "Notes sur la position d'écoute, le traitement acoustique, la chaîne d'équipement, tout ce qui mérite d'être retenu pour la prochaine session.",
            recording_setup_description_label: "DESCRIPTION DE LA CONFIGURATION",
            recording_setup_placeholder: "p. ex. petite chambre, triangle équilatéral, pièges à basses dans les coins, point d'écoute à 2,2 m du plan",
            recording_signal_type_label: "Type de signal:",
            recording_size_label: "Taille:",
            recording_smoothing_label: "Lissage:",
            recording_some_channels_missing: "Certains canaux manquants",
            recording_speaker_config: "Configuration des haut-parleurs:",
            recording_speakers_catalog_unavailable: "Catalogue indisponible. Tapez librement — toute étiquette est sauvegardée telle quelle.",
            recording_speakers_filter_help: "Tapez pour filtrer le catalogue spinorama.org ; cliquez sur une correspondance pour la remplir.",
            recording_speakers_loading_catalog: "Chargement du catalogue depuis spinorama.org…",
            recording_speakers_per_channel: "HAUT-PARLEURS PAR CANAL",
            recording_speakers_placeholder: "Marque et modèle",
            recording_spectrogram: "SPECTROGRAMME",
            recording_spl_calibration: "Étalonnage du SPL",
            recording_start_label: "Début:",
            recording_state_complete: "Terminé",
            recording_state_error: "Erreur",
            recording_state_not_recorded: "Non enregistré",
            recording_state_recording: "Enregistrement...",
            recording_status_label: "Statut",
            recording_stop_recording: "Arrêter l'enregistrement",
            recording_summary_title: "RÉSUMÉ DE L'ENREGISTREMENT",

            // General/shared
            general_cancel: "Annuler",
        }
    }

    /// German translations
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn german() -> Self {
        Self {
            autoeq_form: AutoEqFormTranslations::for_language(Language::German),

            // Menu bar
            menu_file: "Datei",
            menu_show: "Anzeigen",
            menu_view: "Ansicht",
            menu_open_config: "Konfiguration öffnen",
            menu_help: "Hilfe",
            menu_quit: "Beenden",
            menu_about: "Über",
            menu_keyboard_shortcuts: "Tastenkürzel",

            screen_home: "Startseite",
            screen_player: "Wiedergabe",
            screen_library: "Bibliothek",
            screen_queue: "Warteschlange",
            screen_studio: "Studio",
            screen_studio_rack: "Studio Rack",
            screen_studio_full: "Plugin-Diagramm",
            screen_tools: "Studio und Messung",
            screen_recording: "Aufnahme",
            screen_room_eq: "Raum-EQ",
            screen_listening_test: "Gehörtraining",
            screen_headphone_eq: "Kopfhörer-EQ",
            screen_spinorama: "Spinorama EQ",
            screen_settings: "Einstellungen",
            screen_now_playing: "Wiedergabe läuft",
            screen_playlists: "Wiedergabelisten",
            screen_streams: "Streams",
            listening_test: ListeningTestTranslations {
                language: Language::German,
                eq: EqTrainingTranslations {
                    language: Language::German,
                    mode_eq: "EQ-Bandtraining",
                    mode_blind: "Blindes A/B + ABX",
                    suite_subtitle: "Training für kritisches Hören",
                    title: "EQ-Bandtraining",
                    subtitle: "Vergleichen Sie Original und Filterung und bestimmen Sie das geänderte Band.",
                    session_setup: "Sitzung einrichten",
                    source: "Quelle",
                    no_track: "Kein Titel ausgewählt",
                    bands: "Bänder",
                    change: "Änderung",
                    gain: "Verstärkung",
                    trials: "Versuche",
                    start: "Sitzung starten",
                    restart: "Sitzung neu starten",
                    comparison: EqTrainingComparisonTranslations {
                        requires_ab: "Der Vergleich verwendet ein A/B-Vergleichs-Plugin im aktiven Rack.",
                        add_ab_plugin: "Fügen Sie vor dem Training ein A/B-Vergleichs-Plugin zum aktiven Rack hinzu.",
                        filtered_active: "Gefiltertes Signal aktiv.",
                        original_active: "Originalsignal aktiv.",
                    },
                    question: "Welches Band wurde geändert?",
                    complete: "Sitzung abgeschlossen",
                    start_prompt: "Starten Sie eine Sitzung",
                    original: "Original",
                    filtered: "Gefiltert",
                    submit: "Bestätigen",
                    next: "Weiter",
                    shortcuts: "Leertaste Start/Pause · 1/2 Vergleichen · ←/→ Wählen · Eingabe Bestätigen · N Weiter",
                    configure_start: "Konfigurieren und starten Sie eine Sitzung.",
                    session_started: "Sitzung gestartet. Vergleichen Sie beide Signale.",
                    correct: "Richtig",
                    learning: EqTrainingLearningTranslations {
                        answer: "Antwort",
                        courses: "Kurse",
                        progress: "Fortschritt",
                        guided_courses: "Geführte Kurse",
                        guided_courses_subtitle: "Arbeiten Sie sich von deutlichen EQ-Änderungen zur sicheren Erkennung schmaler Bänder vor.",
                        start_course: "Kurs starten",
                        training_progress: "Trainingsfortschritt",
                        coach_recommendation: "Trainerempfehlung",
                        recent_sessions: "Letzte Sitzungen",
                        audition_path_hint: "Ein temporärer isolierter Hörpfad wird automatisch erstellt und beim Verlassen wieder entfernt.",
                        add_current: "Aktuellen hinzufügen",
                        previous: "Zurück",
                        set_loop_start: "Schleifenanfang setzen",
                        set_loop_end: "Schleifenende setzen",
                        toggle_loop: "Schleife umschalten",
                    },
                },
                setup: ListeningTestSetupTranslations {
                    title: "Pegelabgeglichener Hörtest",
                    subtitle: "Vergleichen Sie zwei Racks oder Routing-Graphen mit verdeckten, reproduzierbaren Zuordnungen.",
                    load_session: "Sitzung laden",
                    save_session: "Sitzung speichern",
                    use_current: "Aktuelles Rack/Graph verwenden",
                    load_path: "Pfad-JSON laden",
                    simple_rack: "Einfaches lineares Rack",
                    add_processor: "Prozessor hinzufügen",
                    edit_graph: "Als Routing-Graph bearbeiten",
                    edit_json: "Experten-JSON…",
                    editing: "Bearbeitung",
                    remove: "Entfernen",
                    graph_hint: "Doppelklicken Sie auf einen Knoten, um sein Parameter-JSON zu bearbeiten.",
                    done: "Fertig",
                    cancel: "Abbrechen",
                    level_title: "Reproduzierbarer Pegelabgleich",
                    level_description: "Rendert beide Pfade offline aus demselben synchronisierten Mediensegment mit der gewählten Programmpegelmetrik.",
                    level: ListeningTestLevelTranslations {
                        target_metric: "Programmpegelmetrik",
                        momentary_lufs: "Momentan-LUFS (EBU R128)",
                        short_term_lufs: "Kurzzeit-LUFS (EBU R128)",
                        rms_dbfs: "RMS-Pegel (dBFS)",
                        segment_start: "Segmentanfang",
                        use_current_position: "Aktuelle Position verwenden",
                        window: "Messfenster",
                        tolerance: "Abgleichtoleranz",
                        max_correction: "Sicherheitsgrenze der Korrektur",
                        media_segment: "Mediensegment",
                        media_identity: "Inhaltsidentität",
                        correction: "Korrektur für Pfad B",
                        residual: "Restfehler",
                        within_tolerance: "Innerhalb der Toleranz",
                        outside_tolerance: "Außerhalb der Toleranz",
                        load_saved_media: "Gespeichertes Mediensegment laden",
                        media_loaded: "Gespeichertes Medium am erfassten Segmentanfang geladen",
                        media_unavailable: "Gespeicherte Mediendatei ist nicht verfügbar",
                        media_identity_mismatch: "Der Medieninhalt stimmt nicht mehr mit dieser Sitzung überein",
                        seconds_unit: "s",
                    },
                    measure_prepare: "Messen und vorbereiten",
                    plugin: "Plugin",
                    plugins: "Plugins",
                    nodes: "Knoten",
                    routes: "Routen",
                    current_chain: "Aktuelle Kette",
                    path_json_filter: "A/B-Pfad-JSON",
                    session_filter: "Hörtestsitzung",
                },
                trial: ListeningTestTrialTranslations {
                    title: "Blindversuch",
                    start_blind_ab: "Blinden A/B-Test starten",
                    start_abx: "ABX starten",
                    no_session: "Laden Sie eine validierte Sitzung nach dem Pegelabgleich oder bereiten Sie eine aus den Pfaden und dem synchronisierten Segment vor.",
                    play_first: "Erstes abspielen",
                    play_second: "Zweites abspielen",
                    reference_a: "Referenz A",
                    reference_b: "Referenz B",
                    unknown_x: "Unbekanntes X",
                    prefer_first: "Erstes bevorzugen",
                    prefer_second: "Zweites bevorzugen",
                    x_is_a: "X ist A",
                    x_is_b: "X ist B",
                    confidence: "% Sicherheit",
                    notes_placeholder: "Optionale Notizen (erst mit dem bestätigten Ergebnis sichtbar)",
                    trials: "Versuche",
                },
                status: ListeningTestStatusTranslations {
                    select_paths: "Wählen Sie zwei DSP-Ketten aus.",
                    captured: "Aktuelle DSP-Topologie ohne Abflachung der Routen erfasst.",
                    load_or_prepare: "Laden oder erstellen Sie zuerst eine pegelabgeglichene Sitzung.",
                    select_paths_and_track: "Wählen Sie beide Pfade und spielen Sie einen lokalen Titel ab.",
                    measuring: "Synchrones Rendering und Messung mit der gewählten Pegelmetrik…",
                    no_session: "Keine Hörtestsitzung geladen.",
                    add_ab_plugin: "Fügen Sie vor der Wiedergabe ein A/B-Vergleichs-Plugin zum aktiven Rack hinzu.",
                    cue_active: "Signal mit fester Pegelkorrektur und synchronisiertem Transport aktiv.",
                    answer_committed: "Antwort bestätigt; die Zuordnung ist jetzt im Ergebnis verfügbar.",
                    path_loaded: "Pfadkonfiguration geladen und validiert.",
                    session_loaded: "Validierte reproduzierbare Sitzung geladen.",
                    session_saved: "Validierte Sitzung ohne Offenlegung der laufenden Zuordnung gespeichert.",
                    graph_updated: "Routing-Graph aktualisiert; der Pegelabgleich muss neu erstellt werden.",
                    params_object: "Plugin-Parameter müssen ein JSON-Objekt sein.",
                    params_invalid: "Parameter-JSON ist noch nicht gültig",
                    params_updated: "Knotenparameter geändert; Pegelabgleich vor dem Test neu erstellen.",
                    rack_updated: "Rack-Parameter geändert; Pegelabgleich vor dem Test neu erstellen.",
                    processor_added: "Prozessor hinzugefügt; Pegelabgleich neu erstellen.",
                    processor_removed: "Prozessor entfernt; Pegelabgleich neu erstellen.",
                    rack_reordered: "Rack umsortiert; Pegelabgleich neu erstellen.",
                    graph_converted: "Linearer Pfad ohne Reihenfolgeänderung in einen bearbeitbaren Routing-Graph umgewandelt.",
                    prepared: "Feste Kurzzeit-LUFS-Korrektur für Pfad B vorbereitet",
                    trial_started: "Versuch gestartet; Zuordnungen sind verdeckt",
                    select_path: "Wählen oder laden Sie zuerst einen Pfad.",
                    select_graph_path: "Wählen Sie zuerst einen Graph-Pfad.",
                    not_selected: "Nicht ausgewählt",
                    pass_through: "Durchleitung",
                    linear_rack: "Lineares Rack",
                    routed_graph: "Routing-Graph",
                },
            },
            library_albums: "Alben",
            library_tracks: "Titel",
            library_artists: "Künstler",
            library_genres: "Genres",
            library_composers: "Komponisten",
            library_years: "Jahre",
            library_search: "Suchen",
            library_scan: "Scannen",
            library_scanning: "Scanne...",
            library_stereo_multi: "Stereo / Multi",

            queue_title: "Warteschlange",
            queue_empty: "Warteschlange ist leer",
            queue_now_playing: "Aktuelle Wiedergabe",
            queue_no_track_playing: "Kein Titel wird abgespielt",
            queue_select_album: "Wählen Sie ein Album aus der Warteschlange",
            queue_replay_gain: "ReplayGain:",
            queue_channels: "Kanäle:",
            queue_disc: "Disc",
            queue_albums: "Alben",
            queue_clear: "Warteschlange leeren",
            queue_undo_clear: "Leeren rückgängig",
            queue_undo_remove: "Entfernen rückgängig",
            queue_save_as_playlist: "Als Wiedergabeliste speichern",
            queue_move_up: "Nach oben verschieben",
            queue_move_down: "Nach unten verschieben",

            devices_title: "Audioausgabegeräte",
            directories_add: "Verzeichnis hinzufügen",
            settings_theme: "Design",
            settings_language: "Sprache",
            settings_active: "Aktiv",

            settings_total_albums: "ALBEN GESAMT",
            settings_total_tracks: "TITEL GESAMT",
            settings_directories: "VERZEICHNISSE",
            settings_managed_directories: "Verwaltete Verzeichnisse",
            settings_remove: "Entfernen",
            settings_library_actions: "Bibliothek-Aktionen",
            settings_rescan_all: "Alles neu scannen",

            settings_replaygain: "ReplayGain",
            settings_enable_replaygain: "ReplayGain aktivieren",
            settings_replaygain_desc: "Lautstärke automatisch auf Standardpegel anpassen",
            settings_on: "An",
            settings_off: "Aus",
            settings_mode: "Modus",
            settings_mode_desc: "Normalisierung pro Titel oder pro Album",
            settings_track: "Titel",
            settings_album: "Album",
            settings_compute_replaygain: "ReplayGain berechnen",
            settings_compute_replaygain_desc: "Titel ohne ReplayGain-Daten analysieren und taggen",
            settings_compute: "Berechnen",

            settings_audio_analysis: "Audioanalyse",
            settings_compute_bliss: "Bliss-Analyse berechnen",
            settings_compute_bliss_desc: "Tempo und spektrale Merkmale für Musikähnlichkeit extrahieren",
            settings_compute_waveform: "Wellenform berechnen",
            settings_compute_waveform_desc: "Visuelle Wellenformen für Titel generieren",

            settings_database_maintenance: "Datenbankwartung",
            settings_clean_database: "Lokale Bibliothek löschen",
            settings_clean_database_desc: "Lokale Alben, Titel, Scanverlauf und veraltete Cache-Daten entfernen. Serververbindungen bleiben erhalten.",
            settings_clean: "Löschen",

            settings_default_badge: "Standard",

            settings_tab_library: "Lokale Bibliothek",
            settings_tab_theme: "Erscheinungsbild",
            settings_tab_language: "Sprache",
            settings_tab_keybindings: "Tastenkürzel",
            settings_tab_audio_device: "Audiogerät",
            settings_tab_misc: "Ressourcen",
            settings_tab_federation: "Streaming",
            settings_tab_servers: "Server",
            settings_tab_metadata: "Metadaten",
            settings_tab_release_channel: "Funktionen",
            settings_release_channel_title: "Funktionsumfang",
            settings_release_channel_description: "Wählen Sie den sichtbaren Reifegrad. Beta enthält stabile Funktionen; Alpha enthält alle Stufen. Dabei wird kein Update installiert.",
            playback_no_track: "Kein Titel wird abgespielt",
            playback_default_device: "Standard",

            // Spinorama and AutoEQ surfaces
            autoeq_allow_delay: "Verzögerung zulassen",
            autoeq_allow_lf_boost: "LF-Boost zulassen",
            autoeq_asymmetric_loss: "Asymmetrischer Verlust",
            autoeq_auto_detect_f3: "Auto-Erkennung F3",
            autoeq_broadband_target: "Breitband-Zielabgleich",
            autoeq_curve_smoothing: "Kurvenglatthung",
            autoeq_enable_delay: "Verzögerungskorrektur aktivieren",
            autoeq_enable_multi_measurement: "Multi-Messung aktivieren",
            autoeq_enable_time_alignment: "Zeitliche Ausrichtung zwischen Lautsprechern aktivieren",
            autoeq_eq_design_desc: "EQ-Design- und Optimierungsalgorithmus-Einstellungen",
            autoeq_excursion_protection: "Ausschlagschutz",
            autoeq_filter_config_desc: "Filtereigenschaften und Frequenzbereiche konfigurieren",
            autoeq_fine_tune_optimizer: "Optimierungsmotor verfeinern",
            autoeq_fixed_octave_smoothing: "Glättung mit Oktav-Festbreite",
            autoeq_hf_shelving: "Nur HF-Shelving",
            autoeq_higher_quality: "Höhere Qualität dauert länger, findet aber bessere Korrektionen",
            autoeq_how_many_filters: "Wie viele Filter und welche Art?",
            autoeq_how_optimizer_evaluates: "Wie der Optimierer die Korrekturqualität bewertet",
            autoeq_listening_distance: "Hörabstand und Zielsteigung",
            autoeq_multi_measurement: "Multi-Messungs-Optimierung",
            autoeq_multi_seat: "Multi-Sitz-Optimierung",
            autoeq_multi_seat_desc: "Mehrsprachige Ausrichtung, Timbre-Anpassung und Sitzoptimierung",
            autoeq_optimization_goals: "Optimierungsziele und Zielkurve",
            autoeq_optimize_polarity: "Polarität optimieren",
            autoeq_penalize_peaks: "Gipfel mehr als Täler benachteiligen",
            autoeq_phase_alignment: "Phasenausrichtung",
            autoeq_psychoacoustic_smoothing: "Psychoakustische Glättung",
            autoeq_reproducible_seed: "Reproduzierbarer Seed",
            autoeq_requires_delay_support: "Erfordert einen Computer oder eine HW-Schnittstelle, die Verzögerungen unterstützt",
            autoeq_schroeder_split: "Schroeder Split",
            autoeq_select_filter_engine: "Wählen Sie das Filtermodul für Ihre Korrektur",
            autoeq_shelf_filters: "Shelf-Filter für breites Tonales Gleichgewicht",
            autoeq_strategy_multiple: "Strategie zum Kombinieren mehrerer Messpositionen",
            autoeq_target_options: "Zielkurven- und Raumkorrekturoptionen",
            autoeq_target_tilt: "Zielneigung",
            autoeq_timbre_matching: "Timbre-Matching über Kanäle",
            autoeq_voice_of_god: "Stimme Gottes",
            autoeq_voice_of_god_correction: "Stimmengotteskorrektur",
            autoeq_what_optimize: "Wofür sollte sich der EQ optimieren?",
            spinorama_apply_desc: "Wenden Sie den EQ zur Wiedergabe an oder exportieren Sie in verschiedene Formate.",
            spinorama_apply_export: "Anwenden und exportieren",
            spinorama_available_speakers: "Verfügbare Lautsprecher",
            spinorama_cea2034: "CEA2034 Spinorama",
            spinorama_choose_optimize: "Wählen Sie, was der Optimierer optimieren soll.",
            spinorama_configure_optimization: "Optimierung konfigurieren",
            spinorama_eq_filters: "EQ-Filter",
            spinorama_error_loading_data: "Fehler beim Laden der Daten",
            spinorama_export: "Exportieren",
            spinorama_failed_load: "Fehler beim Laden von Spinorama-Daten",
            spinorama_frequency_response: "Frequenzgang",
            spinorama_generate_speaker_eq: "Lautsprecher-EQ generieren",
            spinorama_go_back_optimize: "Gehen Sie zurück und führen Sie die Optimierung aus, um eine EQ-Kurve zu generieren.",
            spinorama_horizontal: "Horizontal",
            spinorama_loading: "Spinorama-Daten laden...",
            spinorama_loading_curves: "Spinorama-Kurven laden...",
            spinorama_no_results: "Keine Ergebnisse",
            spinorama_optimization_mode: "Optimierungsmodus",
            spinorama_optimization_process: "Optimierungsprozess",
            spinorama_optimization_results: "Optimierungsergebnisse",
            spinorama_pir: "PIR (im Raum)",
            spinorama_review_desc: "Überprüfen Sie die optimierten EQ-Ergebnisse und den Frequenzgang.",
            spinorama_review_results: "Ergebnisse überprüfen",
            spinorama_search_desc: "Suchen Sie Ihr Lautsprechermodell in den Messungen von spinorama.org.",
            spinorama_select_curve: "Wählen Sie, welche Messkurve abgeflacht werden soll.",
            spinorama_select_export: "Wählen Sie das Exportformat und speichern Sie Ihren EQ.",
            spinorama_select_speaker: "Lautsprecher auswählen",
            spinorama_selected_speaker: "Lautsprecher ausgewählt",
            spinorama_set_parameters: "Stellen Sie die Optimierungsparameter für Ihren Lautsprecher-EQ ein.",
            spinorama_speaker_search: "Lautsprechersuche",
            spinorama_target_curve: "Zielkurve",
            spinorama_title: "Spinorama",
            spinorama_vertical: "Vertikal",

            // Room EQ surface
            roomeq_apply_as_graph: "Als Graph anwenden",
            roomeq_apply_graph_help: "Diese Optimierung enthält Frequenzweichen und treiberspezifische Verarbeitung, die die vollständige Graph-Ansicht erfordert.",
            roomeq_apply_to_rack: "Auf Rack anwenden",
            roomeq_arrival_ms: "Ankunft (ms)",
            roomeq_backup_current_rack: "Aktuelles Rack sichern",
            roomeq_backup_rack_help: "Speichern Sie eine Kopie Ihres aktuellen Plugin-Racks, bevor Sie Änderungen anwenden.",
            roomeq_channel: "Kanal",
            roomeq_channel_configuration: "Kanalkonfiguration",
            roomeq_channel_result: "Kanalergebnis",
            roomeq_choose_workflow: "Wählen Sie Ihren Arbeitsablauf",
            roomeq_click_next_to_review: "Klicken Sie auf Weiter, um die Ergebnisse zu prüfen.",
            roomeq_configuration_check: "Konfigurationsprüfung",
            roomeq_configuration_summary: "Konfigurationszusammenfassung",
            roomeq_custom_target_editor: "Benutzerdefinierter Zielkurven-Editor",
            roomeq_customize_target: "Zielkurve anpassen...",
            roomeq_delay_detection_incomplete: "Verzögerungserkennung konnte nicht abgeschlossen werden",
            roomeq_delay_ms: "Verzögerung (ms)",
            roomeq_done_button: "Fertig",
            roomeq_eq_exists_in_rack: "Ein EQ-Plugin existiert in Ihrem Rack. Es wird mit den neuen Filtern aktualisiert.",
            roomeq_error: "Fehler",
            roomeq_export_and_apply: "Exportieren und anwenden",
            roomeq_export_button: "Exportieren...",
            roomeq_export_desc: "Exportieren Sie die DSP-Kette oder wenden Sie sie direkt auf den Player an.",
            roomeq_export_options: "Exportoptionen",
            roomeq_far_field_desc: "Fernfeld:  >3 m (Heimkino)",
            roomeq_format_label: "Format:",
            roomeq_playback_target: "Wiedergabeziel",
            roomeq_open_saved_field: "Gespeicherten Inbetriebnahmebericht öffnen",
            roomeq_select_saved_graph: "Gespeicherten DSP-Graphen auswählen",
            roomeq_select_field_report: "Inbetriebnahmebericht auswählen",
            roomeq_target_routed: "Dieses Ziel unterstützt das übliche Bass-Routing.",
            roomeq_target_routing_unsupported: "Dieses Ziel unterstützt kein Bass-Routing.",
            roomeq_target_limiter: "Der konfigurierte Schutz kann einen mit diesem Ziel inkompatiblen Limiter erfordern. Die native Wiedergabe kann den Schutz erhalten.",
            roomeq_target_normalized_profile: "Wavelet normalisiert importierte Profile. Verwenden Sie das Profil für die relative Entzerrung und stellen Sie den Wiedergabepegel am Gerät ein.",
            roomeq_target_final_check: "Prüfen Sie vor dem Export den fertigen Graphen, die Abtastrate und die Ressourcen.",
            roomeq_from_json_file: "Aus JSON-Datei",
            roomeq_from_recording_session: "Aus Aufnahmesession",
            roomeq_full_configuration: "Vollständige Konfiguration",
            roomeq_full_parameters: "Vollständige Parameter (Optimierer)",
            roomeq_full_wizard: "Vollständiger Assistent",
            roomeq_gain_db: "Verstärkung (dB)",
            roomeq_graph_help: "Klicken Sie auf den Graphen, um Kontrollpunkte hinzuzufügen. Ziehen Sie Punkte, um sie anzupassen. Doppelklick auf einen Punkt, um ihn zu entfernen.",
            roomeq_iir_desc: "IIR: geringe Latenz (<5 ms)",
            roomeq_import_button: "Importieren...",
            roomeq_import_from_json_desc: "Importieren Sie Messungen aus einer zuvor gespeicherten JSON-Datei.",
            roomeq_load_measurement_data: "Messdaten laden",
            roomeq_mid_field_desc: "Mittelfeld:  1,5–3 m (Couch)",
            roomeq_mixed_phase_desc: "Mischphase: beste Qualität",
            roomeq_multi_position: "MEHRPOSITION",
            roomeq_near_field_desc: "Nahfeld: <1,5 m (Schreibtisch)",
            roomeq_no_delay_data: "Keine Verzögerungsdaten verfügbar",
            roomeq_no_eq_in_rack: "Kein EQ-Plugin im Rack. Ein neuer EQ wird am Ende der Verarbeitungskette hinzugefügt.",
            roomeq_optimization_completed: "Optimierung abgeschlossen",
            roomeq_optimization_process: "Optimierungsprozess",
            roomeq_optimization_progress: "Optimierungsfortschritt",
            roomeq_per_channel_alignment_delays: "Pro-Kanal-Ausrichtungsverzögerungen",
            roomeq_presets_button: "Voreinstellungen ▾",
            roomeq_review_desc: "Überprüfen Sie die Optimierungsergebnisse vor dem Anwenden.",
            roomeq_review_results: "Ergebnisse überprüfen",
            roomeq_run_optimization: "Optimierung ausführen",
            roomeq_run_optimization_desc: "Führen Sie den Optimierungsprozess für jeden Kanal aus.",
            roomeq_save_rack_backup: "Rack-Sicherung speichern...",
            roomeq_select_channel: "Kanal auswählen",
            roomeq_simple_wizard: "Einfacher Assistent",
            roomeq_snr_db: "SNR (dB)",
            roomeq_start_optimization: "Optimierung starten",

            // Recording surface
            recording_actions: "AKTIONEN",
            recording_all_channels_recorded: "Alle Kanäle aufgenommen",
            recording_avg_spl: "Mittlerer SPL",
            recording_base_directory: "Basisverzeichnis:",
            recording_bass_anchor: "Bass-Anker",
            recording_bass_precision: "Bassgenauigkeit:",
            recording_browse: "Durchsuchen...",
            recording_calibration_help: "Laden Sie eine Mikrofon-Kalibrierungsdatei (CSV), um den Frequenzgang des Mikrofons zu kompensieren",
            recording_capture_desc: "Testen Sie jeden Kanal einzeln. Signale werden sequenziell mit einer 1-Sekunden-Pause zwischen den Kanälen abgespielt.",
            recording_ch_short: "Kan",
            recording_channel_column: "Kanal",
            recording_channel_frequency_range: "FREQUENZBEREICH JE KANAL",
            recording_channel_label: "Kanal:",
            recording_channel_metrics: "KANAL-METRIKEN",
            recording_channel_status: "KANAL-STATUS",
            recording_channels_label: "Kanäle:",
            recording_channels_recorded: "Aufgezeichnete Kanäle",
            recording_clarity: "KLARHEIT (C50/C80 dB)",
            recording_clear: "Leeren",
            recording_config_desc: "Konfigurieren Sie Ihre Wiedergabe- und Aufnahmegeräte, richten Sie das Kanal-Routing ein und laden Sie die Mikrofonkalibrierung.",
            recording_convert_button: "Konvertieren",
            recording_convert_format_title: "Aufnahmeformat konvertieren",
            recording_distortion: "VERZERRUNG (THD+N %)",
            recording_duration_label: "Dauer:",
            recording_end_label: "Ende:",
            recording_enter_name_placeholder: "Aufnahmenamen eingeben",
            recording_evaluating_desc: "Überprüfen Sie die Frequenzgang, Phase, Gruppenverzögerung und Impulsantwort.",
            recording_file_label: "Datei:",
            recording_files_config_data: "- Konfigurations- und Messdaten",
            recording_files_to_save: "ZU SPEICHERNDE DATEIEN",
            recording_full_path: "Vollständiger Pfad:",
            recording_group_delay: "GRUPPENVERZÖGERUNG (ms)",
            recording_impulse_response: "IMPULSANTWORT",
            recording_input_device: "Eingabegerät",
            recording_interface: "Schnittstelle",
            recording_level_label: "Pegel:",
            recording_load_from_file: "Aus Datei laden",
            recording_load_previous: "Vorherige laden",
            recording_magnitude: "AMPLITUDE (dB)",
            recording_mic_in: "Mikrofon-Eingang",
            recording_name_eyebrow: "AUFNAHMENAME",
            recording_name_label: "Name:",
            recording_name_placeholder: "Name",
            recording_no_calibration_placeholder: "Keine Kalibrierungsdatei geladen",
            recording_no_directory: "Kein Verzeichnis ausgewählt",
            recording_no_dir_warning: "Kein Speicherverzeichnis ausgewählt. Gehen Sie zur Konfiguration zurück, um eines auszuwählen.",
            recording_no_output_dir: "Sie müssen ein Ausgabeverzeichnis auswählen, bevor Sie aufzeichnen.",
            recording_no_recordings_warning: "Keine Aufnahmen zum Speichern. Gehen Sie zurück, um Kanäle aufzunehmen.",
            recording_noise_floor: "Rauschpegel",
            recording_not_set: "Nicht festgelegt",
            recording_num_channels: "Anzahl der Kanäle:",
            recording_older_format: "Diese Aufnahmedatei verwendet ein älteres Format.",
            recording_output_device: "Ausgabegerät",
            recording_phase: "PHASE (Grad)",
            recording_post_silence: "Stille nach (s):",
            recording_pre_silence: "Stille vor (s):",
            recording_probe_delay: "Tonimpuls-Verzögerungs-Sonde",
            recording_re_record: "Erneut aufnehmen",
            recording_record: "Aufnehmen",
            recording_record_all_channels: "Alle Kanäle aufnehmen",
            recording_redo_all: "Alles wiederholen",
            recording_room_dimensions: "RAUMMASSE",
            recording_room_dimensions_help: "Breite × Tiefe × Höhe. Optional, aber ermöglicht dem Optimierer, die Schroeder-Frequenz aus dem Raumvolumen automatisch abzustimmen.",
            recording_rt60: "RT60-NACHHALL (ms)",
            recording_run_probe: "Sonde starten",
            recording_sample_rate: "Abtastrate:",
            recording_save_all: "Alle speichern",
            recording_save_location: "Aufnahmedateien werden gespeichert in:",
            recording_save_location_eyebrow: "SPEICHERORT",
            recording_save_name_help: "Dieser Name wird für das Unterverzeichnis verwendet, das Ihre Aufnahmen enthält.",
            recording_save_recordings: "Aufnahmen speichern",
            recording_saving_desc: "Speichern Sie Ihre Aufnahmen und Konfiguration auf der Festplatte. Dateien werden in dem Verzeichnis gespeichert, das Sie während der Konfiguration ausgewählt haben.",
            recording_select_config_placeholder: "Konfiguration auswählen...",
            recording_select_playback_placeholder: "Wiedergabegerät auswählen...",
            recording_select_rate_placeholder: "Rate auswählen...",
            recording_select_recording_placeholder: "Aufnahmegerät auswählen...",
            recording_setup_description_help: "Notizen zur Hörposition, akustischen Behandlung, Geräte-Kette — alles, was sich für die nächste Sitzung zu merken lohnt.",
            recording_setup_description_label: "KONFIGURATIONSBESCHREIBUNG",
            recording_setup_placeholder: "z. B. kleines Schlafzimmer, gleichseitiges Dreieck, Bassfallen in den Ecken, 2,2 m Sweet-Spot zur Ebene",
            recording_signal_type_label: "Signaltyp:",
            recording_size_label: "Größe:",
            recording_smoothing_label: "Glättung:",
            recording_some_channels_missing: "Einige Kanäle fehlen",
            recording_speaker_config: "Sprecherkonfiguration:",
            recording_speakers_catalog_unavailable: "Katalog nicht verfügbar. Frei eintippen — jede Bezeichnung wird unverändert gespeichert.",
            recording_speakers_filter_help: "Tippen, um den spinorama.org-Katalog zu filtern; klicken Sie auf eine Übereinstimmung zum Ausfüllen.",
            recording_speakers_loading_catalog: "Katalog wird von spinorama.org geladen…",
            recording_speakers_per_channel: "LAUTSPRECHER PRO KANAL",
            recording_speakers_placeholder: "Marke und Modell",
            recording_spectrogram: "SPEKTROGRAMM",
            recording_spl_calibration: "SPL-Kalibrierung",
            recording_start_label: "Start:",
            recording_state_complete: "Abgeschlossen",
            recording_state_error: "Fehler",
            recording_state_not_recorded: "Nicht aufgenommen",
            recording_state_recording: "Aufnahme...",
            recording_status_label: "Status",
            recording_stop_recording: "Aufnahme stoppen",
            recording_summary_title: "AUFNAHME-ZUSAMMENFASSUNG",

            // General/shared
            general_cancel: "Abbrechen",
        }
    }

    /// Spanish translations
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete translation table together for each language"
    )]
    pub fn spanish() -> Self {
        Self {
            autoeq_form: AutoEqFormTranslations::for_language(Language::Spanish),

            // Menu bar
            menu_file: "Archivo",
            menu_show: "Mostrar",
            menu_view: "Ver",
            menu_open_config: "Abrir configuración",
            menu_help: "Ayuda",
            menu_quit: "Salir",
            menu_about: "Acerca de",
            menu_keyboard_shortcuts: "Atajos de teclado",

            screen_home: "Inicio",
            screen_player: "Reproductor",
            screen_library: "Biblioteca",
            screen_queue: "Cola",
            screen_studio: "Estudio",
            screen_studio_rack: "Estudio Rack",
            screen_studio_full: "Gráfico de complementos",
            screen_tools: "Estudio y medición",
            screen_recording: "Grabación",
            screen_room_eq: "EQ de sala",
            screen_listening_test: "Entrenamiento auditivo",
            screen_headphone_eq: "EQ de auriculares",
            screen_spinorama: "Spinorama EQ",
            screen_settings: "Ajustes",
            screen_now_playing: "Reproduciendo",
            screen_playlists: "Listas de reproducción",
            screen_streams: "Emisiones",
            listening_test: ListeningTestTranslations {
                language: Language::Spanish,
                eq: EqTrainingTranslations {
                    language: Language::Spanish,
                    mode_eq: "Entrenador de bandas EQ",
                    mode_blind: "A/B a ciegas + ABX",
                    suite_subtitle: "Práctica de escucha crítica",
                    title: "Entrenador de bandas EQ",
                    subtitle: "Compare la señal original y filtrada e identifique la banda modificada.",
                    session_setup: "Configuración de sesión",
                    source: "Fuente",
                    no_track: "No hay pista seleccionada",
                    bands: "Bandas",
                    change: "Cambio",
                    gain: "Ganancia",
                    trials: "Ensayos",
                    start: "Iniciar sesión",
                    restart: "Reiniciar sesión",
                    comparison: EqTrainingComparisonTranslations {
                        requires_ab: "La comparación usa un plugin de Comparación A/B en el rack activo.",
                        add_ab_plugin: "Añada un plugin de Comparación A/B al rack activo antes de entrenar.",
                        filtered_active: "Señal filtrada activa.",
                        original_active: "Señal original activa.",
                    },
                    question: "¿Qué banda se modificó?",
                    complete: "Sesión completada",
                    start_prompt: "Inicie una sesión para comenzar",
                    original: "Original",
                    filtered: "Filtrada",
                    submit: "Confirmar",
                    next: "Siguiente",
                    shortcuts: "Espacio Reproducir/Pausa · 1/2 Comparar · ←/→ Elegir · Intro Confirmar · N Siguiente",
                    configure_start: "Configure una sesión y pulse Iniciar.",
                    session_started: "Sesión iniciada. Compare las dos señales.",
                    correct: "Correcto",
                    learning: EqTrainingLearningTranslations {
                        answer: "Respuesta",
                        courses: "Cursos",
                        progress: "Progreso",
                        guided_courses: "Cursos guiados",
                        guided_courses_subtitle: "Avance desde cambios de EQ amplios y evidentes hasta dominar las bandas estrechas.",
                        start_course: "Iniciar curso",
                        training_progress: "Progreso del entrenamiento",
                        coach_recommendation: "Recomendación del entrenador",
                        recent_sessions: "Sesiones recientes",
                        audition_path_hint: "Se crea automáticamente una ruta de escucha aislada temporal y se elimina al salir.",
                        add_current: "Añadir actual",
                        previous: "Anterior",
                        set_loop_start: "Definir inicio del bucle",
                        set_loop_end: "Definir fin del bucle",
                        toggle_loop: "Alternar bucle",
                    },
                },
                setup: ListeningTestSetupTranslations {
                    title: "Prueba auditiva con niveles igualados",
                    subtitle: "Compare dos racks o grafos enrutados con asignaciones ocultas y reproducibles.",
                    load_session: "Cargar sesión",
                    save_session: "Guardar sesión",
                    use_current: "Usar rack/grafo actual",
                    load_path: "Cargar ruta JSON",
                    simple_rack: "Rack lineal sencillo",
                    add_processor: "Añadir procesador",
                    edit_graph: "Editar como grafo enrutado",
                    edit_json: "JSON experto…",
                    editing: "Editando",
                    remove: "Eliminar",
                    graph_hint: "Haga doble clic en un nodo para editar sus parámetros JSON.",
                    done: "Listo",
                    cancel: "Cancelar",
                    level_title: "Igualación de nivel reproducible",
                    level_description: "Renderiza ambas rutas sin conexión desde el mismo segmento multimedia sincronizado con la métrica de nivel elegida.",
                    level: ListeningTestLevelTranslations {
                        target_metric: "Métrica de nivel de programa",
                        momentary_lufs: "LUFS momentáneo (EBU R128)",
                        short_term_lufs: "LUFS a corto plazo (EBU R128)",
                        rms_dbfs: "Nivel RMS (dBFS)",
                        segment_start: "Inicio del segmento",
                        use_current_position: "Usar posición actual",
                        window: "Ventana de medición",
                        tolerance: "Tolerancia de igualación",
                        max_correction: "Límite de seguridad de corrección",
                        media_segment: "Segmento multimedia",
                        media_identity: "Identidad del contenido",
                        correction: "Corrección de la ruta B",
                        residual: "Error residual",
                        within_tolerance: "Dentro de tolerancia",
                        outside_tolerance: "Fuera de tolerancia",
                        load_saved_media: "Cargar segmento multimedia guardado",
                        media_loaded: "Multimedia guardado cargado al inicio registrado",
                        media_unavailable: "El archivo multimedia guardado no está disponible",
                        media_identity_mismatch: "El contenido multimedia ya no coincide con esta sesión",
                        seconds_unit: "s",
                    },
                    measure_prepare: "Medir y preparar",
                    plugin: "plugin",
                    plugins: "plugins",
                    nodes: "nodos",
                    routes: "rutas",
                    current_chain: "Cadena actual",
                    path_json_filter: "Ruta A/B JSON",
                    session_filter: "Sesión de prueba auditiva",
                },
                trial: ListeningTestTrialTranslations {
                    title: "Ensayo a ciegas",
                    start_blind_ab: "Iniciar A/B a ciegas",
                    start_abx: "Iniciar ABX",
                    no_session: "Cargue una sesión validada tras igualar niveles o prepare una con las rutas y el segmento sincronizado.",
                    play_first: "Reproducir primero",
                    play_second: "Reproducir segundo",
                    reference_a: "Referencia A",
                    reference_b: "Referencia B",
                    unknown_x: "X desconocida",
                    prefer_first: "Preferir primero",
                    prefer_second: "Preferir segundo",
                    x_is_a: "X es A",
                    x_is_b: "X es B",
                    confidence: "% de confianza",
                    notes_placeholder: "Notas opcionales (se revelan con el resultado confirmado)",
                    trials: "ensayos",
                },
                status: ListeningTestStatusTranslations {
                    select_paths: "Seleccione dos cadenas DSP para comenzar.",
                    captured: "Topología DSP actual capturada sin aplanar las rutas.",
                    load_or_prepare: "Cargue o prepare primero una sesión con niveles igualados.",
                    select_paths_and_track: "Seleccione ambas rutas y reproduzca o ponga en cola una pista local.",
                    measuring: "Renderizando rutas sincronizadas y midiendo con la métrica configurada…",
                    no_session: "No hay ninguna sesión de prueba auditiva cargada.",
                    add_ab_plugin: "Añada un plugin de Comparación A/B al rack activo antes de reproducir señales.",
                    cue_active: "Señal activa con corrección fija guardada y transporte sincronizado.",
                    answer_committed: "Respuesta confirmada; la asignación ya está disponible en el resultado.",
                    path_loaded: "Configuración de ruta cargada y validada.",
                    session_loaded: "Sesión reproducible validada cargada.",
                    session_saved: "Sesión validada guardada sin revelar la asignación pendiente.",
                    graph_updated: "Topología del grafo actualizada; debe preparar de nuevo la igualación.",
                    params_object: "Los parámetros del plugin deben ser un objeto JSON.",
                    params_invalid: "El JSON de parámetros aún no es válido",
                    params_updated: "Parámetros del nodo actualizados; prepare de nuevo la igualación.",
                    rack_updated: "Parámetros del rack actualizados; prepare de nuevo la igualación.",
                    processor_added: "Procesador añadido; prepare de nuevo la igualación.",
                    processor_removed: "Procesador eliminado; prepare de nuevo la igualación.",
                    rack_reordered: "Rack reordenado; prepare de nuevo la igualación.",
                    graph_converted: "Ruta lineal convertida en grafo enrutado editable sin cambiar el orden.",
                    prepared: "Corrección LUFS fija a corto plazo preparada para la ruta B",
                    trial_started: "Ensayo iniciado; las asignaciones están ocultas",
                    select_path: "Seleccione o cargue primero una ruta.",
                    select_graph_path: "Seleccione primero una ruta de grafo.",
                    not_selected: "No seleccionado",
                    pass_through: "Paso directo",
                    linear_rack: "Rack lineal",
                    routed_graph: "Grafo enrutado",
                },
            },
            library_albums: "Álbumes",
            library_tracks: "Pistas",
            library_artists: "Artistas",
            library_genres: "Géneros",
            library_composers: "Compositores",
            library_years: "Años",
            library_search: "Buscar",
            library_scan: "Escanear",
            library_scanning: "Escaneando...",
            library_stereo_multi: "Estéreo / Multi",

            queue_title: "Cola",
            queue_empty: "Cola vacía",
            queue_now_playing: "Reproduciendo ahora",
            queue_no_track_playing: "No hay pista reproduciéndose",
            queue_select_album: "Seleccione un álbum de la cola",
            queue_replay_gain: "ReplayGain:",
            queue_channels: "Canales:",
            queue_disc: "Disco",
            queue_albums: "álbumes",
            queue_clear: "Vaciar cola",
            queue_undo_clear: "Deshacer vaciado",
            queue_undo_remove: "Deshacer eliminación",
            queue_save_as_playlist: "Guardar como lista",
            queue_move_up: "Mover arriba",
            queue_move_down: "Mover abajo",

            devices_title: "Dispositivos de salida de audio",
            directories_add: "Añadir directorio",
            settings_theme: "Tema",
            settings_language: "Idioma",
            settings_active: "Activo",

            settings_total_albums: "ÁLBUMES TOTAL",
            settings_total_tracks: "PISTAS TOTAL",
            settings_directories: "DIRECTORIOS",
            settings_managed_directories: "Directorios gestionados",
            settings_remove: "Eliminar",
            settings_library_actions: "Acciones de biblioteca",
            settings_rescan_all: "Reescanear todo",

            settings_replaygain: "ReplayGain",
            settings_enable_replaygain: "Activar ReplayGain",
            settings_replaygain_desc: "Ajustar automáticamente el volumen a un nivel estándar",
            settings_on: "Activado",
            settings_off: "Desactivado",
            settings_mode: "Modo",
            settings_mode_desc: "Normalización por pista o por álbum",
            settings_track: "Pista",
            settings_album: "Álbum",
            settings_compute_replaygain: "Calcular ReplayGain",
            settings_compute_replaygain_desc: "Analizar y etiquetar pistas sin datos ReplayGain",
            settings_compute: "Calcular",

            settings_audio_analysis: "Análisis de audio",
            settings_compute_bliss: "Calcular análisis Bliss",
            settings_compute_bliss_desc: "Extraer tempo y características espectrales para similitud musical",
            settings_compute_waveform: "Calcular forma de onda",
            settings_compute_waveform_desc: "Generar formas de onda visuales para las pistas",

            settings_database_maintenance: "Mantenimiento de base de datos",
            settings_clean_database: "Borrar biblioteca local",
            settings_clean_database_desc: "Eliminar álbumes, pistas, historial de escaneo y caché local obsoleta. Se conservan las conexiones al servidor.",
            settings_clean: "Borrar",

            settings_default_badge: "Predeterminado",

            settings_tab_library: "Biblioteca local",
            settings_tab_theme: "Apariencia",
            settings_tab_language: "Idioma",
            settings_tab_keybindings: "Atajos de teclado",
            settings_tab_audio_device: "Dispositivo de audio",
            settings_tab_misc: "Recursos",
            settings_tab_federation: "Streaming",
            settings_tab_servers: "Server",
            settings_tab_metadata: "Metadatos",
            settings_tab_release_channel: "Funciones",
            settings_release_channel_title: "Disponibilidad de funciones",
            settings_release_channel_description: "Elija el nivel de madurez visible. Beta incluye las funciones estables; Alfa incluye todos los niveles. Esto no instala una actualización.",
            playback_no_track: "No hay pista reproduciéndose",
            playback_default_device: "Predeterminado",

            // Spinorama and AutoEQ surfaces
            autoeq_allow_delay: "Permitir retraso",
            autoeq_allow_lf_boost: "Permitir aumento de BF",
            autoeq_asymmetric_loss: "Pérdida asimétrica",
            autoeq_auto_detect_f3: "Detección automática F3",
            autoeq_broadband_target: "Coincidencia de objetivo de banda ancha",
            autoeq_curve_smoothing: "Suavizado de curva",
            autoeq_enable_delay: "Activar corrección de retraso",
            autoeq_enable_multi_measurement: "Activar multi-medición",
            autoeq_enable_time_alignment: "Activar alineación temporal entre altavoces",
            autoeq_eq_design_desc: "Configuración del algoritmo de diseño y optimización EQ",
            autoeq_excursion_protection: "Protección de excursión",
            autoeq_filter_config_desc: "Configurar características del filtro y rangos de frecuencia",
            autoeq_fine_tune_optimizer: "Ajustar el motor de optimización",
            autoeq_fixed_octave_smoothing: "Suavizado de octava de ancho fijo",
            autoeq_hf_shelving: "Solo shelving de HF",
            autoeq_higher_quality: "La calidad más alta toma más tiempo pero encuentra mejores correcciones",
            autoeq_how_many_filters: "Cuántos filtros y de qué tipo?",
            autoeq_how_optimizer_evaluates: "Cómo el optimizador evalúa la calidad de la corrección",
            autoeq_listening_distance: "Distancia de escucha y pendiente objetivo",
            autoeq_multi_measurement: "Optimización de multi-medición",
            autoeq_multi_seat: "Optimización multi-asiento",
            autoeq_multi_seat_desc: "Alineación multi-altavoz, coincidencia de timbre y optimización de asientos",
            autoeq_optimization_goals: "Objetivos de optimización y curva objetivo",
            autoeq_optimize_polarity: "Optimizar polaridad",
            autoeq_penalize_peaks: "Penalizar más picos que depresiones",
            autoeq_phase_alignment: "Alineación de fase",
            autoeq_psychoacoustic_smoothing: "Suavizado psicoacústico",
            autoeq_reproducible_seed: "Semilla reproducible",
            autoeq_requires_delay_support: "Requiere una computadora o interfaz HW que admita retraso",
            autoeq_schroeder_split: "Schroeder Split",
            autoeq_select_filter_engine: "Seleccione el motor de filtro para su corrección",
            autoeq_shelf_filters: "Filtros shelf para equilibrio tonal amplio",
            autoeq_strategy_multiple: "Estrategia para combinar múltiples posiciones de medición",
            autoeq_target_options: "Opciones de curva objetivo y corrección de sala",
            autoeq_target_tilt: "Inclinación objetivo",
            autoeq_timbre_matching: "Coincidencia de timbre entre canales",
            autoeq_voice_of_god: "Voz de Dios",
            autoeq_voice_of_god_correction: "Corrección de voz de Dios",
            autoeq_what_optimize: "Para qué debe optimizar el EQ?",
            spinorama_apply_desc: "Aplique el EQ a la reproducción o exporte a varios formatos.",
            spinorama_apply_export: "Aplicar y exportar",
            spinorama_available_speakers: "Altavoces disponibles",
            spinorama_cea2034: "CEA2034 Spinorama",
            spinorama_choose_optimize: "Elige qué debe optimizar el optimizador.",
            spinorama_configure_optimization: "Configurar optimización",
            spinorama_eq_filters: "Filtros EQ",
            spinorama_error_loading_data: "Error al cargar datos",
            spinorama_export: "Exportar",
            spinorama_failed_load: "Error al cargar datos de spinorama",
            spinorama_frequency_response: "Respuesta de frecuencia",
            spinorama_generate_speaker_eq: "Generar EQ del altavoz",
            spinorama_go_back_optimize: "Vuelva y ejecute la optimización para generar una curva EQ.",
            spinorama_horizontal: "Horizontal",
            spinorama_loading: "Cargando datos de Spinorama...",
            spinorama_loading_curves: "Cargando curvas de spinorama...",
            spinorama_no_results: "Sin resultados",
            spinorama_optimization_mode: "Modo de optimización",
            spinorama_optimization_process: "Proceso de optimización",
            spinorama_optimization_results: "Resultados de optimización",
            spinorama_pir: "PIR (en sala)",
            spinorama_review_desc: "Revise los resultados de EQ optimizados y la respuesta de frecuencia.",
            spinorama_review_results: "Revisar resultados",
            spinorama_search_desc: "Busque su modelo de altavoz en las medidas de spinorama.org.",
            spinorama_select_curve: "Seleccione qué curva de medida aplanar.",
            spinorama_select_export: "Seleccione el formato de exportación y guarde su EQ.",
            spinorama_select_speaker: "Seleccionar altavoz",
            spinorama_selected_speaker: "Altavoz seleccionado",
            spinorama_set_parameters: "Establezca los parámetros de optimización para su EQ de altavoz.",
            spinorama_speaker_search: "Búsqueda de altavoz",
            spinorama_target_curve: "Curva objetivo",
            spinorama_title: "Spinorama",
            spinorama_vertical: "Vertical",

            // Room EQ surface
            roomeq_apply_as_graph: "Aplicar como gráfico",
            roomeq_apply_graph_help: "Esta optimización incluye filtros de cruce y procesamiento por altavoz que requiere la vista gráfica completa.",
            roomeq_apply_to_rack: "Aplicar al rack",
            roomeq_arrival_ms: "Llegada (ms)",
            roomeq_backup_current_rack: "Respaldar rack actual",
            roomeq_backup_rack_help: "Guarde una copia de su rack de plugins actual antes de aplicar los cambios.",
            roomeq_channel: "Canal",
            roomeq_channel_configuration: "Configuración del canal",
            roomeq_channel_result: "Resultado del canal",
            roomeq_choose_workflow: "Elige tu flujo de trabajo",
            roomeq_click_next_to_review: "Haga clic en Siguiente para revisar los resultados.",
            roomeq_configuration_check: "Verificación de configuración",
            roomeq_configuration_summary: "Resumen de configuración",
            roomeq_custom_target_editor: "Editor de curva objetivo personalizada",
            roomeq_customize_target: "Personalizar curva objetivo...",
            roomeq_delay_detection_incomplete: "La detección de retraso no se completó",
            roomeq_delay_ms: "Retraso (ms)",
            roomeq_done_button: "Hecho",
            roomeq_eq_exists_in_rack: "Existe un plugin EQ en su rack. Se actualizará con los nuevos filtros.",
            roomeq_error: "Error",
            roomeq_export_and_apply: "Exportar y aplicar",
            roomeq_export_button: "Exportar...",
            roomeq_export_desc: "Exporte la cadena DSP o aplique directamente al reproductor.",
            roomeq_export_options: "Opciones de exportación",
            roomeq_far_field_desc: "Campo lejano:  >3 m (sala de cine)",
            roomeq_format_label: "Formato:",
            roomeq_playback_target: "Destino de reproducción",
            roomeq_open_saved_field: "Abrir informe de puesta en servicio",
            roomeq_select_saved_graph: "Seleccionar grafo DSP guardado",
            roomeq_select_field_report: "Seleccionar informe de puesta en servicio",
            roomeq_target_routed: "Este destino admite el enrutamiento estándar de graves.",
            roomeq_target_routing_unsupported: "Este destino no admite el enrutamiento de graves.",
            roomeq_target_limiter: "La protección configurada puede requerir un limitador incompatible con este destino. La reproducción nativa puede conservar la protección.",
            roomeq_target_normalized_profile: "Wavelet normaliza los perfiles importados. Use el perfil para la ecualización relativa y ajuste el nivel de reproducción en el dispositivo.",
            roomeq_target_final_check: "Compruebe el grafo final, la frecuencia de muestreo y los recursos antes de exportar.",
            roomeq_from_json_file: "Desde archivo JSON",
            roomeq_from_recording_session: "De la sesión de grabación",
            roomeq_full_configuration: "Configuración completa",
            roomeq_full_parameters: "Parámetros completos (Optimizador)",
            roomeq_full_wizard: "Asistente completo",
            roomeq_gain_db: "Ganancia (dB)",
            roomeq_graph_help: "Haga clic en el gráfico para agregar puntos de control. Arrastra puntos para ajustar. Doble clic en un punto para eliminarlo.",
            roomeq_iir_desc: "IIR: baja latencia (<5 ms)",
            roomeq_import_button: "Importar...",
            roomeq_import_from_json_desc: "Importe medidas de un archivo JSON guardado anteriormente.",
            roomeq_load_measurement_data: "Cargar datos de medida",
            roomeq_mid_field_desc: "Campo medio:  1,5–3 m (sofá)",
            roomeq_mixed_phase_desc: "Fase mixta: mejor calidad",
            roomeq_multi_position: "MULTI-POSICIÓN",
            roomeq_near_field_desc: "Campo cercano: <1,5 m (escritorio)",
            roomeq_no_delay_data: "No hay datos de retraso disponibles",
            roomeq_no_eq_in_rack: "Sin plugin EQ en el rack. Se agregará un nuevo EQ al final de la cadena de procesamiento.",
            roomeq_optimization_completed: "Optimización completada",
            roomeq_optimization_process: "Proceso de optimización",
            roomeq_optimization_progress: "Progreso de optimización",
            roomeq_per_channel_alignment_delays: "Retrasos de alineación por canal",
            roomeq_presets_button: "Preajustes ▾",
            roomeq_review_desc: "Revise los resultados de optimización antes de aplicar.",
            roomeq_review_results: "Revisar resultados",
            roomeq_run_optimization: "Ejecutar optimización",
            roomeq_run_optimization_desc: "Ejecute el proceso de optimización para cada canal.",
            roomeq_save_rack_backup: "Guardar copia del rack...",
            roomeq_select_channel: "Seleccionar canal",
            roomeq_simple_wizard: "Asistente simple",
            roomeq_snr_db: "SNR (dB)",
            roomeq_start_optimization: "Iniciar optimización",

            // Recording surface
            recording_actions: "ACCIONES",
            recording_all_channels_recorded: "Todos los canales grabados",
            recording_avg_spl: "SPL medio",
            recording_base_directory: "Directorio base:",
            recording_bass_anchor: "Ancla de bajos",
            recording_bass_precision: "Precisión de bajos:",
            recording_browse: "Examinar...",
            recording_calibration_help: "Cargue un archivo de calibración del micrófono (CSV) para compensar la respuesta de frecuencia del micrófono",
            recording_capture_desc: "Pruebe cada canal individualmente. Las señales se reproducirán secuencialmente con una pausa de 1 segundo entre canales.",
            recording_ch_short: "Can",
            recording_channel_column: "Canal",
            recording_channel_frequency_range: "RANGO DE FRECUENCIA POR CANAL",
            recording_channel_label: "Canal:",
            recording_channel_metrics: "MÉTRICAS POR CANAL",
            recording_channel_status: "ESTADO DE LOS CANALES",
            recording_channels_label: "Canales:",
            recording_channels_recorded: "Canales grabados",
            recording_clarity: "CLARIDAD (C50/C80 dB)",
            recording_clear: "Borrar",
            recording_config_desc: "Configure sus dispositivos de reproducción y grabación, configure el enrutamiento de canales y cargue la calibración del micrófono.",
            recording_convert_button: "Convertir",
            recording_convert_format_title: "Convertir formato de grabación",
            recording_distortion: "DISTORSIÓN (THD+N %)",
            recording_duration_label: "Duración:",
            recording_end_label: "Fin:",
            recording_enter_name_placeholder: "Ingrese un nombre de grabación",
            recording_evaluating_desc: "Revise la respuesta de frecuencia, fase, retardo de grupo y respuesta al impulso.",
            recording_file_label: "Archivo:",
            recording_files_config_data: "- Datos de configuración y medición",
            recording_files_to_save: "ARCHIVOS A GUARDAR",
            recording_full_path: "Ruta completa:",
            recording_group_delay: "RETARDO DE GRUPO (ms)",
            recording_impulse_response: "RESPUESTA AL IMPULSO",
            recording_input_device: "Dispositivo de entrada",
            recording_interface: "Interfaz",
            recording_level_label: "Nivel:",
            recording_load_from_file: "Cargar desde archivo",
            recording_load_previous: "Cargar anterior",
            recording_magnitude: "MAGNITUD (dB)",
            recording_mic_in: "Entrada del micrófono",
            recording_name_eyebrow: "NOMBRE DE LA GRABACIÓN",
            recording_name_label: "Nombre:",
            recording_name_placeholder: "Nombre",
            recording_no_calibration_placeholder: "No se cargó archivo de calibración",
            recording_no_directory: "Sin directorio seleccionado",
            recording_no_dir_warning: "No se seleccionó directorio de guardado. Vuelva a la configuración para seleccionar uno.",
            recording_no_output_dir: "Debe seleccionar un directorio de salida antes de grabar.",
            recording_no_recordings_warning: "No hay grabaciones que guardar. Vuelva a la captura para grabar canales.",
            recording_noise_floor: "Piso de ruido",
            recording_not_set: "Sin definir",
            recording_num_channels: "Número de canales:",
            recording_older_format: "Este archivo de grabación utiliza un formato más antiguo.",
            recording_output_device: "Dispositivo de salida",
            recording_phase: "FASE (grados)",
            recording_post_silence: "Silencio posterior (s):",
            recording_pre_silence: "Silencio anterior (s):",
            recording_probe_delay: "Sonda de retardo de ráfaga tonal",
            recording_re_record: "Regrabar",
            recording_record: "Grabar",
            recording_record_all_channels: "Grabar todos los canales",
            recording_redo_all: "Rehacer todo",
            recording_room_dimensions: "DIMENSIONES DE LA SALA",
            recording_room_dimensions_help: "Ancho × Profundidad × Altura. Opcional, pero permite al optimizador autoajustar la frecuencia de Schroeder a partir del volumen de la sala.",
            recording_rt60: "DECAÍMIENTO RT60 (ms)",
            recording_run_probe: "Lanzar sonda",
            recording_sample_rate: "Frecuencia de muestreo:",
            recording_save_all: "Guardar todo",
            recording_save_location: "Los archivos de grabación se guardarán en:",
            recording_save_location_eyebrow: "UBICACIÓN DE GUARDADO",
            recording_save_name_help: "Este nombre se utilizará para el subdirectorio que contiene sus grabaciones.",
            recording_save_recordings: "Guardar grabaciones",
            recording_saving_desc: "Guarde sus grabaciones y configuración en el disco. Los archivos se guardarán en el directorio que seleccionó durante la configuración.",
            recording_select_config_placeholder: "Seleccionar configuración...",
            recording_select_playback_placeholder: "Seleccionar dispositivo de reproducción...",
            recording_select_rate_placeholder: "Seleccionar frecuencia...",
            recording_select_recording_placeholder: "Seleccionar dispositivo de grabación...",
            recording_setup_description_help: "Notas sobre la posición de escucha, el tratamiento acústico, la cadena de equipos, cualquier cosa que valga la pena recordar para la próxima sesión.",
            recording_setup_description_label: "DESCRIPCIÓN DE CONFIGURACIÓN",
            recording_setup_placeholder: "p. ej. dormitorio pequeño, triángulo equilátero, trampas de bajos en las esquinas, punto dulce a 2,2 m del plano",
            recording_signal_type_label: "Tipo de señal:",
            recording_size_label: "Tamaño:",
            recording_smoothing_label: "Suavizado:",
            recording_some_channels_missing: "Faltan algunos canales",
            recording_speaker_config: "Configuración del altavoz:",
            recording_speakers_catalog_unavailable: "Catálogo no disponible. Escriba libremente — cualquier etiqueta se guarda tal cual.",
            recording_speakers_filter_help: "Escriba para filtrar el catálogo de spinorama.org; haga clic en una coincidencia para rellenar.",
            recording_speakers_loading_catalog: "Cargando catálogo desde spinorama.org…",
            recording_speakers_per_channel: "ALTAVOCES POR CANAL",
            recording_speakers_placeholder: "Marca y modelo",
            recording_spectrogram: "ESPECTROGRAMA",
            recording_spl_calibration: "Calibración SPL",
            recording_start_label: "Inicio:",
            recording_state_complete: "Completado",
            recording_state_error: "Error",
            recording_state_not_recorded: "No grabado",
            recording_state_recording: "Grabando...",
            recording_status_label: "Estado",
            recording_stop_recording: "Detener grabación",
            recording_summary_title: "RESUMEN DE LA GRABACIÓN",

            // General/shared
            general_cancel: "Cancelar",
        }
    }
}

include!("translations_pseudo_generated.rs");
