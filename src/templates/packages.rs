use super::*;

#[derive(Boilerplate)]
#[cfg_attr(test, derive(Default))]
pub(crate) struct PackagesHtml {
  pub(crate) order: Order,
  pub(crate) packages: Vec<PackageSummary>,
  pub(crate) sort: Sort,
}

struct Package<'a> {
  creator: Option<&'a str>,
  file_size: u64,
  files: u64,
  fingerprint: Fingerprint,
  media: Option<MediaType>,
  number: u64,
  title: Option<&'a str>,
  year: Option<i64>,
}

impl PackagesHtml {
  fn header(&self, sort: Sort) -> Trusted<String> {
    let class = match sort {
      Sort::Files | Sort::Size => " class=right",
      Sort::Creator | Sort::Media | Sort::Title | Sort::Year => "",
    };
    let direction = if sort == self.sort {
      match self.order {
        Order::Ascending => " aria-sort=ascending",
        Order::Descending => " aria-sort=descending",
      }
    } else {
      ""
    };

    Trusted(format!(
      "<th role=columnheader scope=col{class}{direction}><span class=ledger-label>{sort}</span>{}</th>",
      self.sort_link(sort).0
    ))
  }

  fn packages(&self) -> impl Iterator<Item = Package<'_>> {
    self.packages.iter().map(|summary| Package {
      creator: summary
        .metadata
        .as_ref()
        .and_then(|metadata| metadata.creator.as_deref()),
      file_size: summary.totals.file_size,
      files: summary.totals.files,
      fingerprint: summary.fingerprint,
      media: summary
        .metadata
        .as_ref()
        .and_then(|metadata| metadata.media.as_ref())
        .map(Media::ty),
      number: summary.number,
      title: summary
        .metadata
        .as_ref()
        .and_then(|metadata| metadata.title.as_deref()),
      year: summary
        .metadata
        .as_ref()
        .and_then(|metadata| metadata.time.as_ref())
        .map(Time::year),
    })
  }

  fn path(sort: Sort, order: Order) -> String {
    let mut params = Vec::new();

    if sort != Sort::default() {
      params.push(format!("sort={sort}"));
    }

    if order != Order::default() {
      params.push(format!("order={order}"));
    }

    if params.is_empty() {
      "/packages".into()
    } else {
      format!("/packages?{}", params.join("&"))
    }
  }

  fn sort_link(&self, sort: Sort) -> Trusted<String> {
    let (order, indicator) = if sort == self.sort {
      (
        self.order.toggle(),
        match self.order {
          Order::Ascending => "<span aria-label=ascending> ↑</span>",
          Order::Descending => "<span aria-label=descending> ↓</span>",
        },
      )
    } else {
      (Order::default(), "")
    };
    let path = Self::path(sort, order).replace('&', "&amp;");
    Trusted(format!("<a href='{path}'>{sort}{indicator}</a>"))
  }
}

