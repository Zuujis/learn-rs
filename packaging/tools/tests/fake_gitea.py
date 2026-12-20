"""A stand-in for the parts of Gitea's release API that release.sh uses. Listens on this computer only."""

import json
import sys
from email import message_from_bytes
from email.policy import default
from http.server import BaseHTTPRequestHandler, HTTPServer
from urllib.parse import parse_qs, urlparse

releases = []
files = {}
BASE = "/api/v1/repos/o/r/releases"


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def send(self, status, body=b""):
        if not isinstance(body, bytes):
            body = json.dumps(body).encode()
        self.send_response(status)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def body(self):
        return self.rfile.read(int(self.headers.get("Content-Length", 0)))

    def route(self):
        data = self.body()
        if self.headers.get("Authorization") != "token test-token":
            return self.send(401)
        url = urlparse(self.path)
        parts = url.path.removeprefix(BASE).strip("/").split("/")
        if url.path.startswith("/attachments/"):
            return self.send(200, files[url.path.rsplit("/", 1)[1]][1])
        if not url.path.startswith(BASE):
            return self.send(404)
        if parts == [""]:
            if self.command == "GET":
                return self.send(200, releases)
            release = json.loads(data) | {"id": len(releases) + 1, "assets": []}
            releases.append(release)
            return self.send(201, release)
        release = releases[int(parts[0]) - 1]
        if self.command == "PATCH":
            release.update(json.loads(data))
            return self.send(200, release)
        if self.command == "GET":
            return self.send(200, release["assets"])
        if self.command == "DELETE":
            release["assets"] = [a for a in release["assets"] if a["id"] != int(parts[2])]
            return self.send(204)
        header = ("Content-Type: " + self.headers["Content-Type"] + "\r\n\r\n").encode()
        part = next(message_from_bytes(header + data, policy=default).iter_parts())
        number = len(files) + 1
        uuid = f"file-{number}"
        name = parse_qs(url.query)["name"][0]
        files[uuid] = (name, part.get_payload(decode=True))
        release["assets"].append({"id": number, "name": name, "uuid": uuid})
        return self.send(201, {})

    do_GET = do_POST = do_PATCH = do_DELETE = route


server = HTTPServer(("127.0.0.1", 0), Handler)
with open(sys.argv[1], "w") as out:
    out.write(str(server.server_port))
server.serve_forever()
