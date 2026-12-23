// Maven Central deployment using only Node's standard library and the installed GPG/JDK tools.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

export const requiredSecrets = ['MAVEN_CENTRAL_USERNAME', 'MAVEN_CENTRAL_PASSWORD',
  'MAVEN_GPG_PRIVATE_KEY', 'MAVEN_GPG_PASSPHRASE'];
const api = 'https://central.sonatype.com/api/v1/publisher';

export async function publish({ root = '.', env = process.env, request = fetch,
  run = execFileSync, delay = ms => new Promise(resolveDelay => setTimeout(resolveDelay, ms)) } = {}) {
  const missing = requiredSecrets.filter(name => !env[name]);
  if (missing.length) throw new Error(`Maven Central secrets are not set: ${missing.join(', ')}`);
  const pom = readFileSync(join(root, 'java/pom.xml'), 'utf8');
  const version = pom.match(/<version>([^<]+)<\/version>/)[1];
  const cargoVersion = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version = "([^"]+)"/m)[1];
  if (version !== cargoVersion || env.GITHUB_EVENT_NAME !== 'push' || env.GITHUB_REF !== `refs/tags/v${version}`) {
    throw new Error('Publishing requires a v tag equal to both the POM and Cargo version');
  }
  const name = `ricemath-uncertain-${version}`;
  const published = await request(`https://repo.maven.apache.org/maven2/com/ricemath/ricemath-uncertain/${version}/${name}.pom`, { method: 'HEAD' });
  if (published.status === 200) return 'already published';
  if (published.status !== 404) throw new Error(`Central version check failed: HTTP ${published.status}`);
  const temporary = mkdtempSync(join(tmpdir(), 'ricemath-central-'));
  try {
    const keyHome = join(temporary, 'keys');
    const repository = join(temporary, 'repository');
    const destination = join(repository, 'com/ricemath/ricemath-uncertain', version);
    mkdirSync(keyHome, { mode: 0o700 });
    mkdirSync(destination, { recursive: true });
    const gpg = ['--homedir', keyHome, '--batch', '--yes'];
    run('gpg', [...gpg, '--import'], { input: env.MAVEN_GPG_PRIVATE_KEY, stdio: ['pipe', 'pipe', 'pipe'] });
    for (const suffix of ['.jar', '-sources.jar', '-javadoc.jar', '.pom']) {
      const file = join(destination, name + suffix);
      const source = suffix === '.pom' ? join(root, 'java/pom.xml') : join(root, 'java/target', name + suffix);
      writeFileSync(file, readFileSync(source));
      run('gpg', [...gpg, '--pinentry-mode', 'loopback', '--passphrase-fd', '0', '--armor', '--detach-sign', file],
        { input: env.MAVEN_GPG_PASSPHRASE + '\n', stdio: ['pipe', 'pipe', 'pipe'] });
      for (const signed of [file, file + '.asc']) {
        for (const algorithm of ['md5', 'sha1']) {
          writeFileSync(signed + '.' + algorithm, createHash(algorithm).update(readFileSync(signed)).digest('hex'));
        }
      }
    }
    const bundle = join(temporary, 'bundle.zip');
    run('jar', ['--create', '--no-manifest', '--file', bundle, '-C', repository, '.']);
    const headers = { Authorization: `Bearer ${Buffer.from(`${env.MAVEN_CENTRAL_USERNAME}:${env.MAVEN_CENTRAL_PASSWORD}`).toString('base64')}` };
    const body = new FormData();
    body.append('bundle', new Blob([readFileSync(bundle)], { type: 'application/zip' }), 'bundle.zip');
    const uploaded = await request(`${api}/upload?publishingType=AUTOMATIC`, { method: 'POST', headers, body });
    if (!uploaded.ok) throw new Error(`Central upload failed: HTTP ${uploaded.status}`);
    const id = (await uploaded.text()).trim();
    if (!id) throw new Error('Central upload returned no deployment id');
    for (let attempt = 0; attempt < 40; attempt++) {
      const status = await request(`${api}/status?id=${encodeURIComponent(id)}`, { method: 'POST', headers });
      if (!status.ok) throw new Error(`Central status failed: HTTP ${status.status}`);
      const state = (await status.json()).deploymentState;
      if (state === 'PUBLISHED') return 'published';
      if (state === 'FAILED') throw new Error('Central validation failed; inspect the deployment in the Central portal');
      await delay(15000);
    }
    throw new Error('Central publication timed out; inspect the deployment before retrying');
  } finally {
    rmSync(temporary, { recursive: true, force: true });
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  try {
    console.log(`Maven Central: ${await publish()}`);
  } catch (error) {
    // Child-process exceptions can contain signing input; never print those details.
    console.error(error.code ? 'Maven Central: signing or bundle creation failed' : error.message);
    process.exitCode = 1;
  }
}
