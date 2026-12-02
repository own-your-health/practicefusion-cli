# The Practice Fusion patient API

Practice Fusion is an ambulatory EHR. Its patients use the Patient Fusion
portal. Practice Fusion offers patient apps an API (the "PDS API") behind a
developer registration: a developer account is approved first, then each
application is submitted with its redirect URLs and scopes, and the client
id and secret are issued for it. What follows is from Practice Fusion's
public developer documentation; nothing here has been called yet.

## Route

| Question | Answer |
| --- | --- |
| A patient API | Yes: the PDS API, OAuth 2 authorization code, for apps of type Patient |
| A developer program | Yes; registration, then an application per app |
| The route | The PDS API with the patient's own sign-in, read scopes only |
| Status | Developer registration approved. Application not yet submitted; no credentials |

## The application

| Field | Value |
| --- | --- |
| Type | Patient |
| Homepage | `https://own-your-health.github.io/practicefusion-cli/` |
| Data usage and privacy policy | `https://own-your-health.github.io/practicefusion-cli/privacy` |
| Terms | `https://own-your-health.github.io/practicefusion-cli/terms` |
| Redirect URL | `https://own-your-health.github.io/practicefusion-cli/callback` (https with TLS 1.2 or later is required, so a loopback address cannot be registered) |
| Scopes | `patient/*.read`, `user/Patient.read`, `offline_access` |

The redirect page forwards the query string unchanged to
`http://127.0.0.1:7471/callback`, where `practicefusion auth login` waits
with the `state` it sent. The page keeps nothing.

## Sign-in (as documented, unconfirmed)

| Step | Documented |
| --- | --- |
| Authorize | `https://auth.patientfusion.com/authorize`, the patient signs in on Patient Fusion's page |
| Token | `https://auth.patientfusion.com/oauth/token`, the client secret sent with HTTP Basic |
| Access token | lasts 300 seconds |
| Refresh | `refresh_token` grant, with `offline_access` |

## Data (as documented, unconfirmed)

| Question | Documented |
| --- | --- |
| Host | `api2.practicefusion.com`; the base path differs between pages of the documentation |
| Format | JSON:API resources, and the patient's summary as a C-CDA document |
| FHIR | The get-started page names FHIR R4, US Core 6.1 and SMART App Launch v2; the reference pages describe JSON:API. Which one the issued credentials reach is to be confirmed with the first call |

## To confirm with the credentials

1. The authorize parameters (PKCE, `aud`) and the token answer's fields.
2. The API's base path and format (JSON:API or FHIR).
3. Which resources the patient scopes return, and the C-CDA download.
4. The refresh token's life.
