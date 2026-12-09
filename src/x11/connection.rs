// Copyright 2026 Tauri Programme within The Commons Conservancy
// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: MIT

use x11rb::connection::Connection;
use x11rb::errors::{ConnectionError, ReplyError};
use x11rb::protocol::xproto::{self, ConnectionExt as _};
use x11rb::rust_connection::RustConnection;

pub(super) type X11Error = ReplyError;

x11rb::atom_manager! {
    pub(crate) Atoms: AtomsCookie {
        _NET_SUPPORTED,
        _NET_CLIENT_LIST,
        _NET_FRAME_EXTENTS,
        _NET_WM_STATE,
        _NET_WM_STATE_ABOVE,
        _NET_WM_STATE_BELOW,
    }
}

#[derive(Debug)]
pub(crate) struct XConnection {
    connection: RustConnection,
    atoms: Atoms,
    supported: Vec<u32>,
}

impl XConnection {
    pub(super) fn new(
        display: &str,
        root: xproto::Window,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let (connection, _) = RustConnection::connect(Some(display))?;
        let atoms = Atoms::new(&connection)?.reply()?;
        let supported = connection
            .get_property(
                false,
                root,
                atoms._NET_SUPPORTED,
                xproto::AtomEnum::ATOM,
                0,
                u32::MAX,
            )?
            .reply()?
            .value32()
            .map(|values| values.collect())
            .unwrap_or_default();
        Ok(Self {
            connection,
            atoms,
            supported,
        })
    }

    pub(crate) fn xcb_connection(&self) -> &RustConnection {
        &self.connection
    }

    pub(super) fn atoms(&self) -> &Atoms {
        &self.atoms
    }

    pub(super) fn flush_requests(&self) -> Result<(), ConnectionError> {
        self.connection.flush()
    }

    pub(super) fn hint_is_supported(&self, atom: u32) -> bool {
        self.supported.contains(&atom)
    }

    pub(super) fn get_property(
        &self,
        window: xproto::Window,
        atom: u32,
        type_: u32,
    ) -> Result<Vec<u32>, ReplyError> {
        Ok(self
            .connection
            .get_property(false, window, atom, type_, 0, u32::MAX)?
            .reply()?
            .value32()
            .map(|values| values.collect())
            .unwrap_or_default())
    }
}
