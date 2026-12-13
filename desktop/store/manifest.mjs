/** Generate a minimal MSIX manifest for DropSort's full-trust desktop app.
 * Store identity values must come from Partner Center, never guesses. */
export function escapeXml(value) {
  return String(value).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;').replace(/'/g,'&apos;');
}
export function packageVersion(version) {
  if (!/^\d+\.\d+\.\d+$/.test(version)) throw new Error('Expected an x.y.z app version');
  const numbers=version.split('.').map(Number);
  if (numbers.some(n=>!Number.isInteger(n)||n<0||n>65535)) throw new Error('MSIX version components must be between 0 and 65535');
  return numbers.join('.')+'.0';
}
export function createManifest({identityName,publisher,publisherDisplayName,version}) {
  if (!identityName || !/^[A-Za-z0-9][A-Za-z0-9.-]{2,49}$/.test(identityName)) throw new Error('Invalid or missing MSIX identity name');
  if (!publisher || !/^CN=\S/.test(publisher) || /[\x00-\x1f]/.test(publisher)) throw new Error('Invalid or missing MSIX publisher');
  if (!publisherDisplayName || publisherDisplayName.length>256 || /[\x00-\x1f]/.test(publisherDisplayName)) throw new Error('Invalid or missing publisher display name');
  const n=escapeXml(identityName),p=escapeXml(publisher),d=escapeXml(publisherDisplayName),v=packageVersion(version);
  return `<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10" xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10" xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities" IgnorableNamespaces="uap rescap">
  <Identity Name="${n}" Publisher="${p}" Version="${v}" ProcessorArchitecture="x64" />
  <Properties><DisplayName>DropSort</DisplayName><PublisherDisplayName>${d}</PublisherDisplayName><Description>A local-first desktop file organizer.</Description><Logo>Assets\\StoreLogo.png</Logo></Properties>
  <Resources><Resource Language="en-us" /></Resources>
  <Dependencies><TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.17763.0" MaxVersionTested="10.0.26100.0" /></Dependencies>
  <Applications><Application Id="App" Executable="dropsort-desktop.exe" EntryPoint="Windows.FullTrustApplication"><uap:VisualElements DisplayName="DropSort" Description="A local-first desktop file organizer." BackgroundColor="transparent" Square150x150Logo="Assets\\Square150x150Logo.png" Square44x44Logo="Assets\\Square44x44Logo.png" /></Application></Applications>
  <Capabilities><rescap:Capability Name="runFullTrust" /></Capabilities>
</Package>\n`;
}
