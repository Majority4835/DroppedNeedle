"""YouTube - keeps the audio of a video somebody chose in the player.

The server hands this client one video at a time: the payload is JSON with
``video_id`` and the ``artist``, ``title`` and ``album`` to tag the file with.
yt-dlp fetches the audio and ffmpeg makes it an MP3 of 160 kbit/s, about
what YouTube sends. The rate is not raised to look better: the file has to
count as low quality for an upgrade to replace it.

There is no indexer, so nothing is ever taken from YouTube by itself.
"""

import asyncio
import json
import re
import shutil
import sys
from pathlib import Path

from droppedneedle_plugin import (
    DownloadFailure,
    DownloadMaterialization,
    DownloadTaskStatus,
    EnqueueRequest,
    ServiceStatus,
    TaskHandle,
)

VIDEO_ID = re.compile(r"[A-Za-z0-9_-]{11}")
SOURCE = "plugin:youtube"
FILE_NAME = "audio.mp3"
# A video that takes longer, or is larger, is not a song.
TIME_LIMIT_SECONDS = 15 * 60
SIZE_LIMIT = "300M"


class Job:
    """One video on its way to one file."""

    def __init__(self, folder: Path) -> None:
        self.folder = folder
        self.task: asyncio.Task | None = None
        self.failure: DownloadFailure | None = None

    @property
    def file(self) -> Path:
        return self.folder / FILE_NAME


