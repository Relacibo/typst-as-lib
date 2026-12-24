use typst::{
    diag::{FileError, FileResult},
    ecow::eco_format,
    foundations::Bytes,
    syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot, package::PackageSpec},
    text::Font,
};

fn try_virtual_path(path: &str) -> FileResult<VirtualPath> {
    VirtualPath::new(path)
        .map_err(|err| FileError::Other(Some(eco_format!("invalid path {path:?}: {err}"))))
}

/// Converts types into a Typst [`FileId`].
pub trait IntoFileId {
    /// Converts into a file ID.
    ///
    /// # Panics
    ///
    /// The implementations for path strings panic if the path is not a valid
    /// virtual path, i.e. if it escapes the root or contains a backslash. Use
    /// [`try_into_file_id`](Self::try_into_file_id) for untrusted paths.
    fn into_file_id(self) -> FileId
    where
        Self: std::marker::Sized;

    /// Converts into a file ID, returning an error if the path is invalid.
    ///
    /// The default implementation calls [`into_file_id`](Self::into_file_id).
    /// Override it if that conversion can panic.
    fn try_into_file_id(self) -> FileResult<FileId>
    where
        Self: std::marker::Sized,
    {
        Ok(self.into_file_id())
    }
}

impl IntoFileId for FileId {
    fn into_file_id(self) -> FileId {
        self
    }
}

impl IntoFileId for &str {
    fn into_file_id(self) -> FileId {
        self.try_into_file_id().expect("valid virtual path")
    }

    fn try_into_file_id(self) -> FileResult<FileId> {
        let vpath = try_virtual_path(self)?;
        Ok(RootedPath::new(VirtualRoot::Project, vpath).intern())
    }
}

impl IntoFileId for (PackageSpec, &str) {
    fn into_file_id(self) -> FileId {
        self.try_into_file_id().expect("valid virtual path")
    }

    fn try_into_file_id(self) -> FileResult<FileId> {
        let (p, id) = self;
        let vpath = try_virtual_path(id)?;
        Ok(RootedPath::new(VirtualRoot::Package(p), vpath).intern())
    }
}

/// Converts types into a Typst [`Source`].
pub trait IntoSource {
    /// Converts into a source file.
    ///
    /// # Panics
    ///
    /// The implementations for `(path, source)` tuples with a string path panic
    /// if the path is not a valid virtual path. For untrusted paths, create the
    /// [`FileId`] with [`IntoFileId::try_into_file_id`] and pass that instead.
    fn into_source(self) -> Source
    where
        Self: std::marker::Sized;
}

impl IntoSource for Source {
    fn into_source(self) -> Source {
        self
    }
}

impl IntoSource for (&str, String) {
    fn into_source(self) -> Source {
        let (path, source) = self;
        Source::new(path.into_file_id(), source)
    }
}

impl IntoSource for (&str, &str) {
    fn into_source(self) -> Source {
        let (path, source) = self;
        (path, source.to_owned()).into_source()
    }
}

impl IntoSource for (FileId, String) {
    fn into_source(self) -> Source {
        let (id, source) = self;
        Source::new(id, source)
    }
}

impl IntoSource for (FileId, &str) {
    fn into_source(self) -> Source {
        let (id, source) = self;
        Source::new(id, source.to_owned())
    }
}

impl IntoSource for String {
    fn into_source(self) -> Source {
        Source::detached(self)
    }
}

impl IntoSource for &str {
    fn into_source(self) -> Source {
        Source::detached(self.to_owned())
    }
}

/// Converts types into Typst [`Bytes`].
pub trait IntoBytes {
    /// Converts into bytes.
    fn into_bytes(self) -> Bytes
    where
        Self: std::marker::Sized;
}

impl IntoBytes for &[u8] {
    fn into_bytes(self) -> Bytes {
        Bytes::new(self.to_vec())
    }
}

impl IntoBytes for Vec<u8> {
    fn into_bytes(self) -> Bytes {
        Bytes::new(self)
    }
}

impl IntoBytes for Bytes {
    fn into_bytes(self) -> Bytes {
        self
    }
}

/// Converts types into an iterator of Typst [`Font`]s.
pub trait IntoFonts
where
    Self: std::marker::Sized,
{
    /// Converts into an iterator of fonts.
    fn into_fonts(self) -> Box<dyn Iterator<Item = Font>>;
}

impl IntoFonts for &[u8] {
    fn into_fonts(self) -> Box<dyn Iterator<Item = Font>> {
        Box::new(Font::iter(Bytes::new(self.to_vec())))
    }
}

impl IntoFonts for Vec<u8> {
    fn into_fonts(self) -> Box<dyn Iterator<Item = Font>> {
        Box::new(Font::iter(Bytes::new(self)))
    }
}

impl IntoFonts for Font {
    fn into_fonts(self) -> Box<dyn Iterator<Item = Font>> {
        Box::new(std::iter::once(self))
    }
}

impl IntoFonts for Bytes {
    fn into_fonts(self) -> Box<dyn Iterator<Item = Font>> {
        Box::new(Font::iter(self))
    }
}
