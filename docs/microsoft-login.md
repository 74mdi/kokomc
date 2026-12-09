# Microsoft sign-in

kokomc signs in with the Microsoft device code flow, then talks to Xbox Live, XSTS and the
Minecraft services. It ships no app id of its own: you register a small app in your own Azure
account and paste its client id here. That id is public, it is not a secret, and no client secret
is involved.

## 1. Register an app (once)

1. Open the Azure portal and go to Microsoft Entra ID, then App registrations, then New registration.
2. Name it anything, for example "kokomc".
3. Supported account types: personal Microsoft accounts must be allowed. "Personal Microsoft
   accounts only" works, and so does "Accounts in any organizational directory and personal
   Microsoft accounts".
4. Register, then copy the Application (client) ID from the overview page.
5. Open Authentication and set "Allow public client flows" to Yes. The device code flow needs it.
6. Leave redirect URIs empty. Nothing is added to the app.

Microsoft's own pages own the details of that portal; the list above is only what kokomc needs.

## 2. Tell kokomc the id

Either paste it in the window: Settings, then "microsoft client id", then save.

Or set the environment variable `KOKOMC_MS_CLIENT_ID`. The environment wins over the settings
file, which is handy for a portable copy.

## 3. Sign in

Accounts page, then "sign in with microsoft". kokomc asks Microsoft for a code and shows the
address and the code on the page. Open the address on any device, enter the code, and sign in.
The window stays open and fills the account list when you finish. The code expires after about
15 minutes; press the button again for a new one.

The saved sign-in is a refresh token in your system keychain, under the account's uuid. Removing
the account removes it.

## When it fails

| Message | What it means |
| --- | --- |
| no Microsoft client id is set | Step 1 and 2 above were skipped. |
| the sign-in code expired, start again | You took more than about 15 minutes. Press the button again. |
| sign-in was declined | The Microsoft page was cancelled. |
| this Microsoft account has no Xbox profile | Sign in at xbox.com once, then try again. |
| Xbox Live is not available in this account's country | Microsoft does not serve Xbox Live there. |
| this is a child account, an adult must add it to a Microsoft family first | Microsoft blocks child accounts until they are in a family group. |
| this account does not own Minecraft: Java Edition | The Microsoft account has no Java Edition purchase. |
| Minecraft services refused the login, the app id may not be approved yet | The app registration is missing something, usually the public client setting in step 5. |

## What has been checked

The device code request, the polling loop and the Xbox and Minecraft calls are written against
Microsoft's documented shapes, and the error messages above are what the code returns. A full
sign-in against the real Microsoft servers has not been run in this project's testing yet, so
treat the first real sign-in as the check.
