from html.parser import HTMLParser

class word_parser(HTMLParser):
    
    def __init__(self):
        super().__init__()
        self.string_list = []
    
    def handle_startendtag(self, tag, attrs):
        if tag == "word":
            for attr in attrs:
                if attr[0] == "value":
                    self.string_list.append(attr[1])

class Solution:
    # Let's turn these strings into startend XHTML tags
    # then we can extend the HTML parser class

    def encode(self, strs: List[str]) -> str:
        output=''
        for word in strs:
            output += '<word value="' + word + '"/>'
        return output

    def decode(self, s: str) -> List[str]:
        output = []
        parser = word_parser()
        parser.feed(s)
        output.extend(parser.string_list)
        parser.reset()
        return output