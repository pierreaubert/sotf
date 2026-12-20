use sotf_audio_player::federation_config::FederationSourceEntry;

#[derive(Debug, Clone)]
pub struct FederationEditState {
    pub source: FederationSourceEntry,
    /// Field index within the source-specific connection fields
    /// 0..N are connection fields, N is `display_name`, N+1 is priority, N+2 is enabled
    pub selected_field: usize,
    pub editing_value: bool,
    pub edit_buffer: String,
    pub is_new: bool,
}

impl FederationEditState {
    #[must_use]
    pub fn new(source: FederationSourceEntry, is_new: bool) -> Self {
        Self {
            source,
            selected_field: 0,
            editing_value: false,
            edit_buffer: String::new(),
            is_new,
        }
    }

    /// Total number of editable fields (connection fields + name + priority)
    #[must_use]
    pub fn field_count(&self) -> usize {
        self.source.connection.field_names().len() + 2
    }

    /// Get label for the field at the given index
    #[must_use]
    pub fn field_label(&self, index: usize) -> &str {
        let conn_fields = self.source.connection.field_names();
        match index.cmp(&conn_fields.len()) {
            std::cmp::Ordering::Less => conn_fields[index],
            std::cmp::Ordering::Equal => "Display Name",
            std::cmp::Ordering::Greater => "Priority",
        }
    }

    /// Get value for the field at the given index
    #[must_use]
    pub fn field_value(&self, index: usize) -> String {
        let conn_fields = self.source.connection.field_names();
        match index.cmp(&conn_fields.len()) {
            std::cmp::Ordering::Less => self.source.connection.field_value(index),
            std::cmp::Ordering::Equal => self.source.display_name.clone(),
            std::cmp::Ordering::Greater => self.source.priority.to_string(),
        }
    }

    /// Returns `true` if the field at `index` holds a secret credential.
    #[must_use]
    pub fn is_secret_field(&self, index: usize) -> bool {
        let conn_field_count = self.source.connection.field_names().len();
        index < conn_field_count && self.source.connection.is_secret_field(index)
    }

    /// Enter edit mode for the currently selected field.
    ///
    /// Secret fields start with an empty buffer rather than the asterisk
    /// display mask so pressing Enter twice cannot overwrite the stored
    /// credential with asterisks.
    pub fn start_editing(&mut self) {
        if self.is_secret_field(self.selected_field) {
            self.edit_buffer.clear();
        } else {
            self.edit_buffer = self.field_value(self.selected_field);
        }
        self.editing_value = true;
    }

    /// Commit the current edit buffer to the selected field.
    ///
    /// For secret fields, an empty buffer preserves the existing stored secret.
    pub fn commit_edit(&mut self) {
        let value = std::mem::take(&mut self.edit_buffer);
        if !(self.is_secret_field(self.selected_field) && value.is_empty()) {
            self.set_field_value(self.selected_field, &value);
        }
        self.editing_value = false;
    }

    /// Set value for the field at the given index
    pub fn set_field_value(&mut self, index: usize, value: &str) {
        let conn_field_count = self.source.connection.field_names().len();
        if index < conn_field_count {
            self.source.connection.set_field_value(index, value);
        } else if index == conn_field_count {
            self.source.display_name = value.to_string();
        } else if let Ok(p) = value.parse() {
            self.source.priority = p;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sotf_audio_player::federation_config::SourceConnectionConfig;

    #[test]
    fn unchanged_secret_edit_preserves_stored_credential() {
        let entry = FederationSourceEntry {
            source_id: "peer:test".to_string(),
            display_name: "Home Peer".to_string(),
            priority: 1,
            is_enabled: true,
            connection: SourceConnectionConfig::Peer {
                host: "peer.local".to_string(),
                port: 8080,
                accepted_fingerprint: None,
                auth_token: Some("real-secret-token".to_string()),
            },
            is_available: None,
        };
        let mut edit = FederationEditState::new(entry, false);
        edit.selected_field = 3; // API Token
        assert!(edit.is_secret_field(3));

        // Pressing Enter then Enter without typing must not replace the token with masks.
        edit.start_editing();
        assert!(edit.edit_buffer.is_empty());
        edit.commit_edit();
        assert!(!edit.editing_value);
        match &edit.source.connection {
            SourceConnectionConfig::Peer { auth_token, .. } => {
                assert_eq!(auth_token.as_deref(), Some("real-secret-token"));
            }
            _ => unreachable!(),
        }

        // Entering a new non-empty value replaces the stored token.
        edit.start_editing();
        edit.edit_buffer = "rotated-token".to_string();
        edit.commit_edit();
        match &edit.source.connection {
            SourceConnectionConfig::Peer { auth_token, .. } => {
                assert_eq!(auth_token.as_deref(), Some("rotated-token"));
            }
            _ => unreachable!(),
        }
    }
}
