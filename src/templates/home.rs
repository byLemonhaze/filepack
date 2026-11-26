use super::*;

#[derive(Boilerplate)]
pub(crate) struct HomeHtml {
  pub(crate) packages: Vec<PackageSummary>,
}

#[derive(Eq, Ord, PartialEq, PartialOrd)]
enum Section {
  Media(MediaType),
  None,
}

impl Display for Section {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Media(MediaType::Audio) => write!(f, "Audio"),
      Self::Media(MediaType::Image) => write!(f, "Image"),
      Self::Media(MediaType::Text) => write!(f, "Text"),
      Self::Media(MediaType::Video) => write!(f, "Video"),
      Self::Media(MediaType::Web) => write!(f, "Web"),
      Self::None => write!(f, "Other"),
    }
  }
}

struct Package<'a> {
  artwork: bool,
  creator: Option<&'a str>,
  fingerprint: Fingerprint,
  number: u64,
  title: Option<&'a str>,
  totals: &'a Totals,
  year: Option<i64>,
}

impl HomeHtml {
  fn sections(&self) -> BTreeMap<Section, Vec<Package<'_>>> {
    let mut sections = BTreeMap::<Section, Vec<Package>>::new();

    for summary in &self.packages {
      let section = summary
        .metadata
        .as_ref()
        .and_then(|metadata| metadata.media.as_ref())
        .map_or(Section::None, |media| Section::Media(media.ty()));

      sections.entry(section).or_default().push(Package {
        artwork: summary
          .metadata
          .as_ref()
          .is_some_and(|metadata| metadata.artwork.is_some()),
        creator: summary
          .metadata
          .as_ref()
          .and_then(|metadata| metadata.creator.as_deref()),
        fingerprint: summary.fingerprint,
        number: summary.number,
        title: summary
          .metadata
          .as_ref()
          .and_then(|metadata| metadata.title.as_deref()),
        totals: &summary.totals,
        year: summary
          .metadata
          .as_ref()
          .and_then(|metadata| metadata.time.as_ref())
          .map(Time::year),
      });
    }

    sections
  }
}

impl Page for HomeHtml {
  fn class(&self) -> Option<&'static str> {
    Some("catalogue")
  }

  fn stylesheet(&self) -> Option<&'static str> {
    Some("/static/home.css")
  }

  fn title(&self) -> String {
    "Filepack".into()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn empty() {
    assert_eq!(
      HomeHtml {
        packages: Vec::new()
      }
      .to_string(),
      unindent(
        "
          <header class=catalogue-heading>
            <h1>Field Catalogue</h1>
          </header>
          <p>No packages yet. Upload one with <code>filepack upload</code>.</p>
        ",
      ),
    );
  }

  #[test]
  fn sections() {
    let fingerprint = Fingerprint::EXAMPLE.parse::<Fingerprint>().unwrap();

    let audio = Metadata {
      artwork: Some(Image::test("foo.png")),
      creator: Some("foo".parse().unwrap()),
      media: Some(Media::Audio { items: Vec::new() }),
      title: Some("bar".parse().unwrap()),
      ..default()
    };

    let web = Metadata {
      media: Some(Media::Web),
      title: Some("baz".parse().unwrap()),
      ..default()
    };

    assert_eq!(
      HomeHtml {
        packages: vec![
          PackageSummary {
            fingerprint,
            metadata: None,
            number: 0,
            totals: Totals::default(),
          },
          PackageSummary {
            fingerprint,
            metadata: Some(web),
            number: 1,
            totals: Totals::default(),
          },
          PackageSummary {
            fingerprint,
            metadata: Some(audio),
            number: 2,
            totals: Totals::default(),
          },
        ],
      }
      .to_string(),
      unindent(&format!(
        "
          <header class=catalogue-heading>
            <h1>Field Catalogue</h1>
          </header>
          <nav class=drawer-tabs aria-label='Media categories'>
            <a href='#Audio'>Audio</a>
            <a href='#Web'>Web</a>
            <a href='#Other'>Other</a>
          </nav>
          <div class=catalogue-drawer>
            <section id='Audio' aria-labelledby='label-Audio'>
              <header class=drawer-rail>
                <h2 class=inset-label id='label-Audio'>Audio</h2>
                <span>1 package</span>
              </header>
              <ul class=file-cards role=list>
                <li>
                  <a class=file-card href=/package/2>
                    <span class=art-mount aria-hidden=true>
                      <img alt='' loading=lazy src=/artwork/{fingerprint}/thumbnail>
                    </span>
                    <span class=card-label>
                      <span class=record-number>Package 2</span>
                      <strong>bar</strong>
                      <span class=creator>foo</span>
                    </span>
                    <span class=card-footer>
                      <span>0 files</span>
                      <span>0 B</span>
                    </span>
                  </a>
                </li>
              </ul>
            </section>
            <section id='Web' aria-labelledby='label-Web'>
              <header class=drawer-rail>
                <h2 class=inset-label id='label-Web'>Web</h2>
                <span>1 package</span>
              </header>
              <ul class=file-cards role=list>
                <li>
                  <a class=file-card href=/package/1>
                    <span class=art-mount aria-hidden=true>
                    </span>
                    <span class=card-label>
                      <span class=record-number>Package 1</span>
                      <strong>baz</strong>
                    </span>
                    <span class=card-footer>
                      <span>0 files</span>
                      <span>0 B</span>
                    </span>
                  </a>
                </li>
              </ul>
            </section>
            <section id='Other' aria-labelledby='label-Other'>
              <header class=drawer-rail>
                <h2 class=inset-label id='label-Other'>Other</h2>
                <span>1 package</span>
              </header>
              <ul class=file-cards role=list>
                <li>
                  <a class=file-card href=/package/0>
                    <span class=art-mount aria-hidden=true>
                    </span>
                    <span class=card-label>
                      <span class=record-number>Package 0</span>
                      <strong>Untitled package</strong>
                    </span>
                    <span class=card-footer>
                      <span>0 files</span>
                      <span>0 B</span>
                    </span>
                  </a>
                </li>
              </ul>
            </section>
          </div>
        ",
        fingerprint = Fingerprint::EXAMPLE,
      )),
    );
  }
}
