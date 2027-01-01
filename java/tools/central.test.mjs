import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, existsSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';
import { publish, requiredSecrets } from './central.mjs';

const workflow = readFileSync('.github/workflows/maven.yml', 'utf8');
function checkWorkflow(text) {
  assert.match(text, /push:\n    tags: \['v\*'\]/);
  assert.match(text, /workflow_dispatch:/);
  assert.match(text, /publish:\n    needs: replay\n    if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(text, /environment: maven-central/);
  for (const line of text.split('\n').filter(line => /\buses:/.test(line))) {
    assert.match(line, /^\s*- uses: [\w-]+\/[\w-]+@[0-9a-f]{40} # \S/);
    assert.doesNotMatch(line, /uses: ricemath\/|\.github\/workflows\//);
  }
  assert.match(text, /needs: native/);
  assert.match(text, /needs: jar/);
  assert.match(text, /for test in ReplayTest BindingTest LoaderTest/);
  assert.match(text, /unset RICEMATH_UNCERTAIN_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH JAVA_TOOL_OPTIONS/);
  assert.match(text, /-Djava.library.path=/);
  assert.doesNotMatch(text, /-Dricemath.uncertain.lib=/);
}

test('v tags alone can publish after all jar replays; all actions use full pins', () => {
  checkWorkflow(workflow);
  for (const changed of [workflow.replace("tags: ['v*']", "tags: ['*']"),
    workflow.replace("if: github.event_name == 'push' &&", 'if:'),
    workflow.replace('needs: replay', 'needs: jar'),
    workflow.replace('actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1', 'actions/checkout@v7'),
    workflow.replace('actions/checkout@', 'ricemath/checkout@')]) {
    assert.throws(() => checkWorkflow(changed));
  }
});

test('both native builds and jar replays use exactly the C workflow runner/target matrix', () => {
  const c = readFileSync('.github/workflows/c-release.yml', 'utf8');
  const pairs = text => [...text.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)].map(m => `${m[1]} ${m[2]}`);
  // Java ships the 5 baseline platforms: skip level builds (duplicates) and Windows on ARM64 (no Java platform).
  const expected = [...new Set(pairs(c))].filter(x => !x.startsWith('aarch64-pc-windows-msvc'));
  assert.equal(expected.length, 5);
  assert.deepEqual(pairs(workflow), [...expected, ...expected]);
  for (const platform of ['linux-x86_64', 'linux-aarch64', 'macos-x86_64', 'macos-aarch64', 'windows-x86_64']) {
    assert.ok(workflow.includes(`platform: ${platform}`));
  }
});

function harness(t) {
  const root = mkdtempSync(join(tmpdir(), 'ricemath-central-test-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  mkdirSync(join(root, 'java/target'), { recursive: true });
  writeFileSync(join(root, 'Cargo.toml'), 'version = "1.2.3"\n');
  writeFileSync(join(root, 'java/pom.xml'), '<project><version>1.2.3</version></project>');
  for (const suffix of ['.jar', '-sources.jar', '-javadoc.jar']) {
    writeFileSync(join(root, 'java/target/ricemath-uncertain-1.2.3' + suffix), 'test archive');
  }
  const env = Object.fromEntries(requiredSecrets.map(name => [name, 'test-only']));
  env.GITHUB_EVENT_NAME = 'push';
  env.GITHUB_REF = 'refs/tags/v1.2.3';
  return { root, env };
}

test('missing secrets stop before any network request with the missing names', async t => {
  const h = harness(t);
  h.env = {};
  await assert.rejects(publish({ ...h, request: () => assert.fail('network called') }), /Maven Central secrets are not set: MAVEN_CENTRAL_USERNAME/);
});

test('manual starts and mismatched tags cannot publish', async t => {
  for (const change of [{ GITHUB_EVENT_NAME: 'workflow_dispatch' }, { GITHUB_REF: 'refs/tags/v9.9.9' }]) {
    const h = harness(t);
    Object.assign(h.env, change);
    await assert.rejects(publish({ ...h, request: () => assert.fail('network called') }), /v tag equal/);
  }
});

test('mismatched POM and Cargo versions stop before network', async t => {
  const h = harness(t);
  writeFileSync(join(h.root, 'Cargo.toml'), 'version = "9.9.9"\n');
  await assert.rejects(publish({ ...h, request: () => assert.fail('network called') }), /v tag equal/);
});

test('an existing Central version makes no signing or upload call', async t => {
  const h = harness(t);
  let requests = 0;
  assert.equal(await publish({ ...h, run: () => assert.fail('signing called'), request: async (url, options) => {
    requests++;
    assert.match(url, /\/1\.2\.3\/ricemath-uncertain-1\.2\.3.pom$/);
    assert.equal(options.method, 'HEAD');
    return new Response(null, { status: 200 });
  } }), 'already published');
  assert.equal(requests, 1);
});

test('a failed version lookup never proceeds to upload', async t => {
  await assert.rejects(publish({ ...harness(t), request: async () => new Response(null, { status: 503 }),
    run: () => assert.fail('signing called') }), /version check failed: HTTP 503/);
});

function mockTools() {
  let temporary;
  const commands = [];
  return {
    commands,
    temporary: () => temporary,
    run(command, args, options) {
      commands.push([command, args]);
      if (command === 'gpg' && args.includes('--detach-sign')) {
        assert.equal(options.input, 'test-only\n');
        writeFileSync(args.at(-1) + '.asc', 'test signature');
      }
      if (command === 'jar') {
        const repository = args[args.indexOf('-C') + 1];
        const destination = join(repository, 'com/ricemath/ricemath-uncertain/1.2.3');
        for (const suffix of ['.jar', '-sources.jar', '-javadoc.jar', '.pom']) {
          const file = join(destination, 'ricemath-uncertain-1.2.3' + suffix);
          for (const ending of ['', '.asc', '.md5', '.sha1', '.asc.md5', '.asc.sha1']) {
            assert.ok(existsSync(file + ending), `missing bundle entry ${suffix}${ending}`);
          }
        }
        temporary = args[args.indexOf('--file') + 1];
        writeFileSync(temporary, 'test zip');
      }
    },
  };
}

for (const state of ['PUBLISHED', 'FAILED', 'TIMEOUT', 'HTTP_ERROR', 'UPLOAD_ERROR']) {
  test(`a new version signs all artifacts and handles Central state ${state}`, async t => {
    const tools = mockTools();
    let polls = 0;
    const request = async (url, options) => {
      if (options.method === 'HEAD') return new Response(null, { status: 404 });
      assert.ok(options.headers.Authorization.startsWith('Bearer '));
      if (url.includes('/upload?')) {
        assert.ok(options.body instanceof FormData);
        return new Response('deployment-id', { status: state === 'UPLOAD_ERROR' ? 401 : 201 });
      }
      assert.match(url, /\/status\?id=deployment-id$/);
      polls++;
      return new Response(JSON.stringify({ deploymentState: state === 'TIMEOUT' ? 'PUBLISHING' : state }),
        { status: state === 'HTTP_ERROR' ? 503 : 200 });
    };
    const result = publish({ ...harness(t), request, run: tools.run, delay: async () => {} });
    if (state === 'PUBLISHED') assert.equal(await result, 'published');
    else await assert.rejects(result, /Central (validation failed|publication timed out|status failed|upload failed)/);
    assert.equal(tools.commands.filter(([cmd, args]) => cmd === 'gpg' && args.includes('--detach-sign')).length, 4);
    assert.ok(!existsSync(tools.temporary()), 'signing workspace was not removed');
    if (state === 'TIMEOUT') assert.equal(polls, 40);
  });
}

test('jar calls the tag check without the push-event comparison', () => {
  const jar = workflow.split('  jar:\n')[1].split('  replay:\n')[0];
  assert.match(jar, /^          node java\/tools\/tag-check\.mjs$/m);
  assert.doesNotMatch(workflow, /"\$GITHUB_EVENT_NAME" == push/);
});

const cargoVersion = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8')
  .match(/^version = "([^"]+)"/m)[1];
function runTagCheck(refType, refName, event = 'push') {
  const env = { ...process.env, GITHUB_EVENT_NAME: event, GITHUB_REF_TYPE: refType, GITHUB_REF_NAME: refName };
  if (refType === undefined) delete env.GITHUB_REF_TYPE;
  return spawnSync(process.execPath, [fileURLToPath(new URL('./tag-check.mjs', import.meta.url))], {
    cwd: new URL('../', import.meta.url),
    env,
    encoding: 'utf8',
    timeout: 2000,
  });
}

test('branch pushes have no tag to compare', () => {
  const result = runTagCheck('branch', 'not-a-tag');
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /no tag to compare/i);
});

test('matching version tags pass for pushes and manual starts', () => {
  for (const event of ['push', 'workflow_dispatch']) {
    const result = runTagCheck('tag', `v${cargoVersion}`, event);
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stderr);
  }
});

test('mismatched tags fail and report the actual and expected values', () => {
  for (const name of ['v9.9.9', cargoVersion, `v${cargoVersion}-extra`, '']) {
    for (const event of ['push', 'workflow_dispatch']) {
      const result = runTagCheck('tag', name, event);
      assert.ifError(result.error);
      assert.equal(result.status, 1);
      assert.ok(result.stderr.includes(JSON.stringify(name)), result.stderr);
      assert.ok(result.stderr.includes(JSON.stringify(`v${cargoVersion}`)), result.stderr);
    }
  }
});

test('an unset ref type has no tag to compare', () => {
  const result = runTagCheck(undefined, 'not-a-tag', 'workflow_dispatch');
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /no tag to compare/i);
});
