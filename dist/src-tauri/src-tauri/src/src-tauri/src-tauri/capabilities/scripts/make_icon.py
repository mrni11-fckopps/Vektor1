from PIL import Image, ImageDraw
S = 1024
img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
d = ImageDraw.Draw(img)
d.rounded_rectangle([40, 40, S - 40, S - 40], radius=190, fill=(27, 79, 138, 255))
W = (255, 255, 255, 255)
d.line([(300, 724), (724, 300)], fill=W, width=66)
d.line([(724, 300), (486, 300)], fill=W, width=66)
d.line([(724, 300), (724, 538)], fill=W, width=66)
for p in [(300, 724), (724, 300), (486, 300), (724, 538)]:
    d.ellipse([p[0] - 33, p[1] - 33, p[0] + 33, p[1] + 33], fill=W)
img.save("scripts/icon.png")
print("icon ok")
