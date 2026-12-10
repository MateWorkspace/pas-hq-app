use std::time::Duration;

/// Render the email-verification code in the dashboard's bark/camel/cream palette.
pub(super) fn render(code: &str, expires_in: Duration) -> String {
    let minutes = expires_in.as_secs().div_ceil(60).max(1);
    let year = chrono::Utc::now().format("%Y");
    let logo = format!("cid:{}", super::super::smtp::PAS_LOGO_CID);

    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Verify your email address</title>
</head>
<body style="margin:0;padding:0;background:#FFEAC5;color:#603F26;font-family:'Helvetica Neue',Arial,sans-serif;">
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" style="background:#FFEAC5;padding:32px 16px;">
  <tr>
    <td align="center">
      <table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" style="max-width:480px;background:#FFFDF7;border:1px solid #FEDBB5;border-radius:16px;box-shadow:0 10px 30px rgba(96,63,38,0.10);">
        <tr>
          <td style="padding:34px 32px 30px;text-align:center;">
            <img src="{logo}" width="96" alt="PAS" style="display:block;width:96px;height:auto;margin:0 auto 16px;border:0;">
            <div style="font-size:13px;font-weight:700;letter-spacing:2px;color:#603F26;">PAS HQ</div>
            <p style="margin:26px 0 18px;font-size:15px;line-height:24px;color:#603F26;">
              Your email verification code is
            </p>
            <div style="display:inline-block;padding:16px 24px;border-radius:12px;background:#FFEAC5;border:1px solid #FEDBB5;font-size:36px;line-height:44px;font-weight:700;letter-spacing:9px;color:#603F26;font-family:'Courier New',monospace;">
              {code}
            </div>
            <p style="margin:22px 0 0;font-size:13px;line-height:21px;color:#8A7263;">
              This code expires in {minutes} minute(s). Do not share it with anyone.
            </p>
          </td>
        </tr>
        <tr>
          <td style="padding:18px 32px 22px;border-top:1px solid #FEDBB5;text-align:center;font-size:12px;line-height:19px;color:#8A7263;">
            &copy; {year} PAS HQ by MATE
          </td>
        </tr>
      </table>
    </td>
  </tr>
</table>
</body>
</html>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_the_code_and_brand() {
        let html = render("123456", Duration::from_secs(300));

        assert!(html.contains("123456"));
        assert!(html.contains("Your email verification code is"));
        assert!(html.contains("PAS HQ"));
        assert!(html.contains("PAS HQ by MATE"));
        assert!(html.contains("cid:pas-logo"));
    }
}