impl Page for PackagesHtml {
  fn class(&self) -> Option<&'static str> {
    Some("catalogue")
  }

  fn stylesheet(&self) -> Option<&'static str> {
    Some("/static/packages.css")
  }

  fn title(&self) -> String {
    "Packages · Filepack".into()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn list() {
    let fingerprint = Fingerprint::EXAMPLE.parse::<Fingerprint>().unwrap();

    let metadata = Metadata {
      creator: Some("foo".parse().unwrap()),
      media: Some(Media::Audio { items: Vec::new() }),
      time: Some("2024".parse().unwrap()),
      title: Some("bar".parse().unwrap()),
      ..default()
    };

    let totals = Totals {
      directories: 0,
      directory_size: 0,
      file_size: 1536,
      files: 2,
    };

    assert_eq!(
      PackagesHtml {
        packages: vec![
          PackageSummary {
            fingerprint,
            metadata: Some(metadata),
            number: 0,
            totals,
          },
          PackageSummary {
            fingerprint,
            metadata: None,
            number: 1,
            totals: Totals::default(),
          },
        ],
        ..default()
      }
      .to_string(),
      unindent(&format!(
        "
          <header class=catalogue-heading>
            <h1>Packages</h1>
          </header>
          <div class=catalogue-drawer>
            <div class=\"drawer-rail package-sort\">
              <span class=inset-label>Sort by</span>
              <a href='/packages?order=descending'>title<span aria-label=ascending> ↑</span></a>
              <a href='/packages?sort=creator'>creator</a>
              <a href='/packages?sort=year'>year</a>
              <a href='/packages?sort=media'>media</a>
              <a href='/packages?sort=files'>files</a>
              <a href='/packages?sort=size'>size</a>
            </div>
            <table class=package-ledger role=table aria-label=Packages>
              <thead role=rowgroup>
                <tr role=row>
                  <th role=columnheader scope=col aria-sort=ascending><span class=ledger-label>title</span><a href='/packages?order=descending'>title<span aria-label=ascending> ↑</span></a></th>
                  <th role=columnheader scope=col><span class=ledger-label>creator</span><a href='/packages?sort=creator'>creator</a></th>
                  <th role=columnheader scope=col><span class=ledger-label>year</span><a href='/packages?sort=year'>year</a></th>
                  <th role=columnheader scope=col><span class=ledger-label>media</span><a href='/packages?sort=media'>media</a></th>
                  <th role=columnheader scope=col class=right><span class=ledger-label>files</span><a href='/packages?sort=files'>files</a></th>
                  <th role=columnheader scope=col class=right><span class=ledger-label>size</span><a href='/packages?sort=size'>size</a></th>
                </tr>
              </thead>
              <tbody role=rowgroup>
                <tr role=row>
                  <td role=cell><a href=/package/0>bar</a></td>
                  <td role=cell><span class=ledger-label aria-hidden=true>Creator</span>foo</td>
                  <td role=cell><span class=ledger-label aria-hidden=true>Year</span>2024</td>
                  <td role=cell><span class=ledger-label aria-hidden=true>Media</span>audio</td>
                  <td role=cell class=right><span class=ledger-label aria-hidden=true>Files</span><a href=/directory/{hash}>2</a></td>
                  <td role=cell class=right><span class=ledger-label aria-hidden=true>Size</span>1.5 KiB</td>
                </tr>
                <tr role=row>
                  <td role=cell><a href=/package/1><code>{fingerprint}</code></a></td>
                  <td role=cell><span class=ledger-label aria-hidden=true>Creator</span>–</td>
                  <td role=cell><span class=ledger-label aria-hidden=true>Year</span>–</td>
                  <td role=cell><span class=ledger-label aria-hidden=true>Media</span>–</td>
                  <td role=cell class=right><span class=ledger-label aria-hidden=true>Files</span><a href=/directory/{hash}>0</a></td>
                  <td role=cell class=right><span class=ledger-label aria-hidden=true>Size</span>0 B</td>
                </tr>
              </tbody>
            </table>
          </div>
        ",
        fingerprint = Fingerprint::EXAMPLE,
        hash = Hash::from(fingerprint),
      )),
    );
  }

  #[test]
  fn sorted() {
    assert_eq!(
      PackagesHtml {
        order: Order::Descending,
        sort: Sort::Size,
        ..default()
      }
      .to_string(),
      unindent(
        "
          <header class=catalogue-heading>
            <h1>Packages</h1>
          </header>
          <div class=catalogue-drawer>
            <div class=\"drawer-rail package-sort\">
              <span class=inset-label>Sort by</span>
              <a href='/packages'>title</a>
              <a href='/packages?sort=creator'>creator</a>
              <a href='/packages?sort=year'>year</a>
              <a href='/packages?sort=media'>media</a>
              <a href='/packages?sort=files'>files</a>
              <a href='/packages?sort=size'>size<span aria-label=descending> ↓</span></a>
            </div>
            <p class=empty-packages>No packages yet. Upload one with <code>filepack upload</code>.</p>
            <table class=package-ledger role=table aria-label=Packages>
              <thead role=rowgroup>
                <tr role=row>
                  <th role=columnheader scope=col><span class=ledger-label>title</span><a href='/packages'>title</a></th>
                  <th role=columnheader scope=col><span class=ledger-label>creator</span><a href='/packages?sort=creator'>creator</a></th>
                  <th role=columnheader scope=col><span class=ledger-label>year</span><a href='/packages?sort=year'>year</a></th>
                  <th role=columnheader scope=col><span class=ledger-label>media</span><a href='/packages?sort=media'>media</a></th>
                  <th role=columnheader scope=col class=right><span class=ledger-label>files</span><a href='/packages?sort=files'>files</a></th>
                  <th role=columnheader scope=col class=right aria-sort=descending><span class=ledger-label>size</span><a href='/packages?sort=size'>size<span aria-label=descending> ↓</span></a></th>
                </tr>
              </thead>
              <tbody role=rowgroup>
              </tbody>
            </table>
          </div>
        ",
      ),
    );
  }
}