class YouTube:
    def __init__(self, context):
        self.ctx = context
        self._jobs: dict[str, Job] = {}

    # ---------- setup ----------

    def _yt_dlp(self) -> list[str] | None:
        """The command that starts yt-dlp, or None when there is none."""
        named = (self.ctx.settings.get("yt_dlp") or "").strip()
        beside = self.ctx.data_dir / "yt-dlp"
        if named:
            path = Path(named)
        elif beside.is_file():
            path = beside
        else:
            found = shutil.which("yt-dlp")
            return [found] if found else None
        if not path.is_file():
            return None
        # A copied file often is not marked executable; yt-dlp's plain
        # download is a Python program, so Python can start it.
        return [str(path)] if shutil.which(str(path)) else [sys.executable, str(path)]

    def _ffmpeg(self) -> str | None:
        named = (self.ctx.settings.get("ffmpeg") or "").strip()
        return shutil.which(named or "ffmpeg")

    def is_configured(self) -> bool:
        return self._yt_dlp() is not None

    async def health_check(self) -> ServiceStatus:
        if self._yt_dlp() is None:
            return ServiceStatus(status="error", message="yt-dlp not found")
        if self._ffmpeg() is None:
            return ServiceStatus(status="error", message="ffmpeg not found")
        return ServiceStatus(status="ok")

    # ---------- fetching ----------

    def _folder(self, job_name: str) -> Path:
        # The name comes from the server; keep only what a folder may hold.
        return self.ctx.data_dir / "downloads" / re.sub(r"[^A-Za-z0-9_-]", "_", job_name)

    def _start(self, job_name: str, payload: str) -> Job:
        """The job of this name, started once. After a restart of the
        plugin a finished file is found again and an unfinished one is
        fetched anew."""
        job = self._jobs.get(job_name)
        if job is not None:
            return job
        try:
            wanted = json.loads(payload)
            video_id = str(wanted["video_id"])
        except (ValueError, KeyError, TypeError) as exc:
            raise DownloadFailure("the request names no video", fault="source") from exc
        if not VIDEO_ID.fullmatch(video_id):
            raise DownloadFailure("the request names no video", fault="source")
        job = Job(self._folder(job_name))
        self._jobs[job_name] = job
        if not job.file.is_file():
            job.task = asyncio.create_task(self._fetch(job, video_id, wanted))
        return job

    async def _fetch(self, job: Job, video_id: str, wanted: dict) -> None:
        try:
            async with asyncio.timeout(TIME_LIMIT_SECONDS):
                await self._rip(job, video_id, wanted)
        except DownloadFailure as failure:
            job.failure = failure
        except TimeoutError:
            job.failure = DownloadFailure("the video took too long", fault="source")
        except OSError as exc:
            job.failure = DownloadFailure(f"could not write {job.folder}: {exc}", fault="local")

    async def _rip(self, job: Job, video_id: str, wanted: dict) -> None:
        yt_dlp = self._yt_dlp()
        if yt_dlp is None:
            raise DownloadFailure("yt-dlp not found", fault="local")
        ffmpeg = self._ffmpeg()
        if ffmpeg is None:
            raise DownloadFailure("ffmpeg not found", fault="local")
        shutil.rmtree(job.folder, ignore_errors=True)
        job.folder.mkdir(parents=True)
        command = [
            *yt_dlp,
            "--ignore-config",
            "--no-playlist",
            "--no-progress",
            "--format",
            "bestaudio[ext=m4a]/bestaudio[ext=webm]/bestaudio",
            "--max-filesize",
            SIZE_LIMIT,
            "--output",
            str(job.folder / "source.%(ext)s"),
        ]
        runtime = (self.ctx.settings.get("js_runtime") or "").strip()
        if runtime:
            command += ["--js-runtimes", runtime]
        command.append(f"https://www.youtube.com/watch?v={video_id}")
        await self._run(command, "yt-dlp")
        fetched = [path for path in job.folder.glob("source.*") if path.suffix != ".part"]
        if not fetched:
            raise DownloadFailure("yt-dlp saved no audio", fault="source")
        partial = job.folder / "converting"
        tags = []
        for key in ("artist", "title", "album"):
            value = str(wanted.get(key) or "").strip()
            if value:
                tags += ["-metadata", f"{key}={value}"]
        await self._run(
            [
                ffmpeg,
                "-nostdin",
                *("-v", "error"),
                "-y",
                *("-i", str(fetched[0])),
                *("-map", "0:a:0"),
                # What YouTube wrote in the file is about the video.
                *("-map_metadata", "-1"),
                *tags,
                *("-metadata", f"comment=From YouTube video {video_id}"),
                *("-c:a", "libmp3lame", "-b:a", "160k"),
                *("-id3v2_version", "3"),
                *("-f", "mp3", str(partial)),
            ],
            "ffmpeg",
        )
        for path in fetched:
            path.unlink(missing_ok=True)
        partial.replace(job.file)

    async def _run(self, command: list[str], name: str) -> None:
        try:
            process = await asyncio.create_subprocess_exec(
                *command,
                stdin=asyncio.subprocess.DEVNULL,
                stdout=asyncio.subprocess.DEVNULL,
                stderr=asyncio.subprocess.PIPE,
            )
        except FileNotFoundError as exc:
            raise DownloadFailure(f"{name} not found", fault="local") from exc
        try:
            _, errors = await process.communicate()
        except asyncio.CancelledError:
            if process.returncode is None:
                process.kill()
            raise
        if process.returncode != 0:
            lines = errors.decode("utf-8", "replace").strip().splitlines()
            said = lines[-1] if lines else f"exit code {process.returncode}"
            raise DownloadFailure(f"{name}: {said[:300]}", fault="source")

    # ---------- the client ----------

    async def enqueue(self, request: EnqueueRequest) -> TaskHandle:
        if self._yt_dlp() is None:
            raise DownloadFailure("yt-dlp not found", fault="local")
        job_name = request.job_name or f"droppedneedle-{request.task_id}"
        self._start(job_name, request.payload)
        return TaskHandle(
            source=SOURCE,
            filenames=[FILE_NAME],
            job_name=job_name,
            plugin_token=request.payload,
        )

    async def get_status(self, handle: TaskHandle) -> DownloadTaskStatus:
        job = self._start(handle.job_name, handle.plugin_token)
        if job.failure is not None:
            raise job.failure
        done = job.file.is_file()
        return DownloadTaskStatus(
            task_id=handle.job_name,
            status="completed" if done else "downloading",
            files_total=1,
            files_completed=1 if done else 0,
            progress_percent=100.0 if done else 0.0,
            succeeded_filenames=[FILE_NAME] if done else [],
            has_active_transfer=not done,
        )

    async def inspect_materialization(self, handle: TaskHandle) -> DownloadMaterialization:
        file = self._folder(handle.job_name) / FILE_NAME
        if file.is_file():
            return DownloadMaterialization(
                state="completed",
                workspace_path=str(file.parent),
                file_paths=[str(file)],
            )
        job = self._jobs.get(handle.job_name)
        if job is None:
            return DownloadMaterialization(state="missing")
        return DownloadMaterialization(state="active" if job.failure is None else "failed")

    async def abort(self, handle: TaskHandle) -> bool:
        return await self.discard_client_artifacts(handle)

    async def discard_client_artifacts(self, handle: TaskHandle) -> bool:
        job = self._jobs.pop(handle.job_name, None)
        if job is not None and job.task is not None and not job.task.done():
            job.task.cancel()
            await asyncio.gather(job.task, return_exceptions=True)
        folder = self._folder(handle.job_name)
        known = job is not None or folder.is_dir()
        shutil.rmtree(folder, ignore_errors=True)
        return known
